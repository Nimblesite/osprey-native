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

    @Test
    fun aWheelTurnIsOneScrollInSceneUnitsTowardRightAndBelow() {
        val towardUser = Touch.wheeled(7, 60.0, 40.0, 0.0, -1.0, 80.0, 2.0, false)
        assertEquals("A scroll is kind 14", Touch.SCROLLED, towardUser.kind)
        assertEquals("It names the scene", 7L, towardUser.ordinal)
        assertEquals("The pointer is told in scene units", 30.0 to 20.0, towardUser.x to towardUser.y)
        assertEquals("A wheel has no sideways turn, and a zero is never negative", "0.0", towardUser.words)
        assertEquals("One notch toward the user moves one line down: 80 pixels at 2 pixels a unit", "40.0", towardUser.detail)
        assertFalse("Shift was not held", towardUser.shift)

        val away = Touch.wheeled(7, 0.0, 0.0, 0.5, 2.0, 40.0, 1.0, true)
        assertEquals("Half a notch to the right moves half a line across", "20.0", away.words)
        assertEquals("Two notches away move two lines up", "-80.0", away.detail)
        assertTrue("Shift travels with the scroll", away.shift)
        assertEquals("A still wheel moves nothing", "0.0" to "0.0", Touch.wheeled(7, 0.0, 0.0, 0.0, 0.0, 40.0, 1.0, false).let { it.words to it.detail })
    }

    @Test
    fun aPageKeyIsOneWholeViewFromTheCentre() {
        val down = Touch.paged(4, 300.0, 200.0, down = true, across = false)
        assertEquals("Page Down scrolls from the centre", 150.0 to 100.0, down.x to down.y)
        assertEquals("Page Down moves one view down and nothing across", "0.0" to "200.0", down.words to down.detail)
        assertEquals("It is a scroll for the scene", Touch.SCROLLED to 4L, down.kind to down.ordinal)
        val up = Touch.paged(4, 300.0, 200.0, down = false, across = false)
        assertEquals("Page Up moves one view up", "0.0" to "-200.0", up.words to up.detail)
        val right = Touch.paged(4, 300.0, 200.0, down = true, across = true)
        assertEquals("Shift and Page Down move one view right", "300.0" to "0.0", right.words to right.detail)
        assertFalse("The key's Shift picks the axis and is not sent again", right.shift)
        val left = Touch.paged(4, 300.0, 200.0, down = false, across = true)
        assertEquals("Shift and Page Up move one view left", "-300.0" to "0.0", left.words to left.detail)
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

    private companion object {
        const val WIDE = 300
        const val TALL = 200
    }
}
