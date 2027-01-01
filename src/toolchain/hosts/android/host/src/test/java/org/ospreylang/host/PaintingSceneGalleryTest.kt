package org.ospreylang.host

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.view.View
import android.widget.LinearLayout
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowLooper

// Every scene shape a canvas row can claim, drawn with the platform's canvas and read back by pixel
// ([NATIVE-SHM-SCENE]): discs, strips, glyphs, lettering at each anchor and atlas sprites, over the Painting
// application's real bridge, in its NATIVE-graphics run. A sprite's picture is decoded off the main thread once, and the canvas draws it when it lands.

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PaintingSceneGalleryTest {
    private val context = RuntimeEnvironment.getApplication()
    private val red = 0xE0_20_20_FFL
    private val green = 0x20_C0_20_FFL
    private val blue = 0x20_20_E0_FFL

    private fun painting(): Pair<Store, LinearLayout> {
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        val renderer = PlainRenderer(context, store)
        store.onFrame = { renderer.render(page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Painting opens", null, store.failure)
        return store to page
    }

    /** One canvas row whose 300 by 200 scene, at zoom 1, holds what `shapes` writes. */
    private fun scene(atlas: String?, shapes: (FrameWire) -> Unit): Shown {
        val wire = FrameWire()
        wire.row(Kind.COLUMN)
        wire.row(Kind.CANVAS, parent = 0, action = -1, width = 300.0, height = 200.0)
        wire.shape(20, index = 1, values = listOf(300.0, 200.0, 1.0, 0.0, 0.0))
        atlas?.let { wire.shape(21, words = it) }
        shapes(wire)
        return wire.read()
    }

    private fun drawn(page: View): Bitmap {
        page.measure(View.MeasureSpec.makeMeasureSpec(300, View.MeasureSpec.EXACTLY), View.MeasureSpec.makeMeasureSpec(200, View.MeasureSpec.EXACTLY))
        page.layout(0, 0, 300, 200)
        return Bitmap.createBitmap(300, 200, Bitmap.Config.ARGB_8888).also { page.draw(Canvas(it)) }
    }

    private fun ink(pixel: Int) = Triple(Color.red(pixel), Color.green(pixel), Color.blue(pixel))

    private fun inked(bitmap: Bitmap, left: Int, top: Int, right: Int, bottom: Int): Int =
        (left until right).sumOf { x -> (top until bottom).count { y -> Color.alpha(bitmap.getPixel(x, y)) > 0 } }

    @Test
    fun discsStripsGlyphsAndLetteringDrawWhereTheirRowsSay() {
        val (store, page) = painting()
        store.adopt(scene(null) { wire ->
            wire.shape(1, values = listOf(50.0, 50.0, 20.0, 0.0, 0.0), colour = red)
            wire.shape(2, index = 3, values = listOf(0.0, 0.0, 6.0, 0.0, 0.0), colour = green)
            wire.shape(7, values = listOf(100.0, 20.0, 0.0, 0.0, 0.0))
            wire.shape(7, values = listOf(180.0, 20.0, 0.0, 0.0, 0.0))
            wire.shape(7, values = listOf(180.0, 80.0, 0.0, 0.0, 0.0))
            wire.shape(4, values = listOf(10.0, 190.0, 40.0, 0.0, 0.0), colour = blue, words = "WW")
            wire.shape(4, values = listOf(250.0, 190.0, 40.0, 0.0, 0.0), colour = blue, words = "")
        })
        val bitmap = drawn(page)
        val column = (page as android.view.ViewGroup).getChildAt(0)
        assertEquals("The column Painting's frame dressed takes back its own padding when this frame names none", 0, column.paddingLeft + column.paddingTop)
        assertEquals("...and its own surface", null, column.background)
        assertEquals("The disc fills its centre", Triple(0xE0, 0x20, 0x20), ink(bitmap.getPixel(50, 50)))
        assertEquals("The disc stops at its radius", 0, Color.alpha(bitmap.getPixel(50, 75)))
        assertEquals("The strip walks its first leg", Triple(0x20, 0xC0, 0x20), ink(bitmap.getPixel(140, 20)))
        assertEquals("The strip turns at its second point", Triple(0x20, 0xC0, 0x20), ink(bitmap.getPixel(180, 50)))
        assertEquals("A strip draws no closing leg", 0, Color.alpha(bitmap.getPixel(140, 50)))
        assertTrue("Glyphs ink their baseline's box", inked(bitmap, 10, 150, 90, 192) > 100)
        assertEquals("Empty glyphs draw nothing", 0, inked(bitmap, 240, 150, 300, 200))

        for ((anchor, box) in listOf(0L to (150 until 300), 1L to (75 until 225), 2L to (0 until 150))) {
            store.adopt(scene(null) { wire ->
                wire.shape(6, index = anchor, values = listOf(150.0, 120.0, 40.0, 0.0, 0.0), colour = blue, words = "MMM")
            })
            val lettered = drawn(page)
            val outside = (0 until 300).filter { it !in box }
            assertTrue("Lettering anchored $anchor inks its own side of x 150", inked(lettered, box.first, 80, box.last + 1, 125) > 100)
            assertEquals("Lettering anchored $anchor inks nothing past it", 0, outside.sumOf { x -> (80 until 125).count { y -> Color.alpha(lettered.getPixel(x, y)) > 0 } })
        }
        store.close()
    }

    /** A turned 80 by 10 bar about (150, 100): upright after a quarter turn, so it covers x 145 to 155 and y 60 to 140. */
    private fun assertUpright(what: String, bitmap: Bitmap, colour: Triple<Int, Int, Int>) {
        for (y in listOf(63, 100, 137)) assertEquals("$what stands upright about its centre at y $y", colour, ink(bitmap.getPixel(150, y)))
        for ((x, y) in listOf(120 to 100, 180 to 100, 150 to 55, 150 to 145))
            assertEquals("$what leaves ($x, $y) alone", 0, Color.alpha(bitmap.getPixel(x, y)))
    }

    private fun picture(colour: Int): String {
        val file = File(context.filesDir, "atlas-${System.nanoTime()}.png")
        Bitmap.createBitmap(4, 4, Bitmap.Config.ARGB_8888).apply { eraseColor(colour) }.compress(Bitmap.CompressFormat.PNG, 100, file.outputStream())
        return file.path
    }

    /** Draws until the picture read off the main thread has landed and `done` holds, or ten seconds pass. */
    private fun landed(page: View, done: (Bitmap) -> Boolean): Bitmap {
        val deadline = System.currentTimeMillis() + 10_000
        var bitmap = drawn(page)
        while (!done(bitmap) && System.currentTimeMillis() < deadline) {
            Thread.sleep(20)
            ShadowLooper.idleMainLooper()
            bitmap = drawn(page)
        }
        return bitmap
    }

    @Test
    fun aRectangleSitsOnItsCentreAndTurnsByRadians() {
        val (store, page) = painting()
        store.adopt(scene(null) { wire ->
            wire.shape(0, values = listOf(150.0, 100.0, 80.0, 10.0, 0.0), colour = red)
        })
        val flat = drawn(page)
        for (x in listOf(113, 150, 187)) assertEquals("Unturned, it spans its width about its centre at x $x", Triple(0xE0, 0x20, 0x20), ink(flat.getPixel(x, 100)))
        for ((x, y) in listOf(105 to 100, 195 to 100, 150 to 90, 150 to 110))
            assertEquals("Unturned, it stops at its edges: ($x, $y)", 0, Color.alpha(flat.getPixel(x, y)))

        store.adopt(scene(null) { wire ->
            wire.shape(0, values = listOf(150.0, 100.0, 80.0, 10.0, Math.PI / 2), colour = red)
        })
        assertUpright("The rectangle", drawn(page), Triple(0xE0, 0x20, 0x20))
        store.close()
    }

    @Test
    fun aSpriteDrawsItsPictureAboutItsCentreAtItsTintsOpacityWhateverWasDrawnBefore() {
        val (store, page) = painting()
        val magenta = Triple(255, 0, 255)
        store.adopt(scene(picture(Color.MAGENTA)) { wire ->
            wire.shape(1, values = listOf(20.0, 20.0, 5.0, 0.0, 0.0), colour = 0x20_20_E0_10L)
            wire.shape(3, index = 0, values = listOf(150.0, 100.0, 80.0, 10.0, Math.PI / 2), colour = 0xFF_FF_FF_FFL)
            wire.shape(3, index = 0, values = listOf(250.0, 100.0, 40.0, 40.0, 0.0), colour = 0xFF_FF_FF_80L)
        })
        val bitmap = landed(page) { Color.alpha(it.getPixel(150, 100)) > 0 }
        assertUpright("The picture", bitmap, magenta)
        assertEquals("A faint shape before it leaves it opaque", 255, Color.alpha(bitmap.getPixel(150, 100)))
        assertEquals("The tint's opacity is the picture's", 0x80, Color.alpha(bitmap.getPixel(250, 100)))
        assertEquals("The picture is stretched to its box", 0x80, Color.alpha(bitmap.getPixel(232, 82)))
        assertEquals("The picture stops at its box", 0, Color.alpha(bitmap.getPixel(275, 100)))
        store.close()
    }

    @Test
    fun aSpriteWithNoPictureIsAPlainQuadAndAFileThatCannotBeReadIsNamed() {
        val (store, page) = painting()
        store.adopt(scene(File(context.filesDir, "no-such.png").path) { wire ->
            wire.shape(3, index = 0, values = listOf(50.0, 100.0, 40.0, 40.0, 0.0), colour = green)
            wire.shape(3, index = 5, values = listOf(150.0, 100.0, 80.0, 10.0, Math.PI / 2), colour = red)
            wire.shape(3, index = 4, values = listOf(250.0, 100.0, 40.0, 40.0, 0.0), colour = 0xFF_FF_FF_FFL)
            wire.shape(3, index = 1, values = listOf(250.0, 40.0, 40.0, 40.0, 0.0), colour = 0xFF_FF_FF_FFL)
            wire.shape(3, index = 2, values = listOf(250.0, 160.0, 40.0, 40.0, 0.0), colour = 0xFF_FF_FF_FFL)
        })
        val bitmap = landed(page) { Color.alpha(it.getPixel(50, 100)) > 0 }
        assertEquals("A picture that cannot be read is its tint's quad", Triple(0x20, 0xC0, 0x20), ink(bitmap.getPixel(50, 100)))
        assertUpright("A sprite past the atlas", bitmap, Triple(0xE0, 0x20, 0x20))
        assertEquals("An opaque white tint takes its index's colour", Triple(0xFF, 0xA5, 0x00), ink(bitmap.getPixel(250, 40)))
        assertEquals("Each of the first three has its own", Triple(0x55, 0xAA, 0x55), ink(bitmap.getPixel(250, 160)))
        assertEquals("Every index after them is the same grey", Triple(0x88, 0x88, 0x88), ink(bitmap.getPixel(250, 100)))
        assertEquals("Only the file is diagnosed, by its name and once", 1, store.diagnostics.count { it.startsWith("no picture") })
        assertTrue("The file is named: ${store.diagnostics}", store.diagnostics.any { it.startsWith("no picture at ") && it.endsWith("no-such.png") })
        store.close()
    }
}
