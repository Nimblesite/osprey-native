package org.ospreylang.host

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

// Nothing an application writes is trusted ([NATIVE-SHM-SAFETY], [NATIVE-SHM-SCENE]): a frame whose
// rows, text, scenes or asks break any rule is refused whole, by name, and a frame that keeps every rule
// reads back exactly as written, as the SwiftUI host's SceneRowsTests read theirs.

class RowsRefusalTest {
    private fun refusal(write: (FrameWire) -> Unit): String? = try {
        FrameWire().also(write).read()
        null
    } catch (refused: RowRefusal) {
        refused.why
    }

    /** A frame with one canvas row, whose scene head the shapes after it extend. */
    private fun canvas(wire: FrameWire) {
        wire.row(Kind.COLUMN)
        wire.row(Kind.CANVAS, parent = 0, action = 1)
        wire.shape(20, index = 1, values = listOf(300.0, 200.0, 2.0, 0.0, 0.0))
    }

    @Test
    fun everyBrokenRowTextSceneAndAskRefusesTheFrameByName() {
        val refusals = listOf<Pair<String, (FrameWire) -> Unit>>(
            "row 0 has an unknown kind 99" to { it.row(99) },
            "row 0 has unknown flags 128" to { it.row(Kind.LABEL, flags = 128) },
            "row 0 has unknown flags -1" to { it.row(Kind.LABEL, flags = -1) },
            "row 0 has a font weight outside 100 to 900" to { it.row(Kind.LABEL, weight = 950) },
            "row 0 has a font weight outside 100 to 900" to { it.row(Kind.LABEL, weight = 99) },
            "row 0 names a parent that is not an earlier row" to { it.row(Kind.LABEL, parent = 0) },
            "row 1 names a parent that is not an earlier row" to { it.row(Kind.COLUMN); it.row(Kind.LABEL, parent = 5) },
            "row 1 names a parent that is not an earlier row" to { it.row(Kind.COLUMN); it.row(Kind.LABEL.row, parent = -2) },
            "a run that is not a whole number of rows" to { it.row(Kind.LABEL); it.torn() },
            "a text range outside the frame" to { it.row(Kind.LABEL.row, range = 0L to 4096L) },
            "a text range below zero" to { it.row(Kind.LABEL.row, range = -1L to 2L) },
            "text that is not UTF-8" to { wire -> wire.row(Kind.LABEL.row, range = wire.bytes(byteArrayOf(0xC3.toByte(), 0x28))) },
            "an extent that is negative or not finite" to { it.row(Kind.LABEL, size = -1.0) },
            "an extent that is negative or not finite" to { it.row(Kind.LABEL, width = Double.NaN) },
            "an extent that is negative or not finite" to { it.row(Kind.LABEL, grow = Double.POSITIVE_INFINITY) },
            "a colour outside 0xRRGGBBAA" to { it.row(Kind.LABEL, ink = 0x1_0000_0000L) },
            "a colour outside 0xRRGGBBAA" to { it.row(Kind.LABEL, border = -1) },
            "a told value of an unknown type 5" to { it.row(Kind.FIELD, weight = 5) },
            "an ask field before any ask, or below zero" to { it.ask(1, 0, "orphan") },
            "an ask field before any ask, or below zero" to { it.ask(0, 10, "t"); it.ask(-1, 0) },
            "an ask with an unknown capability code" to { it.ask(0, 26, "t") },
            "an ask with an unknown capability code" to { it.ask(0, 0, "t") },
            "a scene that names no canvas, or one twice" to { it.row(Kind.COLUMN); it.shape(20, index = 0) },
            "a scene that names no canvas, or one twice" to { canvas(it); it.shape(20, index = 1) },
            "a scene that names no canvas, or one twice" to { canvas(it); it.shape(20, index = -1) },
            "a scene row before any scene" to { it.row(Kind.CANVAS); it.shape(0) },
            "an unknown scene code 99" to { canvas(it); it.shape(99) },
            "a sprite index below zero" to { canvas(it); it.shape(3, index = -1) },
            "an unknown lettering anchor" to { canvas(it); it.shape(6, index = 3, words = "Past the right") },
            "a scene count that runs past its rows" to { canvas(it); it.shape(2, index = 2); it.shape(7) },
            "a scene count that runs past its rows" to { canvas(it); it.shape(2, index = -1) },
            "scene row 2 should have code 7" to { canvas(it); it.shape(2, index = 1); it.shape(0) },
            "a scene row that runs past its run" to { canvas(it); it.shape(22, index = 0, words = "No range") },
            "an unknown accessible role" to { canvas(it); it.shape(22, index = 9, words = "Nobody"); it.shape(7) },
            "a number that is not finite" to { canvas(it); it.shape(0, values = listOf(Double.NaN, 0.0, 0.0, 0.0, 0.0)) },
            "an unknown path step" to { canvas(it); it.shape(5, index = 1); it.shape(8, index = 9) },
            "an unknown outline" to { canvas(it); it.shape(5, index = 0); it.shape(9, index = 5) },
            "an unknown paint" to { canvas(it); it.shape(5, index = 0); it.shape(9, index = 0); it.shape(10, index = 7) },
            "an unknown tint" to { canvas(it); it.shape(5, index = 0); it.shape(9, index = 0); it.shape(10, index = 0); it.shape(11, index = 4) },
        )
        for ((why, write) in refusals) assertEquals("The frame is refused: $why", why, refusal(write))
    }

