package org.ospreylang.host

import android.os.SystemClock
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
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

    /** One scroll: the pointer's place, both distances and Shift. */
    private data class Scroll(val x: Double, val y: Double, val across: Double, val down: Double, val shift: Boolean)

    private companion object {
        const val WIDE = 300
        const val TALL = 200
    }
}
