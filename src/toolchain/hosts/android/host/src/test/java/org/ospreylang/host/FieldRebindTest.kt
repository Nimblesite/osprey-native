package org.ospreylang.host

import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.LinearLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper

// A field keeps its view across frames, and a later frame may bind that view to another action
// ([NATIVE-SHM-EVENT], [NATIVE-SHM-VIEW]). One edit by a person is then one control event, to the action the
// latest frame named: never a second event, and never one to the action an earlier frame named. Tally hears
// ordinal 1 as "add one" and ordinal 3 as its new name, so both are read back over its real bridge.

@RunWith(RobolectricTestRunner::class)
class FieldRebindTest {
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

    private fun field(page: View) = views(page).filterIsInstance<EditText>().single()

    /** One edit by a person: the page's field holds focus and takes `typed` once. */
    private fun type(page: View, typed: String) {
        val input = field(page)
        input.requestFocus()
        input.setText(typed)
        ShadowLooper.idleMainLooper()
    }

    /** Every word Tally's latest frame shows. */
    private fun shown(store: Store) = (0 until ROWS).map(store::words)

    private fun assertHeardOnce(store: Store, path: String) {
        assertEquals("$path: the application is still running", null, store.failure)
        assertEquals("$path: the edit reached the action the latest frame named", "$TYPED's tally", store.words(1))
        assertEquals("$path: the action the earlier frame named heard nothing, so the figure is still nought: ${shown(store)}",
            listOf(NOUGHT), shown(store).filter { it == NOUGHT || it == ONE })
        assertEquals("$path: nothing was refused", emptyList<String>(), store.diagnostics)
    }

    private fun rows(action: Long) = FrameWire().apply {
        row(Kind.ENTRY, parent = row(Kind.COLUMN), action = action, words = "Ada", hint = "Name")
    }.read()

    @Test
    fun aRowFieldAFrameReboundDeliversOneEditOnceToItsLatestAction() {
        var drawn: PlainRenderer? = null
        val (store, page) = tally { held, into -> (drawn ?: PlainRenderer(context, held).also { drawn = it }).render(into) }
        store.adopt(rows(ADDS))
        val first = field(page)
        store.adopt(rows(RENAMES))
        assertSame("The later frame keeps the field's view", first, field(page))
        val before = store.revision
        type(page, TYPED)
        assertEquals("One edit is one event, so Tally answers with one frame", before + 1, store.revision)
        assertHeardOnce(store, "A row field")
        store.close()
    }

    private fun told(event: Long) = FrameWire().apply {
        region("root", Tree.Obj(mapOf("kind" to Tree.Str("field"), "label" to Tree.Str("Name"), "value" to Tree.Str("Ada"),
            "prompt" to Tree.Str("Name prompt"), "commit" to Tree.Str("live"), "event" to Tree.Num(event.toDouble()))))
    }.read()

    @Test
    fun aToldFieldAFrameReboundDeliversOneEditOnceToItsLatestAction() {
        var drawn: ToldRenderer? = null
        val (store, page) = tally { held, into ->
            val renderer = drawn ?: ToldRenderer(context, held).also { drawn = it }
            if (held.told) renderer.render(into)
        }
        store.adopt(told(ADDS))
        val first = field(page)
        store.adopt(told(RENAMES))
        assertSame("The later frame keeps the field's view", first, field(page))
        val before = store.revision
        type(page, TYPED)
        assertEquals("One edit is one event, so Tally answers with one frame", before + 1, store.revision)
        assertHeardOnce(store, "A told field")
        store.close()
    }

    private companion object {
        /** Tally's binding that adds one to its figure. */
        const val ADDS = 1L
        /** Tally's binding that renames it. */
        const val RENAMES = 3L
        const val TYPED = "Grace Hopper"
        const val NOUGHT = "0"
        const val ONE = "1"
        /** More rows than any frame Tally draws. */
        const val ROWS = 64
    }
}
