package org.ospreylang.host

import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

// Compact phone layout for split and aside ([NATIVE-HOSTS-MOBILE]): verifies width detection,
// index clamping, pane titles, single-pane navigation on compact phone widths (360dp), and
// clean transition back to side-by-side columns on regular widths.

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp")
class CompactLayoutTest {
    private val context = RuntimeEnvironment.getApplication()

    @After
    fun resetOverride() {
        CompactLayout.compactOverride = null
    }

    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { g -> (0 until g.childCount).flatMap { views(g.getChildAt(it)) } } ?: emptyList())

    private fun words(root: View) = views(root).filterIsInstance<TextView>().map { it.text.toString() }

    private fun node(kind: String, vararg members: Pair<String, Tree>) = Tree.Obj(mapOf("kind" to Tree.Str(kind)) + members)

    private fun text(words: String) = node("text", "text" to Tree.Str(words))

    private fun num(value: Int) = Tree.Num(value.toDouble())

    private fun tally(): Pair<Store, LinearLayout> {
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        val renderer = ToldRenderer(context, store)
        store.onFrame = { if (it.told) renderer.render(page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        return store to page
    }

    private fun tell(store: Store, root: Tree) =
        store.adopt(FrameWire().apply { region("root", root) }.read())

    private fun tapTag(page: View, tag: String) {
        val target = views(page).single { it.tag == tag }
        assertTrue("Tapping $tag succeeds", target.performClick())
    }

    @Test
    fun helpersDetectCompactClampIndicesAndResolveTitles() {
        assertTrue("360dp phone width is compact", CompactLayout.isCompact(context))
        assertTrue(CompactLayout.isCompact(context, override = true))
        assertFalse(CompactLayout.isCompact(context, override = false))

        assertEquals(0, CompactLayout.clampedIndex(-3, 3))
        assertEquals(1, CompactLayout.clampedIndex(1, 3))
        assertEquals(2, CompactLayout.clampedIndex(9, 3))
        assertEquals(0, CompactLayout.clampedIndex(1, 0))

        val titled = node("screen", "title" to Tree.Str("Drives"))
        val plain = node("stack")
        assertEquals("Drives", CompactLayout.paneTitle(titled, 0))
        assertEquals("Sidebar", CompactLayout.paneTitle(plain, 0))
        assertEquals("Detail", CompactLayout.paneTitle(plain, 1))
        assertEquals("Pane 3", CompactLayout.paneTitle(plain, 2))
    }

    @Test
    fun compactSplitCollapsesThreePanesNavigatesBetweenThemAndTransitionsToWide() {
        val (store, page) = tally()
        val three = node("split", "children" to Tree.Arr(listOf(
            node("screen", "title" to Tree.Str("Drives"), "subtitle" to Tree.Str(""), "children" to Tree.Arr(listOf(text("SSD")))),
            text("Folders"),
            text("Inspector"),
        )))
        tell(store, three)
        assertTrue("First pane shows by default: ${words(page)}", words(page).containsAll(listOf("Drives", "Detail", "Pane 3", "SSD")))
        assertFalse("Second pane hidden until chosen", words(page).contains("Folders"))
        assertFalse("Third pane hidden until chosen", words(page).contains("Inspector"))

        tapTag(page, "split-pane-1")
        assertTrue("Tapping Detail shows second pane: ${words(page)}", words(page).contains("Folders"))
        assertFalse("First pane hidden after switching", words(page).contains("SSD"))

        tapTag(page, "split-pane-2")
        assertTrue("Tapping Pane 3 shows third pane: ${words(page)}", words(page).contains("Inspector"))

        // Shrinking panes clamps the selected index cleanly.
        tell(store, node("split", "children" to Tree.Arr(listOf(text("Left"), text("Right")))))
        assertTrue("Shrinking clamps to last remaining pane: ${words(page)}", words(page).contains("Right"))
        assertFalse("Dropped pane title removed", words(page).contains("Pane 3"))

        // Expanding to regular width restores side-by-side layout cleanly.
        CompactLayout.compactOverride = false
        tell(store, node("split", "children" to Tree.Arr(listOf(text("Left"), text("Right")))))
        assertTrue("Wide split shows both panes side by side: ${words(page)}", words(page).containsAll(listOf("Left", "Right")))
        assertTrue("No compact nav buttons on wide split", views(page).none { it.tag == "split-pane-0" })
        store.close()
    }

    @Test
    fun compactAsideTogglesBetweenPaneAndAsideAndTransitionsToWide() {
        val (store, page) = tally()
        val asideTree = node("aside",
            "side" to Tree.Str("trailing"), "width" to num(240), "least" to num(120), "most" to num(360), "event" to num(3),
            "aside" to text("Inspector Panel"), "pane" to text("Main Canvas"))
        tell(store, asideTree)
        assertTrue("Pane shows first with Show Aside toggle: ${words(page)}", words(page).containsAll(listOf("Show Aside", "Main Canvas")))
        assertFalse("Aside hidden until toggled", words(page).contains("Inspector Panel"))

        tapTag(page, "aside-compact-toggle")
        assertTrue("Tapping toggle reveals aside: ${words(page)}", words(page).containsAll(listOf("Back to Pane", "Inspector Panel")))
        assertFalse("Main pane hidden while viewing aside", words(page).contains("Main Canvas"))

        // A subsequent frame preserves showingAside while updating content.
        tell(store, node("aside",
            "side" to Tree.Str("leading"), "width" to num(200), "least" to num(100), "most" to num(300), "event" to num(3),
            "aside" to text("Updated Inspector"), "pane" to text("Updated Canvas")))
        assertTrue("Frame update preserves aside view: ${words(page)}", words(page).containsAll(listOf("Back to Pane", "Updated Inspector")))

        tapTag(page, "aside-compact-toggle")
        assertTrue("Tapping Back to Pane returns to main pane: ${words(page)}", words(page).containsAll(listOf("Show Aside", "Updated Canvas")))

        // Expanding to wide restores side-by-side 3-child aside cleanly.
        CompactLayout.compactOverride = false
        tell(store, asideTree)
        assertTrue("Wide aside shows both columns: ${words(page)}", words(page).containsAll(listOf("Main Canvas", "Inspector Panel")))
        assertTrue("No compact toggle on wide aside", views(page).none { it.tag == "aside-compact-toggle" })
        store.close()
    }
}
