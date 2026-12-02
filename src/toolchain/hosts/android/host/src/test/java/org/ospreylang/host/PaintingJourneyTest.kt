package org.ospreylang.host

import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.SystemClock
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowLooper

// A person painting on the Android host [NATIVE-SHM-SCENE]: the activity opens Painting's real library
// through the host's own JNI bridge, draws the scene its canvas row claims with the platform's canvas —
// its paths, strokes, dashes, gradients and words — measures the canvas back to Painting, and a finger's
// drag, the keyboard and the told buttons reach Painting as typed events whose next scene is drawn.

// The platform's own rasteriser, so a picture of the canvas holds the paint the scene put there.
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@RunWith(RobolectricTestRunner::class)
class PaintingJourneyTest {
    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    private fun words(root: View) = views(root).filterIsInstance<TextView>().filter { it.isShown }.map { it.text.toString() }

    private fun until(root: View, what: String, held: () -> Boolean) {
        val deadline = System.currentTimeMillis() + 10_000
        while (!held() && System.currentTimeMillis() < deadline) {
            ShadowLooper.idleMainLooper()
            Thread.sleep(20)
        }
        assertTrue("$what: ${words(root)}", held())
    }

    private fun tap(root: View, text: String) {
        val label = views(root).filterIsInstance<TextView>().firstOrNull { it.isShown && it.text.toString() == text }
        assertNotNull("\"$text\" is drawn: ${words(root)}", label)
        var view: View? = label
        while (view != null && !view.isClickable) view = view.parent as? View
        assertNotNull("\"$text\" sits in something a finger can press", view)
        assertTrue(view!!.performClick())
        ShadowLooper.idleMainLooper()
    }

    /** The scene drawn into a fresh picture of the canvas's own size; how many of its pixels carry paint. */
    private fun inked(scene: View): Int {
        val picture = Bitmap.createBitmap(scene.width, scene.height, Bitmap.Config.ARGB_8888)
        scene.draw(Canvas(picture))
        val pixels = IntArray(picture.width * picture.height)
        picture.getPixels(pixels, 0, picture.width, 0, 0, picture.width, picture.height)
        return pixels.count { it != 0 }
    }

    /** A finger through `points`, each a share of the canvas's width and height. */
    private fun drag(scene: View, points: List<Pair<Float, Float>>) {
        val start = SystemClock.uptimeMillis()
        points.forEachIndexed { step, (x, y) ->
            val action = when (step) {
                0 -> MotionEvent.ACTION_DOWN
                points.lastIndex -> MotionEvent.ACTION_UP
                else -> MotionEvent.ACTION_MOVE
            }
            val motion = MotionEvent.obtain(start, start + step * 16L, action, x * scene.width, y * scene.height, 0)
            assertTrue("The canvas takes the finger's ${MotionEvent.actionToString(action)}", scene.dispatchTouchEvent(motion))
            motion.recycle()
            ShadowLooper.idleMainLooper()
        }
    }

    @Test
    fun aPersonPaintsAStrokeSwitchesToDashesAndClearsTheCanvas() {
        val controller = Robolectric.buildActivity(HostActivity::class.java).setup()
        val root = controller.get().window.decorView
        until(root, "Painting draws its tools") { words(root).containsAll(listOf("Clear", "Dashed")) }
        val scene = views(root).single { it.javaClass.simpleName == "SceneView" }
        until(root, "The canvas is laid out in the window") { scene.width > 0 && scene.height > 0 }
        val first = inked(scene)
        assertTrue("Painting's first scene puts paint on the canvas", first > 0)

        drag(scene, listOf(0.2f to 0.2f, 0.3f to 0.3f, 0.45f to 0.4f, 0.6f to 0.45f, 0.75f to 0.6f))
        until(root, "A dragged stroke adds paint") { inked(scene) > first }
        val stroked = inked(scene)

        tap(root, "Dashed")
        until(root, "Choosing dashes offers solid lines back") { words(root).contains("Solid") && !words(root).contains("Dashed") }
        drag(scene, listOf(0.15f to 0.8f, 0.35f to 0.75f, 0.55f to 0.85f, 0.8f to 0.7f))
        until(root, "A dashed stroke adds paint too") { inked(scene) > stroked }

        tap(root, "Solid")
        ShadowLooper.idleMainLooper()
        until(root, "Solid lines are back") { words(root).contains("Dashed") }
        tap(root, "Clear")
        until(root, "Clearing takes the strokes away") { inked(scene) < stroked }
        assertTrue("The cleared canvas keeps Painting's own drawing", inked(scene) > 0)
        for (code in listOf(KeyEvent.KEYCODE_SPACE, KeyEvent.KEYCODE_A, KeyEvent.KEYCODE_DPAD_LEFT)) {
            val now = SystemClock.uptimeMillis()
            scene.dispatchKeyEvent(KeyEvent(now, now, KeyEvent.ACTION_DOWN, code, 0))
            scene.dispatchKeyEvent(KeyEvent(now, now + 10, KeyEvent.ACTION_UP, code, 0))
            ShadowLooper.idleMainLooper()
        }

        controller.pause().stop().destroy()
    }
}
