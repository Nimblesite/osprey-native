package org.ospreylang.host

import android.graphics.Rect
import java.time.Duration
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowChoreographer
import org.robolectric.shadows.ShadowLooper
import org.robolectric.shadows.ShadowSystemClock

@RunWith(RobolectricTestRunner::class)
class ClockTreeTest {
    private fun field(weight: Long = 0, words: String = "", value: Long = 0, size: Double = 0.0, hint: String = "") =
        RowControl(Kind.FIELD, -1, null, words, hint, Look(0, 0, size, 0.0, 0.0, 0.0, weight),
            Fit(0.0, 0.0, 0.0, 0, 0), value)

    private fun record(hint: String = "") = RowControl(Kind.RECORD, -1, null, "", hint,
        Look(0, 0, 0.0, 0.0, 0.0, 0.0, 0), Fit(0.0, 0.0, 0.0, 0, 0), 0)

    private fun list(hint: String = "") = RowControl(Kind.LIST, -1, null, "", hint,
        Look(0, 0, 0.0, 0.0, 0.0, 0.0, 0), Fit(0.0, 0.0, 0.0, 0, 0), 0)

    private fun shown(controls: List<RowControl>, roots: List<Int> = emptyList(), scenes: Map<Int, Scene> = emptyMap()) =
        Shown(controls, roots, scenes, emptyList())

    @Test
    fun everyTreeTypeProjectsOnlyItsOwnTypedAccessorsAndWords() {
        val string = Tree.Str("hello")
        val bit = Tree.Bit(true)
        val number = Tree.Num(12.75)
        val array = Tree.Arr(listOf(string, bit))
        val obj = Tree.Obj(linkedMapOf("s" to string, "b" to bit, "n" to number, "a" to array,
            "whole" to Tree.Num(8.0), "missingNumber" to Tree.Str("not a number")))
        assertEquals("Only a string tree projects string text", "hello", string.string)
        assertNull("A number has no string projection", number.string)
        assertEquals("Only a bit tree projects a bit", true, bit.bit)
        assertNull("A string has no bit projection", string.bit)
        assertEquals("A finite number projects an integer", 12, number.int)
        assertNull("A string has no integer projection", string.int)
        assertEquals("Only an array projects its items", listOf(string, bit), array.array)
        assertNull("An object has no array projection", obj.array)
        assertEquals("Only an object projects its members", obj.members, obj.objectMembers)
        assertNull("An array has no object members", array.objectMembers)
        assertEquals("Object lookup returns the named value", string, obj["s"])
        assertNull("An absent object lookup returns null", obj["absent"])
        assertEquals("Text lookup defaults to empty", "", obj.text("absent"))
        assertEquals("Text lookup reads a string member", "hello", obj.text("s"))
        assertTrue("Flag lookup reads a bit member", obj.flag("b"))
        assertFalse("A non-bit or absent flag is false", obj.flag("s"))
        assertEquals("Count truncates a numeric member", 12, obj.count("n"))
        assertEquals("An absent count defaults to zero", 0, obj.count("absent"))
        assertEquals("Real lookup retains a fractional number", 12.75, obj.real("n"), 0.0)
        assertEquals("Real lookup rejects a string and defaults to zero", 0.0, obj.real("missingNumber"), 0.0)
        assertEquals("List lookup retains array items", listOf(string, bit), obj.list("a"))
        assertEquals("An absent list defaults to empty", emptyList<Tree>(), obj.list("absent"))

        for ((value, expected) in listOf(0.0 to 0, -2.9 to -2, 8.999e15 to Int.MAX_VALUE)) {
            assertEquals("Finite numbers below the integer-safety bound convert with Double.toInt", expected, Tree.Num(value).int)
        }
        for (value in listOf(Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, 9e15, -9e15)) {
            assertNull("Non-finite or unsafe integer values have no int projection: $value", Tree.Num(value).int)
        }
        val words = listOf<Tree>(Tree.Null, Tree.Bit(false), Tree.Bit(true), Tree.Str("words"), Tree.Num(42.0),
            Tree.Num(-2.0), Tree.Num(1.25), Tree.Num(9e15), Tree.Num(Double.NaN), Tree.Arr(emptyList()), Tree.Obj(emptyMap()))
        assertEquals("Control words retain text, flags, whole numbers, and other numeric spellings",
            listOf("", "false", "true", "words", "42", "-2", "1.25", "9.0E15", "NaN", "", ""), words.map { it.words })
        assertEquals("Negative whole zero uses its integer spelling", "0", Tree.Num(-0.0).words)
    }

