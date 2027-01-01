package org.ospreylang.host

import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.LinearLayout
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper

// Text a person types or pastes into a field reaches the application as a control event ([NATIVE-SHM-EVENT]).
// No event text may carry the NUL character: the bridge refuses it and the application stops. Pasted text can
// hold one, so a field never takes it in, and what the field shows is what the application hears.

@RunWith(RobolectricTestRunner::class)
class FieldTextTest {
    private val context = RuntimeEnvironment.getApplication()

    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    /** Tally over its bridge, drawing each frame into one page with `draw`. */
    private fun tally(draw: (Store, LinearLayout) -> Unit): Pair<Store, LinearLayout> {
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        store.onFrame = { draw(it, page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        return store to page
    }

    /** Puts `pasted` into the page's focused field, as a paste or a keyboard does, and says what the field holds. */
    private fun paste(page: View, pasted: String): String {
        val input = views(page).filterIsInstance<EditText>().first()
        input.requestFocus()
        input.setText(pasted)
        ShadowLooper.idleMainLooper()
        return input.text.toString()
    }

    private fun assertRenamed(store: Store, held: String, path: String) {
        assertEquals("$path: the application is still running", null, store.failure)
        assertEquals("$path: the field holds the text without its NUL characters", CLEAN, held)
        assertEquals("$path: the application heard what the field shows", "$CLEAN's tally", store.words(1))
        assertEquals("$path: nothing was refused", emptyList<String>(), store.diagnostics)
    }

    @Test
    fun aToldFieldTakesInNoNulCharacterAndTheApplicationKeepsRunning() {
        var drawn: ToldRenderer? = null
        val (store, page) = tally { held, into ->
            val told = drawn ?: ToldRenderer(context, held).also { drawn = it }
            if (held.told) told.render(into)
        }
        val field = Tree.Obj(mapOf("kind" to Tree.Str("field"), "label" to Tree.Str("Name"), "value" to Tree.Str("Ada"),
            "prompt" to Tree.Str("Name prompt"), "commit" to Tree.Str("live"), "event" to Tree.Num(RENAMES.toDouble())))
        store.adopt(FrameWire().apply { region("root", field) }.read())
        assertRenamed(store, paste(page, DIRTY), "A told field")
        store.close()
    }

    @Test
    fun aRowFieldTakesInNoNulCharacterAndTheApplicationKeepsRunning() {
        var drawn: PlainRenderer? = null
        val (store, page) = tally { held, into -> (drawn ?: PlainRenderer(context, held).also { drawn = it }).render(into) }
        val wire = FrameWire()
        val column = wire.row(Kind.COLUMN)
        wire.row(Kind.ENTRY, parent = column, action = RENAMES, words = "Ada", hint = "Name")
        store.adopt(wire.read())
        assertRenamed(store, paste(page, DIRTY), "A row field")
        store.close()
    }

    private companion object {
        /** Tally's binding that renames it. */
        const val RENAMES = 3L
        const val DIRTY = "Gra\u0000ce \u0000Hopper\u0000"
        const val CLEAN = "Grace Hopper"
    }
}
