package org.ospreylang.host

import android.app.Activity
import android.os.Bundle
import android.os.SystemClock
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
import android.widget.LinearLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLooper

// The splitter between an aside and its pane resizes the aside ([UI-COMPONENTS], [NATIVE-SHM-NODES]). A person
// with a keyboard, a screen reader or a switch must resize it as a finger does (WCAG 2.1.1, 4.1.2,
// [UI-MACHINE-A11Y]): the splitter takes focus, says what it is, tells its range, and every way of moving it
// delivers the same event a drag delivers, inside the aside's least and most. Tally renames itself with the
// words delivered to ordinal 3, so each width is read back over its real bridge.

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w800dp")
class AsideSplitterTest {
    private val context = RuntimeEnvironment.getApplication()

    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    private fun node(kind: String, vararg members: Pair<String, Tree>) = Tree.Obj(mapOf("kind" to Tree.Str(kind)) + members)

    private fun num(value: Int) = Tree.Num(value.toDouble())

    /** Tally over its bridge, with a told page each written frame draws into. */
    private fun tally(): Pair<Store, LinearLayout> {
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        val renderer = ToldRenderer(context, store)
        store.onFrame = { if (it.told) renderer.render(page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        return store to page
    }

    /** Tells an aside on `side`, `width` points wide, and gives its splitter. */
    private fun splitter(store: Store, page: View, side: String, width: Int): View {
        store.adopt(FrameWire().apply {
            region("root", node("aside", "side" to Tree.Str(side), "width" to num(width), "least" to num(LEAST),
                "most" to num(MOST), "event" to num(RENAMES), "aside" to node("text", "text" to Tree.Str("Inspector")),
                "pane" to node("text", "text" to Tree.Str("Pane"))))
        }.read())
        return views(page).filterIsInstance<LinearLayout>()
            .single { it.orientation == LinearLayout.HORIZONTAL && it.childCount == 3 }.getChildAt(1)
    }

    private fun progress(value: Float) = Bundle().apply { putFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE, value) }

    private fun act(handle: View, action: AccessibilityAction, arguments: Bundle? = null): Boolean =
        handle.performAccessibilityAction(action.id, arguments).also { ShadowLooper.idleMainLooper() }

    /** One press of a key: down then up, as a keyboard sends it. Says whether the splitter took the press. */
    private fun key(handle: View, code: Int): Boolean {
        val down = handle.dispatchKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, code))
        handle.dispatchKeyEvent(KeyEvent(KeyEvent.ACTION_UP, code))
        ShadowLooper.idleMainLooper()
        return down
    }

    private fun touch(handle: View, vararg steps: Pair<Int, Float>) {
        val start = SystemClock.uptimeMillis()
        steps.forEachIndexed { step, (action, x) ->
            val motion = MotionEvent.obtain(start, start + step * 16L, action, x, 10f, 0)
            handle.dispatchTouchEvent(motion)
            motion.recycle()
            ShadowLooper.idleMainLooper()
        }
    }

    @Test
    fun theSplitterTakesFocusSaysWhatItIsAndTellsItsRangeAndActions() {
        val (store, page) = tally()
        // The platform describes a view to a screen reader only once it is in a window.
        Robolectric.buildActivity(Activity::class.java).setup().get().setContentView(page)
        ShadowLooper.idleMainLooper()
        val handle = splitter(store, page, "leading", 250)
        val info = handle.createAccessibilityNodeInfo()
        assertTrue("A keyboard can move to the splitter", handle.isFocusable)
        assertEquals("A screen reader hears that it takes focus, is there to use and matters",
            listOf(true, true, true), listOf(info.isFocusable, info.isEnabled, info.isImportantForAccessibility))
        assertTrue("A keyboard's focus and a screen reader's focus can both move to it", info.actionList.containsAll(
            listOf(AccessibilityAction.ACTION_FOCUS, AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS)))
        assertEquals("It is the platform's adjustable control", "android.widget.SeekBar", info.className)
        assertEquals("It says what it does in plain words", "Resize side panel", info.contentDescription)
        assertEquals("Its range is whole points", AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_INT, info.rangeInfo.type)
        assertEquals("Its least, most and present width", listOf(100f, 300f, 250f),
            listOf(info.rangeInfo.min, info.rangeInfo.max, info.rangeInfo.current))
        for (action in listOf(AccessibilityAction.ACTION_SCROLL_FORWARD, AccessibilityAction.ACTION_SCROLL_BACKWARD, AccessibilityAction.ACTION_SET_PROGRESS))
            assertTrue("Between its ends it takes range action ${action.id}", action in info.actionList)

        val widest = splitter(store, page, "leading", MOST).createAccessibilityNodeInfo()
        assertEquals("A later frame's width is the present value", 300f, widest.rangeInfo.current)
        assertFalse("At its most it cannot widen", AccessibilityAction.ACTION_SCROLL_FORWARD in widest.actionList)
        assertTrue("At its most it can narrow and be set", widest.actionList.containsAll(
            listOf(AccessibilityAction.ACTION_SCROLL_BACKWARD, AccessibilityAction.ACTION_SET_PROGRESS)))

        val narrowest = splitter(store, page, "trailing", LEAST).createAccessibilityNodeInfo()
        assertEquals("A trailing aside tells the same range", listOf(100f, 300f, 100f),
            listOf(narrowest.rangeInfo.min, narrowest.rangeInfo.max, narrowest.rangeInfo.current))
        assertFalse("At its least it cannot narrow", AccessibilityAction.ACTION_SCROLL_BACKWARD in narrowest.actionList)
        assertTrue("At its least it can widen and be set", narrowest.actionList.containsAll(
            listOf(AccessibilityAction.ACTION_SCROLL_FORWARD, AccessibilityAction.ACTION_SET_PROGRESS)))
        assertEquals("Either side says the same words", "Resize side panel", narrowest.contentDescription)
        store.close()
    }

    @Test
    fun eachRangeActionDeliversTheWidthItAsksForInsideTheLeastAndMost() {
        val (store, page) = tally()
        for (side in listOf("leading", "trailing")) {
            assertTrue(act(splitter(store, page, side, 250), AccessibilityAction.ACTION_SCROLL_FORWARD))
            assertEquals("$side: forward widens one step: 250 + 16", "266's tally", store.words(1))
            assertTrue(act(splitter(store, page, side, 250), AccessibilityAction.ACTION_SCROLL_BACKWARD))
            assertEquals("$side: backward narrows one step: 250 - 16", "234's tally", store.words(1))
            assertTrue(act(splitter(store, page, side, 295), AccessibilityAction.ACTION_SCROLL_FORWARD))
            assertEquals("$side: forward stops at the most", "300's tally", store.words(1))
            assertTrue(act(splitter(store, page, side, 105), AccessibilityAction.ACTION_SCROLL_BACKWARD))
            assertEquals("$side: backward stops at the least", "100's tally", store.words(1))
            assertTrue(act(splitter(store, page, side, 250), AccessibilityAction.ACTION_SET_PROGRESS, progress(180f)))
            assertEquals("$side: a set delivers the width it names", "180's tally", store.words(1))
            assertTrue(act(splitter(store, page, side, 250), AccessibilityAction.ACTION_SET_PROGRESS, progress(999f)))
            assertEquals("$side: a set past the most delivers the most", "300's tally", store.words(1))
            assertTrue(act(splitter(store, page, side, 250), AccessibilityAction.ACTION_SET_PROGRESS, progress(5f)))
            assertEquals("$side: a set under the least delivers the least", "100's tally", store.words(1))
            val unset = splitter(store, page, side, 250)
            val frames = store.revision
            assertFalse("$side: a set that names no width is refused", act(unset, AccessibilityAction.ACTION_SET_PROGRESS))
            assertEquals("$side: and delivers nothing, so Tally answers with no frame", frames, store.revision)
        }
        assertEquals("Nothing was refused by the bridge", emptyList<String>(), store.diagnostics)
        store.close()
    }

    @Test
    fun anArrowKeyMovesTheSplitterOneStepTheWayADragThatWayDoes() {
        val (store, page) = tally()
        assertTrue(key(splitter(store, page, "leading", 250), KeyEvent.KEYCODE_DPAD_RIGHT))
        assertEquals("Right widens a leading aside: 250 + 16", "266's tally", store.words(1))
        assertTrue(key(splitter(store, page, "leading", 250), KeyEvent.KEYCODE_DPAD_LEFT))
        assertEquals("Left narrows a leading aside: 250 - 16", "234's tally", store.words(1))
        assertTrue(key(splitter(store, page, "trailing", 150), KeyEvent.KEYCODE_DPAD_LEFT))
        assertEquals("Left widens a trailing aside: 150 + 16", "166's tally", store.words(1))
        assertTrue(key(splitter(store, page, "trailing", 150), KeyEvent.KEYCODE_DPAD_RIGHT))
        assertEquals("Right narrows a trailing aside: 150 - 16", "134's tally", store.words(1))

        assertTrue(key(splitter(store, page, "leading", 295), KeyEvent.KEYCODE_DPAD_RIGHT))
        assertEquals("Right stops a leading aside at its most", "300's tally", store.words(1))
        assertTrue(key(splitter(store, page, "leading", 105), KeyEvent.KEYCODE_DPAD_LEFT))
        assertEquals("Left stops a leading aside at its least", "100's tally", store.words(1))
        assertTrue(key(splitter(store, page, "trailing", 295), KeyEvent.KEYCODE_DPAD_LEFT))
        assertEquals("Left stops a trailing aside at its most", "300's tally", store.words(1))
        assertTrue(key(splitter(store, page, "trailing", 105), KeyEvent.KEYCODE_DPAD_RIGHT))
        assertEquals("Right stops a trailing aside at its least", "100's tally", store.words(1))

        val handle = splitter(store, page, "leading", 250)
        val frames = store.revision
        for (other in listOf(KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN, KeyEvent.KEYCODE_A))
            assertFalse("Key $other is not the splitter's", key(handle, other))
        assertEquals("Another key delivers nothing, so Tally answers with no frame", frames, store.revision)
        store.close()
    }

    @Test
    @Config(qualifiers = "w800dp-xxhdpi")
    fun onADenseScreenTheEdgeStaysUnderTheFinger() {
        val (store, page) = tally()
        assertEquals("Three pixels to a point", 3f, context.resources.displayMetrics.density)
        for ((side, dragged) in listOf("leading" to 60f, "trailing" to -60f)) {
            val handle = splitter(store, page, side, 200)
            val column = (handle.parent as ViewGroup).let { it.getChildAt(if (side == "leading") 0 else 2) }
            touch(handle, MotionEvent.ACTION_DOWN to 500f, MotionEvent.ACTION_MOVE to 500f + dragged)
            assertEquals("60 pixels are 20 points, previewed under the finger, $side", 660, column.layoutParams.width)
            touch(handle, MotionEvent.ACTION_UP to 500f + dragged)
            assertEquals("and delivered in points, $side", "220's tally", store.words(1))
        }
        store.close()
    }

    @Test
    fun aTapIsAClickAndADragStillDeliversTheWidthItMoved() {
        val (store, page) = tally()
        val handle = splitter(store, page, "leading", 250)
        var clicks = 0
        handle.setOnClickListener { clicks++ }
        touch(handle, MotionEvent.ACTION_DOWN to 500f, MotionEvent.ACTION_UP to 500f)
        assertEquals("A touch that does not move is one click", 1, clicks)
        assertEquals("A tap delivers the width the aside has", "250's tally", store.words(1))
        touch(handle, MotionEvent.ACTION_DOWN to 500f, MotionEvent.ACTION_MOVE to 520f, MotionEvent.ACTION_UP to 540f)
        assertEquals("A drag is not a click", 1, clicks)
        assertEquals("Dragging the splitter 40 pixels right delivers 250 + 40", "290's tally", store.words(1))
        store.close()
    }

    private companion object {
        /** Tally's binding that renames it. */
        const val RENAMES = 3
        const val LEAST = 100
        const val MOST = 300
    }
}