    @Test
    fun toldRowsDecodeFieldsListsRecordsScenesThemesAndRegions() {
        val fields = listOf(
            field(weight = 1, value = 17), field(weight = 2, size = 3.5), field(weight = 3, value = -1),
            field(weight = 4, size = 4.5), field(weight = 0, words = "text"), field(weight = 3, value = 0))
        assertEquals("Each field weight decodes its one told representation",
            listOf<Tree>(Tree.Num(17.0), Tree.Num(3.5), Tree.Bit(true), Tree.Num(-4.5), Tree.Str("text"), Tree.Bit(false)),
            fields.indices.map { Told.tree(shown(fields), it) })

        val listRow = list("items")
        listRow.children.addAll(listOf(1, 2))
        val listed = shown(listOf(listRow, field(weight = 1, value = 2, hint = "ignored"), field(words = "x", hint = "ignored")))
        assertEquals("A told list recursively decodes every child", Tree.Arr(listOf(Tree.Num(2.0), Tree.Str("x"))), Told.tree(listed, 0))

        val root = record("region")
        root.children.addAll(listOf(1, 2, 3))
        val scene = Scene(10.0, 20.0, 1.0, emptyList(), emptyList(), emptyList())
        val recorded = shown(listOf(root, field(words = "home", hint = "key"), record("node"), field(words = "skipped")),
            scenes = mapOf(0 to scene))
        val decoded = Told.tree(recorded, 0) as Tree.Obj
        assertEquals("A record reads only children with nonempty member names", setOf("key", "node", "sceneRow"), decoded.members.keys)
        assertEquals("A record member retains its text", Tree.Str("home"), decoded["key"])
        assertEquals("A scene-named record carries its row index", Tree.Num(0.0), decoded["sceneRow"])

        val theme = record("theme")
        val tokens = list("tokens")
        val token = record()
        token.children.addAll(listOf(3, 4, 5))
        tokens.children.add(2)
        val spacing = list("spacing")
        spacing.children.addAll(listOf(7, 8, 9))
        theme.children.addAll(listOf(1, 6, 10, 11))
        val region = record("region")
        val regionNode = record("node")
        region.children.addAll(listOf(13, 14))
        val unknown = record("ignored")
        val controls = listOf(theme, tokens, token,
            field(words = "ink", hint = "name"), field(words = "#000000", hint = "light"), field(words = "#ffffff", hint = "dark"),
            spacing, field(weight = 1, value = 4), field(words = "skip"), field(weight = 1, value = 8),
            field(weight = 1, value = 30, hint = "feedback"), field(weight = 2, size = 40.0, hint = "settle"),
            region, field(words = "home", hint = "key"), regionNode, unknown)
        val frame = Told.frame(shown(controls, roots = listOf(0, 12, 15)))
        assertNotNull("A frame with told records is decoded", frame)
        assertEquals("Theme tokens retain all names and colours",
            Theme(listOf(ThemeToken("ink", "#000000", "#ffffff")), listOf(4, 8), 30, 40), frame?.theme)
        assertEquals("Regions pair their key with the decoded node", listOf("home" to regionNode.let { Told.tree(shown(controls), 14) }),
            frame?.regions)
        assertNull("A frame of plain view rows has no told frame", Told.frame(shown(listOf(field()), roots = listOf(0))))
        val mutableRegion = Region("home", 1, Tree.Null)
        mutableRegion.revision = 2
        mutableRegion.node = Tree.Str("replacement")
        assertEquals("A region retains its key", "home", mutableRegion.key)
        assertEquals("A region revision is mutable", 2, mutableRegion.revision)
        assertEquals("A region tree is mutable", Tree.Str("replacement"), mutableRegion.node)
        assertNull("A null theme record has no theme", Theme.of(null))
        assertNull("A scalar theme value has no theme", Theme.of(Tree.Str("no")))
        assertEquals("A record with no theme members uses empty lists and zero durations",
            Theme(emptyList(), emptyList(), 0, 0), Theme.of(Tree.Obj(emptyMap())))
    }

