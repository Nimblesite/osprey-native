package org.ospreylang.host

import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowDialog
import org.robolectric.shadows.ShadowLooper
import org.robolectric.shadows.ShadowPopupMenu

// Told component kinds no example application draws on Android, told in written frames over Tally's real
// bridge ([NATIVE-SHM-NODES], [UI-COMPONENTS]): each frame redraws what changed, and a control's event
// reaches Tally by its ordinal — ordinal 1 adds one, ordinal 3 renames the tally with the words delivered.

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w800dp")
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

    private fun tell(store: Store, root: Tree, theme: Tree? = null) =
        store.adopt(FrameWire().apply { theme?.let(::theme); region("root", root) }.read())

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

    private fun tab(key: String, label: String, page: String) =
        Tree.Obj(mapOf("key" to Tree.Str(key), "label" to Tree.Str(label), "child" to text(page)))

    private fun tabs(selected: String, vararg tabs: Tree) =
        node("tabs", "selected" to Tree.Str(selected), "event" to num(3), "tabs" to Tree.Arr(tabs.toList()))

    private fun press(page: View, words: String) {
        var view: View? = views(page).filterIsInstance<TextView>().single { it.text.toString() == words }
        while (view != null && !view.isClickable) view = view.parent as? View
        assertTrue("\"$words\" presses", view?.performClick() == true)
        ShadowLooper.idleMainLooper()
    }

    @Test
    fun tabsChooseTheirPageAndTheirFacesFollowEveryFrame() {
        val (store, page) = tally()
        tell(store, tabs("a", tab("a", "Alpha", "Page A"), tab("b", "", "Page B"), tab("c", "Gamma", "Page C")))
        assertTrue("The faces and the chosen page draw: ${words(page)}", words(page).containsAll(listOf("Alpha", "b", "Gamma", "Page A")))
        assertFalse("An unchosen page is not drawn", words(page).contains("Page B"))
        press(page, "b")
        assertEquals("A face delivers its tab's key", "b's tally", store.words(1))
        tell(store, tabs("b", tab("a", "Alpha", "Page A"), tab("b", "Beta", "Page B")))
        assertEquals("The chosen page replaces the last, and a tab the frame dropped leaves", listOf("Alpha", "Beta", "Page B"), words(page).filter { it.isNotEmpty() })
        tell(store, tabs("z", tab("a", "Alpha", "Page A")))
        assertEquals("A choice no tab holds draws no page", listOf("Alpha"), words(page).filter { it.isNotEmpty() })
        store.close()
    }

    private fun dialog(title: String, event: Int, body: Tree) =
        node("dialog", "title" to Tree.Str(title), "event" to num(event), "body" to body)

    @Test
    fun aDialogRedrawsItsBodyDeliversItsCancelAndLeavesWithItsFrame() {
        val (store, page) = tally()
        tell(store, node("stack", "children" to Tree.Arr(listOf(text("Behind"), dialog("Confirm", 1, text("Sure?"))))))
        val card = ShadowDialog.getLatestDialog()
        assertTrue("The dialog is presented", card.isShowing)
        assertTrue("Its body draws: ${words(card.window!!.decorView)}", words(card.window!!.decorView).contains("Sure?"))
        tell(store, node("stack", "children" to Tree.Arr(listOf(text("Behind"), dialog("Confirm", 1, node("stack", "children" to Tree.Arr(listOf(text("Really?"), text("Truly?")))))))))
        assertTrue("The same card shows", ShadowDialog.getLatestDialog() === card && card.isShowing)
        val now = words(card.window!!.decorView)
        assertTrue("A later frame redraws its body: $now", now.containsAll(listOf("Really?", "Truly?")) && !now.contains("Sure?"))
        card.cancel()
        ShadowLooper.idleMainLooper()
        assertEquals("Cancelling delivers the dialog's event", "1", store.words(2))

        tell(store, node("stack", "children" to Tree.Arr(listOf(text("Behind"), dialog("Again", 4, text("Once more"))))))
        val again = ShadowDialog.getLatestDialog()
        assertTrue("A cancelled card is presented anew", again !== card && again.isShowing)
        tell(store, node("stack", "children" to Tree.Arr(listOf(text("Behind")))))
        assertFalse("A frame without the dialog dismisses its card", again.isShowing)
        tell(store, node("stack", "children" to Tree.Arr(listOf(text("Behind"), dialog("Third", 4, text("Third time"))))))
        val third = ShadowDialog.getLatestDialog()
        tell(store, node("stack", "children" to Tree.Arr(listOf(text("Behind"), text("Not a dialog")))))
        assertFalse("A dialog whose seat turns another kind dismisses its card", third.isShowing)
        assertTrue(words(page).containsAll(listOf("Behind", "Not a dialog")))
        store.close()
    }

    private fun held(items: List<Pair<String, Int>>) = node("context-menu", "body" to text("Hold me"),
        "items" to Tree.Arr(items.mapIndexed { at, (words, event) -> Tree.Obj(mapOf((if (at == 0) "label" else "title") to Tree.Str(words), "event" to num(event))) }))

    private fun hold(page: View): List<String> {
        val body = views(page).filterIsInstance<TextView>().single { it.text.toString() == "Hold me" }
        assertTrue("A keyboard reaches the menu: its body takes focus, where holding Enter is the long press", body.isFocusable)
        assertTrue("A long press opens the menu", body.performLongClick())
        val menu = ShadowPopupMenu.getLatestPopupMenu().menu
        return (0 until menu.size()).map { menu.getItem(it).title.toString() }
    }

    @Test
    fun aContextMenuOffersTheItemsTheLatestFrameToldAndEachDeliversItsOwnEvent() {
        val (store, page) = tally()
        tell(store, held(listOf("Add" to 1, "Restyle" to 4)))
        assertEquals("A label or a title names an item", listOf("Add", "Restyle"), hold(page))
        tell(store, held(listOf("Add twice" to 1)))
        assertEquals("The menu offers the latest frame's items", listOf("Add twice"), hold(page))
        val item = ShadowPopupMenu.getLatestPopupMenu().menu.getItem(0)
        item.javaClass.getMethod("invoke").invoke(item)
        ShadowLooper.idleMainLooper()
        assertEquals("The item delivers its own event", "1", store.words(2))
        store.close()
    }

    private fun children(kind: String, vararg kids: String) = node(kind, "children" to Tree.Arr(kids.map(::text)))

    @Test
    fun columnsKeepTheirViewsWhenTheirContainerChangesKind() {
        val (store, page) = tally()
        tell(store, children("stack", "Left", "Right"))
        val left = views(page).filterIsInstance<TextView>().single { it.text.toString() == "Left" }
        tell(store, children("split", "Left", "Right"))
        assertTrue("A split seats the kept views the stack held: ${words(page)}", words(page).containsAll(listOf("Left", "Right")))
        assertEquals("The first pane is the sidebar's width", (264 * density).toInt(), left.layoutParams.width)
        tell(store, children("split", "Only"))
        assertEquals("A pane the frame dropped leaves, and a lone pane fills", listOf("Only"), words(page))
        assertEquals(0, views(page).filterIsInstance<TextView>().single().layoutParams.width)
        tell(store, node("screen", "title" to Tree.Str("Title"), "subtitle" to Tree.Str(""), "toolbar" to Tree.Arr(listOf(text("Tool"))),
            "children" to Tree.Arr(listOf(text("Body")))))
        assertTrue("A screen draws its heading, toolbar and body: ${words(page)}", words(page).containsAll(listOf("Title", "Tool", "Body")))
        store.close()
    }

    private val palette = Tree.Obj(mapOf("tokens" to Tree.Arr(listOf("card" to "#F0E0D0", "rule" to "#102030", "selection" to "#C0D0E0").map { (name, hex) ->
        Tree.Obj(mapOf("name" to Tree.Str(name), "light" to Tree.Str(hex), "dark" to Tree.Str(hex))) })))

    private fun framed(body: Tree, vararg style: Pair<String, Tree>) = node("framed", "style" to Tree.Obj(style.toMap()), "body" to body)

    @Test
    fun aFrameDrawsItsSurfaceEachEdgeItsScrollerAndTheGroupedRowsItAuthors() {
        val (store, page) = tally()
        tell(store, framed(text("Card"), "fill" to Tree.Str("card"), "line" to Tree.Str("rule"), "radius" to num(8)), palette)
        val box = page.getChildAt(0)
        assertTrue("A filled, lined frame wears a rounded surface", box.background is android.graphics.drawable.GradientDrawable)
        assertEquals("...and no single edge", null, box.foreground)
        for (edge in listOf("top", "bottom", "left", "right")) {
            tell(store, framed(text("Edged"), "line" to Tree.Str("rule"), "lineEdge" to Tree.Str(edge)), palette)
            assertEquals("A frame lined on its $edge edge alone has no surface", null, box.background)
            val line = box.foreground
            assertTrue("...and draws that edge over its body", line != null)
            line!!.setBounds(0, 0, 20, 10)
            line.draw(android.graphics.Canvas(android.graphics.Bitmap.createBitmap(20, 10, android.graphics.Bitmap.Config.ARGB_8888)))
        }
        tell(store, framed(text("Bare")), palette)
        assertEquals("A frame naming no fill or line wears nothing", null, box.background)
        assertEquals(null, box.foreground)

        for (scrolls in listOf(true, false, true, true, false)) {
            tell(store, framed(text("Long"), "scrollY" to Tree.Bit(scrolls)), palette)
            val held = (box as ViewGroup).getChildAt(0)
            assertEquals("A frame scrolls its body exactly when it asks to ($scrolls)", scrolls, held is android.widget.ScrollView)
            assertEquals("The frame holds one child", 1, box.childCount)
            assertEquals("The body is drawn once", listOf("Long"), words(page))
        }

        fun entry(key: String, group: String, words: String) =
            Tree.Obj(mapOf("key" to Tree.Str(key), "group" to Tree.Str(group), "symbol" to Tree.Str("star"), "child" to text(words)))
        fun list(selected: String, vararg rows: Tree) =
            framed(node("rows", "selected" to Tree.Str(selected), "event" to num(3), "rows" to Tree.Arr(rows.toList())), "flatRows" to Tree.Bit(true))
        tell(store, list("b", entry("a", "Fruit", "Apple"), entry("b", "Fruit", "Banana"), entry("c", "Veg", "Carrot"), entry("d", "", "Loose")), palette)
        assertEquals("Each group's heading leads its consecutive rows", listOf("Fruit", "Apple", "Banana", "Veg", "Carrot", "Loose"), words(page))
        press(page, "Carrot")
        assertEquals("A row delivers its key", "c's tally", store.words(1))
        tell(store, list("a", entry("a", "Fruit", "Apple")), palette)
        assertEquals("Rows and headings the frame dropped leave", listOf("Fruit", "Apple"), words(page))
        store.close()
    }
}
