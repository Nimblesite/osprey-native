package org.ospreylang.host

import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper

// Told component kinds no example application draws on Android, told in written frames over Tally's real
// bridge ([NATIVE-SHM-NODES], [UI-COMPONENTS]): each frame redraws what changed, and a control's event
// reaches Tally by its ordinal — ordinal 1 adds one, ordinal 3 renames the tally with the words delivered.

@RunWith(RobolectricTestRunner::class)
class ToldGalleryTest {
    private val context = RuntimeEnvironment.getApplication()
    private val density = context.resources.displayMetrics.density

    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    private fun words(root: View) = views(root).filterIsInstance<TextView>().map { it.text.toString() }

    private fun node(kind: String, vararg members: Pair<String, Tree>) = Tree.Obj(mapOf("kind" to Tree.Str(kind)) + members)

    private fun text(words: String) = node("text", "text" to Tree.Str(words))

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

    private fun tell(store: Store, root: Tree) = store.adopt(FrameWire().apply { region("root", root) }.read())

    private fun aside(side: String, width: Int, inspector: String, pane: String) = node("aside",
        "side" to Tree.Str(side), "width" to num(width), "least" to num(100), "most" to num(300), "event" to num(3),
        "aside" to text(inspector), "pane" to text(pane))

    /** The aside's row of three: a column, the splitter and the pane, in the order its side spells. */
    private fun asideRow(page: View) =
        views(page).filterIsInstance<LinearLayout>().single { it.orientation == LinearLayout.HORIZONTAL && it.childCount == 3 }

    /** The aside's seat holding `held`. */
    private fun columnOf(page: View, held: String): View =
        asideRow(page).let { row -> (0 until row.childCount).map(row::getChildAt).single { words(it).contains(held) } }

    private fun drag(handle: View, from: Float, to: Float) {
        val start = SystemClock.uptimeMillis()
        listOf(MotionEvent.ACTION_DOWN to from, MotionEvent.ACTION_MOVE to (from + to) / 2, MotionEvent.ACTION_MOVE to to, MotionEvent.ACTION_UP to to)
            .forEachIndexed { step, (action, x) ->
                val motion = MotionEvent.obtain(start, start + step * 16L, action, x, 10f, 0)
                handle.dispatchTouchEvent(motion)
                motion.recycle()
                ShadowLooper.idleMainLooper()
            }
    }

    @Test
    fun anAsideRedrawsItsColumnsSizesItsOwnColumnOnEitherSideAndADragDeliversTheWidthItMoved() {
        val (store, page) = tally()
        tell(store, aside("leading", 200, "Inspector A", "Pane A"))
        assertTrue("Both columns draw: ${words(page)}", words(page).containsAll(listOf("Inspector A", "Pane A")))
        assertEquals("The leading column takes the aside's width", (200 * density).toInt(), columnOf(page, "Inspector A").layoutParams.width)

        tell(store, aside("leading", 250, "Inspector B", "Pane B"))
        assertTrue("A later frame redraws both columns: ${words(page)}", words(page).containsAll(listOf("Inspector B", "Pane B")))
        assertEquals("The column follows the frame's width", (250 * density).toInt(), columnOf(page, "Inspector B").layoutParams.width)

        drag(asideRow(page).getChildAt(1), 500f, 540f)
        assertEquals("Dragging the splitter 40 pixels right delivers 250 + 40", "290's tally", store.words(1))

        tell(store, aside("trailing", 150, "Inspector C", "Pane C"))
        assertTrue("A trailing aside draws its columns: ${words(page)}", words(page).containsAll(listOf("Inspector C", "Pane C")))
        assertEquals("A trailing aside sizes its own column, not the pane", (150 * density).toInt(), columnOf(page, "Inspector C").layoutParams.width)
        assertTrue("A trailing aside's column sits last", asideRow(page).getChildAt(2) === columnOf(page, "Inspector C"))
        drag(asideRow(page).getChildAt(1), 500f, 470f)
        assertEquals("Dragging a trailing splitter left widens its column: 150 + 30", "180's tally", store.words(1))

        tell(store, aside("trailing", 150, "Inspector D", "Pane D"))
        drag(asideRow(page).getChildAt(1), 500f, 100f)
        assertEquals("A drag past the most delivers the most", "300's tally", store.words(1))
        store.close()
    }
}
