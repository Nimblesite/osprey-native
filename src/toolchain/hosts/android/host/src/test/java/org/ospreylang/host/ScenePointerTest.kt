package org.ospreylang.host

import android.graphics.Bitmap
import android.graphics.Canvas
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment

// A scene's pointer and measure events name places in scene units ([NATIVE-SHM-SCENE], [NATIVE-SHM-EVENT]): window
// pixels divided by the scene's scale. A scene zoomed so far out that its scale is nought has no such place, so
// the host sends none: a division by nought would hand the application a number that is no number.

@RunWith(RobolectricTestRunner::class)
class ScenePointerTest {
    private val context = RuntimeEnvironment.getApplication()

    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    /** Tally over its bridge, told one 300 by 200 scene at `zoom`, laid out `wide` by 200 and drawn once. */
    private fun scene(zoom: Double, wide: Int = WIDE): Triple<Store, LinearLayout, View> {
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        val renderer = ToldRenderer(context, store)
        store.onFrame = { if (it.told) renderer.render(page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        val told = Tree.Obj(mapOf("kind" to Tree.Str("scene"), "sceneRow" to Tree.Num(SCENE_ROW.toDouble()), "event" to Tree.Num(2.0)))
        val wire = FrameWire().apply { region("root", told) }
        wire.shape(SCENE, index = SCENE_ROW, values = listOf(WIDE.toDouble(), TALL.toDouble(), zoom, 0.0, 0.0))
        store.adopt(wire.read())
        show(page, wide)
        return Triple(store, page, views(page).single { it !is ViewGroup })
    }

    private fun show(page: View, wide: Int) {
        page.measure(View.MeasureSpec.makeMeasureSpec(wide, View.MeasureSpec.EXACTLY), View.MeasureSpec.makeMeasureSpec(TALL, View.MeasureSpec.EXACTLY))
        page.layout(0, 0, wide, TALL)
        page.draw(Canvas(Bitmap.createBitmap(wide, TALL, Bitmap.Config.ARGB_8888)))
    }

    private fun touch(scene: View, action: Int, x: Float = 30f, y: Float = 20f): Boolean {
        val now = SystemClock.uptimeMillis()
        val motion = MotionEvent.obtain(now, now, action, x, y, 0)
        return scene.dispatchTouchEvent(motion).also { motion.recycle() }
    }

    @Test
    fun aSceneWithNoScaleSendsNoPlaceThatIsNoNumber() {
        val (store, page, canvas) = scene(TOO_FAR_OUT)
        assertNotNull("The scene's row is drawn", store.scene(SCENE_ROW.toInt()))
        val before = store.revision
        assertFalse("A press has no place in a scene with no scale, so the page keeps it", touch(canvas, MotionEvent.ACTION_DOWN))
        assertFalse("Nor has its release", touch(canvas, MotionEvent.ACTION_UP))
        show(page, WIDE / 2)
        assertEquals("No pointer and no measure reached the application", before, store.revision)
        assertEquals("The application is still running", null, store.failure)
        assertEquals("Nothing was refused", emptyList<String>(), store.diagnostics)
        store.close()

        val (plain, _, shown) = scene(1.0)
        val from = plain.revision
        assertTrue("A scene with a scale takes the press", touch(shown, MotionEvent.ACTION_DOWN))
        assertTrue("And its release", touch(shown, MotionEvent.ACTION_UP))
        assertEquals("Each reached the application", from + 2, plain.revision)
        for (nowhere in listOf(Float.NaN, Float.POSITIVE_INFINITY, Float.NEGATIVE_INFINITY)) {
            assertFalse("A press across at $nowhere is nowhere, so it is not taken", touch(shown, MotionEvent.ACTION_DOWN, x = nowhere))
            assertFalse("A press down at $nowhere is nowhere, so it is not taken", touch(shown, MotionEvent.ACTION_DOWN, y = nowhere))
        }
        assertEquals("A press that is nowhere sends nothing", from + 2, plain.revision)
        assertEquals("The application handled them", null, plain.failure)
        assertEquals("Nothing was refused", emptyList<String>(), plain.diagnostics)
        plain.close()
    }

    private companion object {
        const val WIDE = 300
        const val TALL = 200
        /** The scene marker's row code in native.td. */
        const val SCENE = 20L
        /** The told scene record's row: the region, its key, then its node. */
        const val SCENE_ROW = 2L
        /** A zoom so small that, as the scale a canvas takes, it is nought. */
        const val TOO_FAR_OUT = 1e-60
    }
}
