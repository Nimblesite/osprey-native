package org.ospreylang.host

import android.view.View
import android.view.ViewGroup
import android.widget.CompoundButton
import android.widget.TextView
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLooper
import java.io.File

// A person's whole Storage session on the Android host [NATIVE-SHM-NODES], [UI-EFFECTS-MEASURE]: the
// activity opens Storage's real library through the host's own JNI bridge on a small folder tree in
// its home, draws the told split, sidebar, toolbar, meters and ranked listing with the platform's
// views, measures each folder it opens with the host's own walker, and every switch, row and
// action reaches Storage as its typed event.

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w800dp")
class StorageJourneyTest {
    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    private fun words(root: View) = views(root).filterIsInstance<TextView>().filter { it.isShown }.map { it.text.toString() }

    private fun shows(root: View, text: String) = words(root).any { it.contains(text) }

    /** Lets the host's walker and the main thread run until `held`, for at most ten seconds. */
    private fun until(root: View, what: String, held: () -> Boolean) {
        val deadline = System.currentTimeMillis() + 10_000
        while (!held() && System.currentTimeMillis() < deadline) {
            ShadowLooper.idleMainLooper()
            Thread.sleep(20)
        }
        assertTrue("$what: ${words(root)}", held())
    }

    /** The nearest clickable view holding the words `text`, tapped as a person's finger would. */
    private fun tap(root: View, text: String) {
        val label = views(root).filterIsInstance<TextView>().firstOrNull { it.isShown && it.text.toString() == text }
        assertNotNull("\"$text\" is drawn: ${words(root)}", label)
        var view: View? = label
        while (view != null && !view.isClickable) view = view.parent as? View
        assertNotNull("\"$text\" sits in something a finger can press", view)
        assertTrue(view!!.performClick())
        ShadowLooper.idleMainLooper()
    }

    private fun write(file: File, bytes: Int) {
        file.parentFile?.mkdirs()
        file.writeBytes(ByteArray(bytes))
    }

    @Test
    fun aPersonMeasuresTheirHomeHidesWhatIsHiddenOpensAFolderAndGoesBackUp() {
        val home = RuntimeEnvironment.getApplication().filesDir
        write(File(home, "Videos/clip.bin"), 3_000_000)
        write(File(home, "Code/app.bin"), 512_000)
        write(File(home, "notes.txt"), 10_000)
        write(File(home, ".cache/big.bin"), 2_000_000)

        val activity = Robolectric.buildActivity(HostActivity::class.java).setup().get()
        val root = activity.window.decorView
        until(root, "The sidebar names Home and the home folder's walk ranks its children") {
            shows(root, "Home") && shows(root, "Videos") && shows(root, "notes.txt") && shows(root, ".cache")
        }
        for (tool in listOf("Up", "Rescan", "Choose Folder…", "Hidden items")) assertTrue("The toolbar offers $tool", shows(root, tool))
        assertTrue("Hidden items are counted while the switch is on", shows(root, "Hidden items are counted."))
        assertTrue("Each child shows its share of the whole", words(root).any { it.contains(" · ") && it.contains("%") })

        val hidden = views(root).filterIsInstance<CompoundButton>().single { it.text.toString() == "Hidden items" || it.contentDescription?.toString() == "Hidden items" }
        assertTrue("Hidden items start switched on", hidden.isChecked)
        hidden.performClick()
        until(root, "Switching hidden items off leaves .cache out") { !shows(root, ".cache") && shows(root, "Hidden items are left out.") }
        assertTrue("Videos still shows", shows(root, "Videos"))

        tap(root, "Videos")
        until(root, "Opening Videos walks it and lists its clip") { shows(root, "clip.bin") }
        assertFalse("The home folder's notes are not in Videos", shows(root, "notes.txt"))

        tap(root, "Up")
        until(root, "Up walks the home folder again") { shows(root, "notes.txt") && shows(root, "Videos") }

        tap(root, "Rescan")
        until(root, "A rescan measures the same folder again") { shows(root, "notes.txt") }
    }
}
