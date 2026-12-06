package org.ospreylang.host

import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.TextView
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLooper
import org.robolectric.shadows.ShadowPopupMenu

// A person setting up the Osprey Agent on the Android host [NATIVE-SHM-NODES], [UI-COMPONENTS]: the activity
// opens the Agent's real library through the host's own JNI bridge and draws its split, sidebar, inspector,
// rows, pickers, fields and labels with the platform's views. A picker offers its choices in the
// platform's popup menu and delivers the chosen key; a field delivers what was typed into it. Nothing is
// sent anywhere: no API key is ever given.

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w800dp")
class AgentJourneyTest {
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
        assertTrue("$what: ${words(root).take(60)}", held())
    }

    private fun laidOut(root: View) {
        root.measure(View.MeasureSpec.makeMeasureSpec(1600, View.MeasureSpec.EXACTLY), View.MeasureSpec.makeMeasureSpec(1200, View.MeasureSpec.EXACTLY))
        root.layout(0, 0, 1600, 1200)
    }

    private fun tap(root: View, text: String) {
        val label = views(root).filterIsInstance<TextView>().firstOrNull { it.isShown && it.text.toString() == text }
        assertNotNull("\"$text\" is drawn: ${words(root).take(60)}", label)
        var view: View? = label
        while (view != null && !view.isClickable) view = view.parent as? View
        assertNotNull("\"$text\" sits in something a finger can press", view)
        assertTrue(view!!.performClick())
        ShadowLooper.idleMainLooper()
        laidOut(root)
    }

    /** Opens the picker a person reads as `named` and chooses the choice labelled `choice` from its menu. */
    private fun choose(root: View, named: String, choice: String): List<String> {
        val picker = views(root).firstOrNull { it.isShown && it.contentDescription?.toString() == named && it.isClickable }
        assertNotNull("A picker named \"$named\" is drawn", picker)
        assertTrue(picker!!.performClick())
        val menu = ShadowPopupMenu.getLatestPopupMenu()
        assertNotNull("Pressing the picker opens its menu", menu)
        val items = (0 until menu.menu.size()).map { menu.menu.getItem(it) }
        val offered = items.map { it.title.toString() }
        val item = items.firstOrNull { it.title.toString() == choice }
        assertNotNull("The menu offers \"$choice\": $offered", item)
        item!!.javaClass.getMethod("invoke").invoke(item)
        ShadowLooper.idleMainLooper()
        laidOut(root)
        return offered
    }

    @Test
    fun aPersonLooksAroundTheAgentWritesAMessageAndChoosesAModel() {
        val controller = Robolectric.buildActivity(HostActivity::class.java).setup()
        val root = controller.get().window.decorView
        until(root, "The Agent greets a new chat") { shows(root, "What should we build?") }
        laidOut(root)
        for (part in listOf("New chat", "Settings", "USAGE", "Context", "Requests", "Tool calls", "Tokens in", "Tokens out", "FILES CHANGED", "Nothing yet", "MCP")) {
            assertTrue("The Agent shows $part", shows(root, part))
        }
        assertTrue("Without a key the composer says what to do", shows(root, "No API key for DeepSeek. Add one to send."))
        assertTrue("The run capability this host does not answer is refused by name", shows(root, "Unknown capability"))

        val message = views(root).filterIsInstance<EditText>().firstOrNull { it.isShown }
        assertNotNull("The composer's message field is drawn", message)
        assertTrue("A person's typing lands where the field holds focus", message!!.requestFocus())
        message.setText("Explain the layout")
        ShadowLooper.idleMainLooper()
        laidOut(root)
        assertTrue("The field keeps the words across the redraw they caused", message.text.toString() == "Explain the layout")

        tap(root, "Explain this project — what it does and how it is laid out")
        laidOut(root)
        assertFalse("Without DeepSeek's key the suggestion starts no run", shows(root, "Working…"))
        tap(root, "New chat")
        until(root, "A new chat greets again") { shows(root, "What should we build?") }

        // The picker offers the chat's model and every model of a provider that is ready; a local one needs no key.
        val models = choose(root, "Model", "DeepSeek · DeepSeek Chat")
        assertTrue("The model picker offers more than one model: $models", models.size > 1)
        val other = models.first { it != "DeepSeek · DeepSeek Chat" }
        choose(root, "Model", other)
        val model = other.substringAfter(" · ")
        until(root, "Choosing $other names $model in the chat's header") { words(root).contains(model) }
        assertFalse("Nothing failed on the way", shows(root, "Osprey could not"))
        controller.pause().stop().destroy()
    }
}
