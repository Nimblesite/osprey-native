package org.ospreylang.host

import android.os.SystemClock
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
import android.widget.LinearLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment

// Scrolling over a scene ([UI-SCENE-SCROLL]): the wheel, a trackpad and the page keys reach the application as
// one scroll in scene units, and only a scene that asked for them takes them from the page.

@RunWith(RobolectricTestRunner::class)
class ScrollingSceneTest {
    private val context = RuntimeEnvironment.getApplication()

    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    /** Tally over its bridge, told one scene that scrolls or not, laid out 300 by 200. */
    private fun scene(scrolls: Boolean): Pair<Store, View> {
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        val renderer = ToldRenderer(context, store)
        store.onFrame = { if (it.told) renderer.render(page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        val told = Tree.Obj(mapOf("kind" to Tree.Str("scene"), "sceneRow" to Tree.Num(0.0), "event" to Tree.Num(2.0), "scrolls" to Tree.Bit(scrolls)))
        store.adopt(FrameWire().apply { region("root", told) }.read())
        page.measure(View.MeasureSpec.makeMeasureSpec(WIDE, View.MeasureSpec.EXACTLY), View.MeasureSpec.makeMeasureSpec(TALL, View.MeasureSpec.EXACTLY))
        page.layout(0, 0, WIDE, TALL)
        return store to views(page).single { it !is ViewGroup }
    }

    private fun wheel(scene: View, away: Float): Boolean {
        val now = SystemClock.uptimeMillis()
        val place = MotionEvent.PointerCoords().apply { x = 30f; y = 20f; setAxisValue(MotionEvent.AXIS_VSCROLL, away) }
        val pointer = MotionEvent.PointerProperties().apply { id = 0; toolType = MotionEvent.TOOL_TYPE_MOUSE }
        val motion = MotionEvent.obtain(now, now, MotionEvent.ACTION_SCROLL, 1, arrayOf(pointer), arrayOf(place), 0, 0, 1f, 1f, 0, 0, InputDevice.SOURCE_MOUSE, 0)
        return scene.onGenericMotionEvent(motion).also { motion.recycle() }
    }

    private fun press(scene: View, code: Int): Boolean {
        val now = SystemClock.uptimeMillis()
        val down = scene.dispatchKeyEvent(KeyEvent(now, now, KeyEvent.ACTION_DOWN, code, 0))
        return scene.dispatchKeyEvent(KeyEvent(now, now + 10, KeyEvent.ACTION_UP, code, 0)) && down
    }

    /** The cases `events_tests.rs` pins for the Rust hosts, so every host writes one scroll the same way. */
    @Test
    fun aScrollNamesItsPlaceItsDistancesAndShift() {
        for ((given, written) in listOf(
            Scroll(12.5, 3.0, 30.5, -4.0, false) to ("30.5" to "-4"),
            Scroll(0.0, 0.0, 0.0, 0.0, true) to ("0" to "0"),
            Scroll(0.0, 0.0, -0.0, -0.0, false) to ("0" to "0"),
            Scroll(-2.0, 900.0, -0.25, 100.0, true) to ("-0.25" to "100"),
            Scroll(1.0, 2.0, 1e-3, -1e6, false) to ("0.001" to "-1000000"),
            Scroll(0.0, 0.0, Double.NaN, Double.POSITIVE_INFINITY, false) to ("NaN" to "inf"),
            Scroll(0.0, 0.0, Double.NEGATIVE_INFINITY, 0.0, false) to ("-inf" to "0"),
        )) {
            val sent = Touch.scrolled(7, given.x, given.y, given.across, given.down, given.shift)
            assertEquals("A scroll is kind 14 for its scene", Touch.SCROLLED to 7L, sent.kind to sent.ordinal)
            assertEquals("The pointer's place", given.x to given.y, sent.x to sent.y)
            assertEquals("The distances of $given", written, sent.words to sent.detail)
            assertEquals("Shift, and no press", given.shift to false, sent.shift to sent.down)
        }
    }

    /** The page-key cases `events_tests.rs` pins: one whole view from the centre, across with Shift, no Shift sent. */
    @Test
    fun aPageKeyScrollsOneViewDownUpOrAcross() {
        for ((viewed, keys, by) in listOf(
            Triple(200.0 to 100.0, true to false, 0.0 to 100.0),
            Triple(200.0 to 100.0, false to false, 0.0 to -100.0),
            Triple(200.0 to 100.0, true to true, 200.0 to 0.0),
            Triple(200.0 to 100.0, false to true, -200.0 to 0.0),
            Triple(0.5 to 3.25, true to false, 0.0 to 3.25),
        )) {
            val sent = Touch.paged(4, viewed.first, viewed.second, keys.first, keys.second)
            assertEquals("$viewed $keys", Touch.scrolled(4, viewed.first / 2, viewed.second / 2, by.first, by.second, false), sent)
            assertFalse("A page key sends no Shift and no press", sent.shift || sent.down)
        }
    }

    @Test
    fun aWheelTurnIsOneScrollInSceneUnitsTowardRightAndBelow() {
        val towardUser = Touch.wheeled(7, 60.0, 40.0, 0.0, -1.0, 80.0, 2.0, false)
        assertEquals("The pointer is told in scene units", 30.0 to 20.0, towardUser.x to towardUser.y)
        assertEquals("A wheel has no sideways turn, and a zero is never negative", "0", towardUser.words)
        assertEquals("One notch toward the user moves one line down: 80 pixels at 2 pixels a unit", "40", towardUser.detail)
        assertFalse("Shift was not held", towardUser.shift)

        val away = Touch.wheeled(7, 0.0, 0.0, 0.5, 2.0, 40.0, 1.0, true)
        assertEquals("Half a notch to the right moves half a line across", "20", away.words)
        assertEquals("Two notches away move two lines up", "-80", away.detail)
        assertTrue("Shift travels with the scroll", away.shift)
        assertEquals("One wheel line is the 40 points every host counts", 40.0, Touch.WHEEL_LINE, 0.0)
    }

    @Test
    fun aScrollingSceneTakesTheWheelAndThePageKeysAndAPlainSceneLeavesThemToThePage() {
        val (scrolling, canvas) = scene(true)
        assertTrue("A scrolling scene takes the wheel", wheel(canvas, -1f))
        assertTrue("It takes Page Down", press(canvas, KeyEvent.KEYCODE_PAGE_DOWN))
        assertTrue("It takes Page Up", press(canvas, KeyEvent.KEYCODE_PAGE_UP))
        assertEquals("The application handled each scroll", null, scrolling.failure)
        assertEquals("No scroll was refused", emptyList<String>(), scrolling.diagnostics)
        scrolling.close()

        val (plain, still) = scene(false)
        assertFalse("A plain scene lets the page scroll", wheel(still, -1f))
        assertTrue("A plain scene still hears a page key as a key", press(still, KeyEvent.KEYCODE_PAGE_DOWN))
        assertEquals("A key that prints nothing reaches the application by its name", null, plain.failure)
        for (code in listOf(KeyEvent.KEYCODE_F1, KeyEvent.KEYCODE_MOVE_HOME, KeyEvent.KEYCODE_ESCAPE, KeyEvent.KEYCODE_A)) {
            assertTrue("The scene hears key $code", press(still, code))
            assertEquals("The application takes key $code", null, plain.failure)
        }
        assertEquals("No key was refused", emptyList<String>(), plain.diagnostics)
        plain.close()
    }

    /** Each scroll action a screen reader, switch access or voice control can perform is the page key it stands
     * for, so its scroll is that key's: one whole view from the centre, no Shift sent (WCAG 2.1.1). */
    @Test
    fun anAssistiveScrollActionIsThePageKeyItStandsFor() {
        for ((action, by) in listOf(
            AccessibilityAction.ACTION_SCROLL_FORWARD to (0.0 to 100.0),
            AccessibilityAction.ACTION_SCROLL_BACKWARD to (0.0 to -100.0),
            AccessibilityAction.ACTION_SCROLL_DOWN to (0.0 to 100.0),
            AccessibilityAction.ACTION_SCROLL_UP to (0.0 to -100.0),
            AccessibilityAction.ACTION_SCROLL_RIGHT to (200.0 to 0.0),
            AccessibilityAction.ACTION_SCROLL_LEFT to (-200.0 to 0.0),
            AccessibilityAction.ACTION_PAGE_DOWN to (0.0 to 100.0),
            AccessibilityAction.ACTION_PAGE_UP to (0.0 to -100.0),
            AccessibilityAction.ACTION_PAGE_RIGHT to (200.0 to 0.0),
            AccessibilityAction.ACTION_PAGE_LEFT to (-200.0 to 0.0),
        )) {
            val sent = ScrollActions.key(action.id)?.over(4, 200.0, 100.0)
            assertEquals("Action ${action.id}", Touch.scrolled(4, 100.0, 50.0, by.first, by.second, false), sent)
            assertTrue("The scene offers action ${action.id}", action in ScrollActions.offered)
        }
        assertEquals("Every offered action is pinned above", 10, ScrollActions.offered.size)
        assertEquals("Forward is Page Down", PageKey(down = true, across = false), ScrollActions.key(AccessibilityAction.ACTION_SCROLL_FORWARD.id))
        assertEquals("Left is Shift with Page Up", PageKey(down = false, across = true), ScrollActions.key(AccessibilityAction.ACTION_SCROLL_LEFT.id))
        for (other in listOf(AccessibilityAction.ACTION_CLICK, AccessibilityAction.ACTION_FOCUS, AccessibilityAction.ACTION_SET_PROGRESS)) {
            assertNull("Action ${other.id} is no scroll", ScrollActions.key(other.id))
        }
    }

    @Test
    fun aScrollingSceneOffersAssistiveScrollActionsAndAPlainSceneOffersNone() {
        val (scrolling, canvas) = scene(true)
        val told = canvas.createAccessibilityNodeInfo()
        assertTrue("A scrolling scene says it scrolls", told.isScrollable)
        assertTrue("Assistive services are shown a scrolling scene", canvas.isImportantForAccessibility)
        for (action in ScrollActions.offered) {
            assertTrue("A scrolling scene offers action ${action.id}", action in told.actionList)
            assertTrue("A scrolling scene performs action ${action.id}", canvas.performAccessibilityAction(action.id, null))
            assertEquals("The application handled action ${action.id}", null, scrolling.failure)
        }
        assertEquals("No assistive scroll was refused", emptyList<String>(), scrolling.diagnostics)
        scrolling.close()

        val (plain, still) = scene(false)
        val quiet = still.createAccessibilityNodeInfo()
        assertFalse("A plain scene does not say it scrolls", quiet.isScrollable)
        for (action in ScrollActions.offered) {
            assertFalse("A plain scene offers no action ${action.id}", action in quiet.actionList)
            assertFalse("A plain scene performs no action ${action.id}", still.performAccessibilityAction(action.id, null))
        }
        assertEquals("The application is still running", null, plain.failure)
        assertEquals("A plain scene sent no scroll to be refused", emptyList<String>(), plain.diagnostics)
        plain.close()
    }

    /** A key reaches only the view that holds focus, so a scene a keyboard cannot focus hears no key at all
     * (WCAG 2.1.1). */
    @Test
    fun aKeyboardCanFocusASceneSoItsKeysArrive() {
        for (scrolls in listOf(true, false)) {
            val (store, canvas) = scene(scrolls)
            assertTrue("A keyboard can move focus to a scene (scrolls: $scrolls)", canvas.isFocusable)
            assertTrue("A click or a tap leaves focus on the scene (scrolls: $scrolls)", canvas.isFocusableInTouchMode)
            assertFalse("Nothing has given the scene focus yet (scrolls: $scrolls)", canvas.isFocused)
            val now = SystemClock.uptimeMillis()
            val down = MotionEvent.obtain(now, now, MotionEvent.ACTION_DOWN, 30f, 20f, 0)
            assertTrue("The scene takes a press (scrolls: $scrolls)", canvas.dispatchTouchEvent(down).also { down.recycle() })
            assertTrue("A press leaves focus on the scene, so the keys that follow reach it (scrolls: $scrolls)", canvas.isFocused)
            assertEquals("The application handled the press (scrolls: $scrolls)", null, store.failure)
            assertEquals("Nothing was refused (scrolls: $scrolls)", emptyList<String>(), store.diagnostics)
            store.close()
        }
    }

    /** A device or an injected event can report a turn that is no number. It is no scroll: the scene leaves it
     * to the page, sends nothing, and the host and the application keep running. */
    @Test
    fun aWheelTurnThatIsNoNumberIsNoScroll() {
        val (store, canvas) = scene(true)
        val before = store.revision
        for (turn in listOf(Float.NaN, Float.POSITIVE_INFINITY, Float.NEGATIVE_INFINITY)) {
            assertFalse("A turn of $turn is not taken", wheel(canvas, turn))
            assertEquals("A turn of $turn sends nothing", before, store.revision)
        }
        assertTrue("A real turn is still taken", wheel(canvas, -1f))
        assertEquals("It reached the application", before + 1, store.revision)
        assertEquals("The application is still running", null, store.failure)
        assertEquals("Nothing was refused", emptyList<String>(), store.diagnostics)
        store.close()
    }

    /** A scene that holds focus must let it go: Tab moves focus on (WCAG 2.1.2, no keyboard trap), and Back, Home
     * and the volume keys stay the system's. The scene takes none of them and tells the application nothing. */
    @Test
    fun aFocusedSceneLeavesTabAndTheSystemKeysToThePlatform() {
        for (scrolls in listOf(true, false)) {
            val (store, canvas) = scene(scrolls)
            val before = store.revision
            for (code in listOf(KeyEvent.KEYCODE_TAB, KeyEvent.KEYCODE_BACK, KeyEvent.KEYCODE_HOME, KeyEvent.KEYCODE_VOLUME_UP, KeyEvent.KEYCODE_VOLUME_DOWN)) {
                assertFalse("The scene leaves key $code to the platform (scrolls: $scrolls)", press(canvas, code))
            }
            assertEquals("None of them reached the application (scrolls: $scrolls)", before, store.revision)
            assertTrue("A letter is still the scene's (scrolls: $scrolls)", press(canvas, KeyEvent.KEYCODE_A))
            assertEquals("Its press and its release reached the application (scrolls: $scrolls)", before + 2, store.revision)
            assertEquals("The application is still running (scrolls: $scrolls)", null, store.failure)
            assertEquals("Nothing was refused (scrolls: $scrolls)", emptyList<String>(), store.diagnostics)
            store.close()
        }
    }

    /** One scroll: the pointer's place, both distances and Shift. */
    private data class Scroll(val x: Double, val y: Double, val across: Double, val down: Double, val shift: Boolean)

    private companion object {
        const val WIDE = 300
        const val TALL = 200
    }
}