    @Test
    fun aFrameThatKeepsEveryRuleReadsBackAsWritten() {
        val wire = FrameWire()
        canvas(wire)
        wire.row(Kind.LABEL, parent = 0, words = "Zoë's tally", hint = "star", ink = 0x1122_33FF, fill = 0xFFFF_FFFFL,
            size = 17.0, padding = 4.0, spacing = 2.0, radius = 6.0, weight = 700, width = 120.0, height = 30.0, grow = 1.0,
            flags = Flags.SLANTED or Flags.CENTRED, border = 0x0000_00FF)
        wire.shape(21, words = "atlas/bird.png")
        wire.shape(0, values = listOf(1.0, 2.0, 3.0, 4.0, 45.0), colour = 0xFF00_00FF)
        wire.shape(1, values = listOf(5.0, 6.0, 7.0, 0.0, 0.0), colour = 0x00FF_00FF)
        wire.shape(2, index = 2, values = listOf(0.0, 0.0, 4.5, 0.0, 0.0), colour = 0x0000_FFFF)
        wire.shape(7, values = listOf(1.0, 2.0, 0.0, 0.0, 0.0))
        wire.shape(7, values = listOf(3.0, 4.0, 0.0, 0.0, 0.0))
        wire.shape(3, index = 0, values = listOf(10.0, 20.0, 30.0, 40.0, 0.5), colour = 0xFFFF_FF80L)
        wire.shape(4, values = listOf(7.0, 8.0, 16.0, 0.0, 0.0), colour = 0x0000_00FF, words = "Score 12")
        for (anchor in 0L..2L) wire.shape(6, index = anchor, values = listOf(50.0, 60.0, 18.0, 700.0, 0.0), colour = 0xAA00_00FFL, words = "Anchor $anchor")
        wire.shape(5, index = 7, values = listOf(2.0, 3.0, 1.5, 0.0, 0.0))
        wire.shape(8, index = 0, values = listOf(0.0, 0.0, 0.0, 0.0, 0.0))
        wire.shape(8, index = 1, values = listOf(10.0, 0.0, 0.0, 0.0, 0.0))
        wire.shape(8, index = 2, values = listOf(20.0, 10.0, 15.0, 0.0, 0.0))
        wire.shape(8, index = 3, values = listOf(30.0, 10.0, 22.0, 2.0, 26.0))
        wire.shape(7, values = listOf(4.0, 0.0, 0.0, 0.0, 0.0))
        wire.shape(8, index = 4, values = listOf(5.0, 6.0, 30.0, 40.0, 50.0), colour = 3)
        wire.shape(8, index = 5, colour = 1, depth = 2)
        wire.shape(7, values = listOf(1.0, 1.0, 0.0, 0.0, 0.0))
        wire.shape(7, values = listOf(2.0, 2.0, 0.0, 0.0, 0.0))
        wire.shape(8, index = 6)
        wire.shape(9, index = 1, values = listOf(3.0, 0.0, 0.0, 0.0, 0.0), colour = 1, depth = 2)
        wire.shape(7, values = listOf(4.0, 0.0, 0.0, 0.0, 0.0))
        wire.shape(7, values = listOf(2.0, 0.0, 0.0, 0.0, 0.0))
        wire.shape(10, index = 1, values = listOf(90.0, 0.25, 0.75, 0.0, 0.0))
        wire.shape(11, index = 0, values = listOf(1.0, 0.5, 0.0, 1.0, 0.0))
        wire.shape(11, index = 1, values = listOf(200.0, 0.5, 0.5, 0.8, 0.0))
        wire.shape(22, index = 0, values = listOf(1.0, 2.0, 3.0, 4.0, 5.0), colour = 1, words = "Play")
        wire.shape(7, values = listOf(0.0, 10.0, 0.0, 0.0, 0.0))
        wire.shape(22, index = 4, words = "Announced only")
        wire.shape(7)
        wire.ask(0, 10, "ticket-1")
        wire.ask(1, 0, "https://example.invalid/")
        wire.ask(2, 3, "")
        wire.ask(0, Ask.SLICE_WRITE, "notes")
        wire.ask(1, 0, "kept words")
        wire.ask(0, Ask.DIAGNOSTIC, "a diagnostic")
        val shown = wire.read()

        assertEquals("Every view row is read", 3, shown.controls.size)
        assertEquals("Only the column has no parent", listOf(0), shown.roots)
        assertEquals("The column holds the canvas and the label", listOf(1, 2), shown.controls[0].children)
        val label = shown.controls[2]
        assertEquals(Kind.LABEL, label.kind)
        assertEquals("Zoë's tally", label.words)
        assertEquals("star", label.hint)
        assertEquals(Look(0x1122_33FF, 0xFFFF_FFFFL, 17.0, 4.0, 2.0, 6.0, 700), label.look)
        assertEquals(Fit(120.0, 30.0, 1.0, Flags.SLANTED or Flags.CENTRED, 0x0000_00FF), label.fit)
        assertTrue(label.has(Flags.CENTRED) && !label.has(Flags.DISABLED))
        assertEquals("A label carries no action", null, label.action)
        assertEquals("The canvas keeps its action", 1L, shown.controls[1].action)

        val scene = shown.scenes.getValue(1)
        assertEquals(listOf(300.0, 200.0, 2.0), listOf(scene.width, scene.height, scene.zoom))
        assertEquals(listOf("atlas/bird.png"), scene.atlas)
        assertEquals("Every shape is read, in order", 9, scene.shapes.size)
        val rect = scene.shapes[0] as Shape.Rect
        assertEquals(listOf(1.0, 2.0, 3.0, 4.0, 45.0), listOf(rect.x, rect.y, rect.w, rect.h, rect.angle))
        assertEquals(0xFF00_00FFL, rect.colour)
        val disc = scene.shapes[1] as Shape.Disc
        assertEquals(listOf(5.0, 6.0, 7.0), listOf(disc.x, disc.y, disc.radius))
        val strip = scene.shapes[2] as Shape.Strip
        assertEquals("A strip keeps its points", listOf(1.0 to 2.0, 3.0 to 4.0), strip.points)
        assertEquals(4.5, strip.stroke, 0.0)
        val sprite = scene.shapes[3] as Shape.Sprite
        assertEquals(listOf(10.0, 20.0, 30.0, 40.0, 0.5), listOf(sprite.x, sprite.y, sprite.w, sprite.h, sprite.angle))
        assertEquals(0xFFFF_FF80L, sprite.tint)
        val glyphs = scene.shapes[4] as Shape.Glyphs
        assertEquals("Score 12", glyphs.text)
        for (anchor in 0..2) {
            val lettering = scene.shapes[5 + anchor] as Shape.Lettering
            assertEquals("Anchor $anchor", lettering.text)
            assertEquals("Lettering keeps its anchor", anchor.toLong(), lettering.anchor)
            assertEquals(700.0, lettering.weight, 0.0)
        }
        val path = scene.shapes[8] as Shape.Path
        assertEquals("A path moved from the origin keeps its move", Triple(2.0, 3.0, 1.5), path.moved)
        assertEquals(listOf("Move", "Line", "Curve", "Cubic", "Arc", "Polygon", "Close"), path.steps.map { it.javaClass.simpleName })
        assertEquals("A cubic's last control point is the row after it", 4.0, (path.steps[3] as Step.Cubic).y2, 0.0)
        val arc = path.steps[4] as Step.Arc
        assertTrue("An arc's flags are its colour's bits", arc.large && arc.sweep)
        assertEquals(listOf(1.0 to 1.0, 2.0 to 2.0), (path.steps[5] as Step.Polygon).points)
        val outline = path.outline as Outline.Stroke
        assertEquals(listOf(4.0, 2.0), outline.dashes)
        assertTrue(outline.bevel)
        val paint = path.paint as PaintStyle.Linear
        assertEquals(listOf(90.0, 0.25, 0.75), listOf(paint.angle, paint.fromAt, paint.toAt))
        assertTrue(paint.from is Tint.Rgb && paint.to is Tint.Hsl)
        assertEquals("An announcement draws no element", 1, scene.access.size)
        assertEquals(Element(0, "Play", 1.0, 2.0, 3.0, 4.0, 5.0, 0.0, 10.0, true), scene.access[0])

        assertEquals("Capability asks are requests", listOf("http"), shown.requests.map { it.kind })
        assertEquals("ticket-1", shown.requests[0].ticket)
        assertEquals("https://example.invalid/", shown.requests[0].text(1))
        assertEquals(3L, shown.requests[0].number(2))
        assertEquals("A slice write keeps its words", listOf("notes" to "kept words"), shown.slices)
        assertEquals(listOf("a diagnostic"), shown.diagnostics)
    }
}
