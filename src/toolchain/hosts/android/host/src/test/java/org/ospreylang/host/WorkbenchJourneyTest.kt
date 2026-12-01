package org.ospreylang.host

import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.TextView
import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper

// A person working through the Proof Workbench on the Android host [NATIVE-SHM-NODES], [UI-COMPONENTS-FRAMED]:
// the activity opens the Workbench's real library through the host's own JNI bridge and draws its themed
// regions, slots, frames, sections, badges, links and disclosures with the platform's views. Every redraw
// seats a frame in the params of the parent holding it: a frame a slot or a theme holds once crashed the
// host's next measure with a stack's params.

@RunWith(RobolectricTestRunner::class)
class WorkbenchJourneyTest {
    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    private fun words(root: View) = views(root).filterIsInstance<TextView>().filter { it.isShown && it !is EditText }.map { it.text.toString() }

    private fun shows(root: View, text: String) = words(root).any { it.contains(text) }

    private fun until(root: View, what: String, held: () -> Boolean) {
        val deadline = System.currentTimeMillis() + 10_000
        while (!held() && System.currentTimeMillis() < deadline) {
            ShadowLooper.idleMainLooper()
            Thread.sleep(20)
        }
        assertTrue("$what: ${words(root).take(40)}", held())
    }

    /** Lays the whole window out again, as the next display frame would, so every seated view is measured. */
    private fun laidOut(root: View) {
        root.measure(View.MeasureSpec.makeMeasureSpec(1080, View.MeasureSpec.EXACTLY), View.MeasureSpec.makeMeasureSpec(1920, View.MeasureSpec.EXACTLY))
        root.layout(0, 0, 1080, 1920)
    }

    private fun tap(root: View, text: String) {
        val label = views(root).filterIsInstance<TextView>().firstOrNull { it.isShown && it.text.toString() == text }
        assertNotNull("\"$text\" is drawn: ${words(root).take(40)}", label)
        var view: View? = label
        while (view != null && !view.isClickable) view = view.parent as? View
        assertNotNull("\"$text\" sits in something a finger can press", view)
        assertTrue(view!!.performClick())
        ShadowLooper.idleMainLooper()
        laidOut(root)
    }

    @Test
    fun aPersonMovesBetweenTheLibraryAndTheLessonsAndEveryRedrawIsMeasured() {
        val controller = Robolectric.buildActivity(HostActivity::class.java).setup()
        val root = controller.get().window.decorView
        until(root, "The Workbench draws its heading, its tabs and its library") {
            shows(root, "Workbench") && shows(root, "Library") && shows(root, "Lessons") && shows(root, "Open proof library")
        }
        laidOut(root)
        for (section in listOf("Rules", "Typing symbols", "Bundled proof libraries")) assertTrue("The library shows $section", shows(root, section))
        assertTrue("The symbol table pairs each shortcut with its symbol", shows(root, "\\forall  ∀") && shows(root, "\\iff  ↔"))
        assertTrue("A kind this host does not draw says so where it would be", shows(root, "This host does not draw math nodes"))

        tap(root, "Lessons")
        until(root, "The lessons replace the library") { !shows(root, "Open proof library") }
        assertTrue("A read outside the host's own files is refused, and the lessons say so",
            shows(root, "The lessons could not be loaded: lessons/catalogue.json is outside the host's files"))
        assertTrue("The page keeps its footer under the refusal", shows(root, "Built with Osprey"))

        tap(root, "Library")
        until(root, "Library brings the library back") { shows(root, "Open proof library") }
        for (round in 1..3) {
            tap(root, "Lessons")
            until(root, "Lessons again, round $round") { !shows(root, "Open proof library") }
            tap(root, "Library")
            until(root, "Library again, round $round") { shows(root, "Open proof library") }
        }
        assertFalse("Nothing failed on the way", shows(root, "Osprey could not"))
        controller.pause().stop().destroy()
    }

    @Test
    fun theHeadlessViewCheckOpensNoWindowPressesTheFirstControlAndWritesItsVerdict() {
        val wanted = Intent(RuntimeEnvironment.getApplication(), HostActivity::class.java).putExtra("view_check", true)
        val activity = Robolectric.buildActivity(HostActivity::class.java, wanted).setup().get()
        val verdict = File(activity.filesDir, "view-check.txt").readText()
        assertTrue("The Workbench's first told button draws a second frame: $verdict", verdict.startsWith("OSPREY_ANDROID_VIEW_OK rows="))
        assertTrue("The check ends its activity when it has written the verdict", activity.isFinishing)
    }
}
