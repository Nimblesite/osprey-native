package org.ospreylang.host

import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.TextView
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.shadows.ShadowLooper

// A person's whole Tally session on the Android host [NATIVE-SHM-VIEW], [NATIVE-SHM-EVENT]: the
// activity opens Tally's real library through the host's own JNI bridge, draws its plain rows with
// the platform's views, and every press and edit reaches Tally as its typed event and redraws.

@RunWith(RobolectricTestRunner::class)
class TallyJourneyTest {
    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    private fun words(root: View) = views(root).filterIsInstance<TextView>().filter { it !is EditText }.map { it.text.toString() }

    private fun press(root: View, label: String) {
        val view = views(root).firstOrNull { (it as? TextView)?.text?.toString() == label && it.isClickable }
            ?: views(root).firstOrNull { it.isClickable && it.contentDescription?.toString() == label }
        assertNotNull("A press named \"$label\" is drawn: ${words(root)}", view)
        assertTrue(view!!.performClick())
        ShadowLooper.idleMainLooper()
    }

    @Test
    fun aPersonCountsRenamesAndRestylesTally() {
        val activity = Robolectric.buildActivity(HostActivity::class.java).setup().get()
        val root = activity.window.decorView
        ShadowLooper.idleMainLooper()
        assertTrue("Tally's title and figure: ${words(root)}", words(root).containsAll(listOf("Tally", "0")))
        for (label in listOf("Take one", "Add one", "Clear", "Use night colours")) {
            assertTrue("$label is drawn", words(root).contains(label))
        }

        press(root, "Add one")
        press(root, "Add one")
        press(root, "Add one")
        assertTrue("Three adds: ${words(root)}", words(root).contains("3"))
        press(root, "Take one")
        assertTrue("One taken: ${words(root)}", words(root).contains("2"))
        press(root, "Clear")
        assertTrue("Cleared: ${words(root)}", words(root).contains("0"))
        press(root, "Take one")
        assertTrue("A tally never goes below nought", words(root).contains("0"))

        val field = views(root).filterIsInstance<EditText>().single()
        field.setText("Nobody")
        ShadowLooper.idleMainLooper()
        assertTrue("An edit to a field without the keyboard is no person's: ${words(root)}", words(root).contains("Tally"))
        assertTrue("A person's typing lands where the field holds focus", field.requestFocus())
        field.setText("Zoë")
        ShadowLooper.idleMainLooper()
        assertTrue("The edit renamed the tally: ${words(root)}", words(root).contains("Zoë's tally"))
        assertEquals("The field keeps its own text across the redraw its edit caused", "Zoë",
            views(root).filterIsInstance<EditText>().single().text.toString())

        press(root, "Use night colours")
        assertTrue("Restyled: ${words(root)}", words(root).contains("Use day colours"))
        press(root, "Use day colours")
        assertTrue(words(root).contains("Use night colours"))
    }

    @Test
    fun theHeadlessViewCheckOpensNoWindowPressesTheFirstControlAndWritesItsVerdict() {
        val wanted = Intent(RuntimeEnvironment.getApplication(), HostActivity::class.java).putExtra("view_check", true)
        val activity = Robolectric.buildActivity(HostActivity::class.java, wanted).setup().get()
        val verdict = File(activity.filesDir, "view-check.txt").readText()
        assertEquals("Tally's ten rows draw, and pressing its first press draws a second frame", "OSPREY_ANDROID_VIEW_OK rows=10\n", verdict)
        assertTrue("The check ends its activity when it has written the verdict", activity.isFinishing)
    }
}