    @Test
    fun everyTouchFactoryRetainsItsExactTypedEvent() {
        assertEquals("Event kind numbers are the native ABI's stable values", (0L..11L).toList(),
            listOf(Touch.CONTROL, Touch.KEY, Touch.POINTER, Touch.VIEWED, Touch.POINT, Touch.STROKE, Touch.ENCLOSE,
                Touch.LASSO, Touch.COMPLETED, Touch.PHASE, Touch.FRAME, Touch.APPEARANCE))
        assertEquals("Touch defaults are zero, empty, and false", Touch(5), Touch(kind = 5))
        assertEquals("A control retains ordinal and words", Touch(0, 4, "go"), Touch.control(4, "go"))
        assertEquals("A key retains its down state", Touch(1, 3, "Escape", down = true), Touch.key(3, "Escape", true))
        assertEquals("A key release retains false", Touch(1, 3, "Escape", down = false), Touch.key(3, "Escape", false))
        assertEquals("A pointer retains coordinates and modifiers",
            Touch(2, 6, x = 1.25, y = -2.5, down = true, shift = true), Touch.pointer(6, 1.25, -2.5, true, true))
        assertEquals("A viewed event retains scene dimensions", Touch(3, 7, x = 100.0, y = 50.0), Touch.viewed(7, 100.0, 50.0))
        assertEquals("A successful completion is down and carries ticket and result",
            Touch(8, words = "ticket", detail = "result", down = true), Touch.completed("ticket", "result"))
        assertEquals("A failed completion is up and carries ticket and reason",
            Touch(8, words = "ticket", detail = "reason", down = false), Touch.completedFailed("ticket", "reason"))
        assertEquals("A lifecycle phase carries its name", Touch(9, words = "active"), Touch.phase("active"))
        assertEquals("A frame carries elapsed seconds as x", Touch(10, x = 0.016), Touch.frame(0.016))
        assertEquals("Appearance uses down for dark", Touch(11, down = true), Touch.appearance(true))
        assertEquals("Appearance uses up for light", Touch(11, down = false), Touch.appearance(false))
    }

    @Test
    fun everyKnownSymbolIsTintableSizedVectorAndUnknownNamesDrawNothing() {
        val context = RuntimeEnvironment.getApplication()
        val names = listOf("add", "delete", "dismiss", "check", "warning", "info", "question", "search", "settings",
            "star", "play", "pause", "stop", "refresh", "folder", "document", "package", "inbox", "globe", "external",
            "lock", "shield", "branch", "tag", "clock", "person", "cursor", "chevron", "send", "terminal", "edit", "panel", "sparkle")
        for (name in names) {
            assertTrue("Every framework symbol name has a host glyph: $name", Symbols.known(name))
            val glyph = Symbols.drawable(context, name, 0xff102030.toInt(), 24)
            assertNotNull("Every known symbol loads its vector drawable: $name", glyph)
            val expected = (24.0 * context.resources.displayMetrics.density).toInt()
            assertEquals("Every glyph has the requested square point bounds: $name", Rect(0, 0, expected, expected), glyph?.bounds)
        }
        for (size in listOf(0, 1, 17, 40)) {
            val glyph = Symbols.drawable(context, "add", 0xff000000.toInt(), size)
            val expected = (size.toDouble() * context.resources.displayMetrics.density).toInt()
            assertEquals("Glyph sizing follows Android density exactly", Rect(0, 0, expected, expected), glyph?.bounds)
        }
        assertFalse("An unknown symbol is not known", Symbols.known("not-a-symbol"))
        assertNull("An unknown symbol returns no drawable", Symbols.drawable(context, "not-a-symbol", 0, 20))
    }

    @Test
    fun clockStartsStopsRestartsAndCapsRealElapsedTime() {
        val ticks = mutableListOf<Double>()
        val clock = Clock { ticks.add(it) }
        ShadowChoreographer.setFrameDelay(Duration.ofMillis(1))
        ShadowChoreographer.setPaused(true)
        fun advance(milliseconds: Long) {
            ShadowSystemClock.advanceBy(Duration.ofMillis(milliseconds))
            ShadowLooper.idleMainLooper()
        }
        try {
            assertFalse("A new clock is stopped", clock.running)
            clock.running = false
            advance(1)
            assertTrue("Stopping an idle clock emits no frames", ticks.isEmpty())
            clock.running = true
            assertTrue("Starting a clock records its running state", clock.running)
            advance(1)
            assertEquals("The first display frame uses exactly one sixtieth of a second", 1, ticks.size)
            assertEquals("The first frame's elapsed time is exact", 1.0 / 60, ticks[0], 0.0)
            advance(1)
            assertEquals("A running clock schedules another display frame", 2, ticks.size)
            assertTrue("Subsequent elapsed time is positive", ticks[1] > 0.0)
            assertTrue("Subsequent elapsed time never exceeds a tenth", ticks[1] <= 0.1)
            Thread.sleep(120)
            advance(1)
            assertEquals("A paused window's long delay is capped", 0.1, ticks[2], 0.0)
            clock.running = false
            val stoppedAt = ticks.size
            advance(5)
            assertEquals("Stopping removes the frame callback", stoppedAt, ticks.size)
            clock.running = true
            advance(1)
            assertEquals("Restarting resets elapsed time to the first-frame interval", 1.0 / 60, ticks.last(), 0.0)
            assertTrue("Restarted frame elapsed is finite", abs(ticks.last() - 1.0 / 60) < 0.000001)
        } finally {
            clock.running = false
            ShadowChoreographer.reset()
        }
    }
}
