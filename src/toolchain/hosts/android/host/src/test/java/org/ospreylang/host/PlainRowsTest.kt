package org.ospreylang.host

import android.graphics.Bitmap
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Space
import android.widget.Switch
import android.widget.TextView
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper
import org.robolectric.shadows.ShadowPopupMenu
import java.io.File

// Every plain row kind a frame can hold, drawn with the platform's own views ([NATIVE-SHM-VIEW]) over Tally's
// real bridge: a written frame is adopted as Tally's would be, each row keeps its view while its kind stays,
// and a row's binding reaches Tally as its typed event — Tally's next frame then replaces the drawn one.

@RunWith(RobolectricTestRunner::class)
class PlainRowsTest {
    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    /** Tally, opened over its bridge, with a page its rows draw into. */
    private fun tally(): Triple<Store, PlainRenderer, LinearLayout> {
        val context = RuntimeEnvironment.getApplication()
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        val renderer = PlainRenderer(context, store)
        store.onFrame = { renderer.render(page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        assertEquals("Tally starts at nought", "0", store.words(2))
        return Triple(store, renderer, page)
    }

    /** A frame of every row kind, wired to Tally's own bindings: 1 adds one, 3 renames, 4 restyles. */
    private fun everyKind(picture: File): Shown {
        val wire = FrameWire()
        val page = wire.row(Kind.COLUMN, spacing = 8.0, fill = 0xFBFA_F7FFL)
        val line = wire.row(Kind.LINE, parent = page, spacing = 4.0)
        wire.row(Kind.LABEL, parent = line, words = "Centred", flags = Flags.CENTRED or Flags.SLANTED, ink = 0x1122_33FF, size = 15.0)
        wire.row(Kind.LABEL, parent = line, words = "Starred", hint = "star", weight = 700, flags = Flags.FIXED_WIDTH)
        wire.row(Kind.LABEL, parent = line, words = "Unknown glyph", hint = "no-such-symbol")
        wire.row(Kind.GAP, parent = line)
        wire.row(Kind.PRESS, parent = line, action = 1, words = "Add one", fill = 0x0B6E_8AFFL, radius = 10.0, padding = 12.0, border = 0x0000_00FF)
        wire.row(Kind.PRESS, parent = line, action = 1, words = "Off", flags = Flags.DISABLED)
        wire.row(Kind.ENTRY, parent = page, action = 3, words = "Zoë", hint = "Name", flags = Flags.ON_COMMIT)
        wire.row(Kind.ENTRY, parent = page, action = 3, words = "", hint = "Secret", flags = Flags.SECRET)
        wire.row(Kind.EDITOR, parent = page, action = 3, words = "one\ntwo", hint = "Notes")
        wire.row(Kind.TOGGLE, parent = page, action = 4, words = "Night", flags = Flags.CHOSEN)
        val picker = wire.row(Kind.PICKER, parent = page, action = 3, words = "Speed", ink = 0xFF00_00FFL)
        wire.row(Kind.OPTION, parent = picker, words = "Slow", hint = "slow", fill = 0xEEEE_EEFFL, radius = 4.0)
        wire.row(Kind.OPTION, parent = picker, words = "Fast", hint = "fast", flags = Flags.CHOSEN)
        wire.row(Kind.RULE, parent = page, ink = 0xCCCC_CCFFL, size = 2.0)
        wire.row(Kind.IMAGE, parent = page, words = picture.path, width = 40.0, height = 40.0)
        val scroll = wire.row(Kind.SCROLL, parent = page, grow = 1.0)
        for (item in 1..3) wire.row(Kind.LABEL, parent = scroll, words = "Item $item")
        val layer = wire.row(Kind.LAYER, parent = page)
        wire.row(Kind.LABEL, parent = layer, words = "Under")
        wire.row(Kind.LABEL, parent = layer, words = "Over")
        val menu = wire.row(Kind.MENU, parent = page)
        wire.row(Kind.PRESS, parent = menu, words = "More")
        wire.row(Kind.PRESS, parent = menu, action = 1, words = "Add from the menu")
        wire.row(Kind.PRESS, parent = menu, action = 4, words = "Restyle from the menu")
        val sheet = wire.row(Kind.SHEET, parent = page, action = 4)
        wire.row(Kind.LABEL, parent = sheet, words = "On the sheet")
        return wire.read()
    }

    @Test
    fun everyRowKindDrawsAndItsBindingsReachTally() {
        val picture = File(RuntimeEnvironment.getApplication().filesDir, "dot.png")
        Bitmap.createBitmap(4, 4, Bitmap.Config.ARGB_8888).compress(Bitmap.CompressFormat.PNG, 100, picture.outputStream())
        val (store, _, page) = tally()
        val shown = everyKind(picture)
        store.adopt(shown)
        val drawn = views(page)
        val texts = drawn.filterIsInstance<TextView>().filter { it !is EditText && it !is Switch }.map { it.text.toString() }
        for (words in listOf("Centred", "Starred", "Unknown glyph", "Add one", "Off", "Speed", "Slow", "Fast", "Item 1", "Item 3", "Under", "Over", "More", "On the sheet", "✕")) {
            assertTrue("\"$words\" is drawn: $texts", texts.contains(words))
        }
        assertTrue("A glyph no symbol names is diagnosed once", store.diagnostics.count { it == "no icon for symbol no-such-symbol" } == 1)
        val fields = drawn.filterIsInstance<EditText>()
        assertEquals("Two entries and an editor", listOf("Zoë", "", "one\ntwo"), fields.map { it.text.toString() })
        assertEquals(listOf("Name", "Secret", "Notes"), fields.map { it.hint.toString() })
        assertTrue("A secret entry hides its words", fields[1].inputType and android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD != 0)
        val night = drawn.filterIsInstance<Switch>().single()
        assertTrue("A chosen switch is on", night.isChecked)
        assertEquals("Night", night.text.toString())
        assertTrue("A disabled press cannot be pressed", drawn.filterIsInstance<TextView>().single { it.text.toString() == "Off" }.isEnabled.not())
        assertNotNull("A picker's options scroll across", drawn.filterIsInstance<HorizontalScrollView>().firstOrNull())
        assertNotNull("A scroll row scrolls", drawn.filterIsInstance<ScrollView>().firstOrNull())
        assertNotNull("A gap is a space", drawn.filterIsInstance<Space>().firstOrNull())
        assertNotNull("A picture row holds its picture", drawn.filterIsInstance<ImageView>().firstOrNull())
        assertTrue("A layer stacks its rows", drawn.filterIsInstance<FrameLayout>().any { layer -> (0 until layer.childCount).map { (layer.getChildAt(it) as? TextView)?.text?.toString() } == listOf("Under", "Over") })

        val kept = drawn.filterIsInstance<EditText>().first()
        store.adopt(shown)
        assertTrue("A row keeps its view while its kind stays", views(page).filterIsInstance<EditText>().first() === kept)

        val before = store.revision
        drawn.filterIsInstance<TextView>().single { it.text.toString() == "Add one" }.performClick()
        ShadowLooper.idleMainLooper()
        assertEquals("Add one reached Tally as its binding, once", "1", store.words(2))
        assertEquals("Tally's next frame replaces the drawn one", 10, store.count)
        assertTrue(store.revision > before)

        store.adopt(everyKind(picture))
        views(page).filterIsInstance<Switch>().single().performClick()
        ShadowLooper.idleMainLooper()
        assertEquals("The switch restyled Tally", "Use day colours", store.words(9))

        store.adopt(everyKind(picture))
        views(page).filterIsInstance<TextView>().single { it.text.toString() == "Fast" }.performClick()
        ShadowLooper.idleMainLooper()
        assertEquals("A picker's option renames Tally with its key", "fast's tally", store.words(1))

        store.adopt(everyKind(picture))
        val entry = views(page).filterIsInstance<EditText>().first()
        entry.requestFocus()
        entry.setText("Ada")
        ShadowLooper.idleMainLooper()
        assertEquals("Every edit of a focused entry renames Tally", "Ada's tally", store.words(1))

        store.adopt(everyKind(picture))
        val committed = views(page).filterIsInstance<EditText>().first()
        committed.onEditorAction(android.view.inputmethod.EditorInfo.IME_ACTION_DONE)
        ShadowLooper.idleMainLooper()
        assertEquals("A commit delivers the entry's words", "Zoë's tally", store.words(1))

        store.adopt(everyKind(picture))
        views(page).filterIsInstance<TextView>().single { it.text.toString() == "✕" }.performClick()
        ShadowLooper.idleMainLooper()
        assertEquals("Dismissing the sheet delivers its action", "Use night colours", store.words(9))

        store.adopt(everyKind(picture))
        val more = views(page).filterIsInstance<TextView>().single { it.text.toString() == "More" }
        assertTrue("A long press on a menu's head opens the rest", more.performLongClick())
        val popup = ShadowPopupMenu.getLatestPopupMenu()
        assertEquals(listOf("Add from the menu", "Restyle from the menu"), (0 until popup.menu.size()).map { popup.menu.getItem(it).title.toString() })
        val item = popup.menu.getItem(0)
        item.javaClass.getMethod("invoke").invoke(item)
        ShadowLooper.idleMainLooper()
        assertEquals("A menu item delivers its own action", "2", store.words(2))

        store.adopt(everyKind(picture))
        val dressed = page.getChildAt(0)
        assertTrue("The frame's column is filled", dressed.background != null)
        val bare = FrameWire().apply { row(Kind.COLUMN); row(Kind.PRESS, parent = 0, action = 1, words = "Bare") }.read()
        store.adopt(bare)
        assertTrue("The column keeps its view", page.getChildAt(0) === dressed)
        assertEquals("A kept column takes back its own surface when the frame names no fill", null, dressed.background)
        assertEquals("...and its own padding", 0, dressed.paddingLeft + dressed.paddingTop)
        store.close()
    }
}
