package org.ospreylang.host

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Rect
import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
import android.view.accessibility.AccessibilityNodeProvider
import android.widget.FrameLayout
import android.widget.LinearLayout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

// A scene's accessible elements reach assistive services ([UI-MACHINE-A11Y], [UI-MARKUP-A11Y]; WCAG 1.3.1, 2.1.1
// and 4.1.2): one virtual node per element (scene row code 22) with its role, plain-words label, value, state
// and place on screen, and an assistive action sends the press and release a hand would send there.

@RunWith(RobolectricTestRunner::class)
class SceneAccessTest {
    private val context = RuntimeEnvironment.getApplication()

    private fun views(root: View): List<View> =
        listOf(root) + ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    /** Tally over its bridge, told one 150 by 100 scene with the elements `rows` writes, laid out 300 by 200 (two
     * pixels a scene unit) and drawn once. */
    private fun scene(scrolls: Boolean = false, rows: FrameWire.() -> Unit): Pair<Store, View> {
        val store = Store(emptyList())
        val page = LinearLayout(context).apply { orientation = LinearLayout.VERTICAL }
        val renderer = ToldRenderer(context, store)
        store.onFrame = { if (it.told) renderer.render(page) }
        store.start(emptyList(), false, "android", context.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        val told = Tree.Obj(mapOf("kind" to Tree.Str("scene"), "sceneRow" to Tree.Num(SCENE_ROW.toDouble()), "event" to Tree.Num(2.0), "scrolls" to Tree.Bit(scrolls)))
        val wire = FrameWire().apply { region("root", told) }
        wire.shape(SCENE, index = SCENE_ROW, values = listOf(SCENE_WIDE, SCENE_TALL, 0.0, 0.0, 0.0))
        wire.rows()
        store.adopt(wire.read())
        page.measure(View.MeasureSpec.makeMeasureSpec(WIDE, View.MeasureSpec.EXACTLY), View.MeasureSpec.makeMeasureSpec(TALL, View.MeasureSpec.EXACTLY))
        page.layout(0, 0, WIDE, TALL)
        page.draw(Canvas(Bitmap.createBitmap(WIDE, TALL, Bitmap.Config.ARGB_8888)))
        return store to views(page).single { it !is ViewGroup }
    }

    /** One element row and its range row, as `Scenes.kt` reads them: role, box, value, selected flag and label, then
     * the minimum and maximum. */
    private fun FrameWire.element(role: Long, label: String, box: List<Double>, value: Double = 0.0, range: Pair<Double, Double> = 0.0 to 0.0, selected: Boolean = false) {
        shape(ELEMENT, index = role, values = box + value, colour = if (selected) 1 else 0, words = label)
        shape(POINT, values = listOf(range.first, range.second, 0.0, 0.0, 0.0))
    }

    private fun FrameWire.playVolumeKitchen() {
        element(Part.BUTTON, "Play", listOf(10.0, 20.0, 40.0, 10.0))
        element(Part.SLIDER, "Volume", listOf(0.0, 50.0, 100.0, 8.0), value = 5.0, range = 0.0 to 10.0)
        element(Part.MENU_ITEM, "Kitchen", listOf(60.0, 70.0, 30.0, 12.0), selected = true)
        element(Part.POPUP, "Speed: 1×", listOf(100.0, 80.0, 50.0, 20.0))
    }

    private fun bounds(node: AccessibilityNodeInfo) = Rect().also(node::getBoundsInScreen)

    private fun progress(value: Float) = Bundle().apply { putFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE, value) }

    @Test
    fun eachElementOfASceneIsAVirtualNodeWithItsRoleLabelValueAndPlace() {
        val (store, canvas) = scene { playVolumeKitchen() }
        val provider = canvas.accessibilityNodeProvider
        assertNotNull("A scene with elements has a node provider", provider)
        assertTrue("Assistive services are shown the scene", canvas.isImportantForAccessibility)
        val whole = canvas.createAccessibilityNodeInfo()
        assertEquals("The scene's own node lists every element", 4, whole.childCount)
        assertEquals("The provider gives the same node for the view itself", 4, provider.createAccessibilityNodeInfo(AccessibilityNodeProvider.HOST_VIEW_ID)?.childCount)
        assertFalse("A scene that does not scroll does not say it scrolls", whole.isScrollable)

        val play = provider.createAccessibilityNodeInfo(0)!!
        assertEquals("A button is the platform's button", "android.widget.Button", play.className)
        assertEquals("Its label is its plain words", "Play", play.contentDescription)
        assertEquals("Its box is its scene bounds at two pixels a unit", Rect(20, 40, 100, 60), bounds(play))
        assertTrue("A button can be pressed", play.isClickable && AccessibilityAction.ACTION_CLICK in play.actionList)
        assertTrue("It is enabled and on screen", play.isEnabled && play.isVisibleToUser)
        assertNull("A button has no range", play.rangeInfo)
        assertFalse("A button is not selected", play.isSelected)
        assertFalse("A button takes no range action", AccessibilityAction.ACTION_SCROLL_FORWARD in play.actionList || AccessibilityAction.ACTION_SET_PROGRESS in play.actionList)
        assertTrue("A screen reader can move to it", AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS in play.actionList)

        val volume = provider.createAccessibilityNodeInfo(1)!!
        assertEquals("A slider is the platform's seek bar", "android.widget.SeekBar", volume.className)
        assertEquals("Volume", volume.contentDescription)
        assertEquals(Rect(0, 100, 200, 116), bounds(volume))
        assertEquals("A slider's range is a plain number", AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_FLOAT, volume.rangeInfo.type)
        assertEquals("Its least, most and present value", listOf(0f, 10f, 5f), listOf(volume.rangeInfo.min, volume.rangeInfo.max, volume.rangeInfo.current))
        for (action in listOf(AccessibilityAction.ACTION_SCROLL_FORWARD, AccessibilityAction.ACTION_SCROLL_BACKWARD, AccessibilityAction.ACTION_SET_PROGRESS)) {
            assertTrue("A slider takes range action ${action.id}", action in volume.actionList)
        }
        assertFalse("A slider is stepped and set, not pressed", volume.isClickable || AccessibilityAction.ACTION_CLICK in volume.actionList)

        val kitchen = provider.createAccessibilityNodeInfo(2)!!
        assertEquals("A menu item is pressed like a button", "android.widget.Button", kitchen.className)
        assertEquals("Kitchen", kitchen.contentDescription)
        assertEquals(Rect(120, 140, 180, 164), bounds(kitchen))
        assertTrue("The chosen menu item says it is selected, and can be pressed", kitchen.isSelected && kitchen.isClickable)

        val speed = provider.createAccessibilityNodeInfo(3)!!
        assertEquals("A popup's opener is a button", "android.widget.Button", speed.className)
        assertEquals("A label keeps every letter", "Speed: 1×", speed.contentDescription)
        assertEquals(Rect(200, 160, 300, 200), bounds(speed))
        assertFalse("Only a menu item carries a selection", speed.isSelected)
        assertEquals("Reading the nodes sent nothing to refuse", emptyList<String>(), store.diagnostics)
        assertEquals("The application is still running", null, store.failure)
        store.close()
    }

    /** The application answers a press with its own next frame, so each action is performed on a scene told afresh. */
    @Test
    fun anAssistiveActionOnAnElementReachesTheApplicationAsAPressAndItsRelease() {
        for ((id, action, arguments) in listOf(
            Triple(0, AccessibilityAction.ACTION_CLICK, null),
            Triple(1, AccessibilityAction.ACTION_SCROLL_FORWARD, null),
            Triple(1, AccessibilityAction.ACTION_SCROLL_BACKWARD, null),
            Triple(1, AccessibilityAction.ACTION_SET_PROGRESS, progress(7.5f)),
            Triple(2, AccessibilityAction.ACTION_CLICK, null),
            Triple(3, AccessibilityAction.ACTION_CLICK, null),
        )) {
            val (store, canvas) = scene { playVolumeKitchen() }
            val before = store.revision
            assertTrue("Element $id takes action ${action.id}", canvas.accessibilityNodeProvider.performAction(id, action.id, arguments))
            assertEquals("A press and its release reached the application (element $id, action ${action.id})", before + 2, store.revision)
            assertEquals("The application handled them (element $id, action ${action.id})", null, store.failure)
            assertEquals("Neither was refused (element $id, action ${action.id})", emptyList<String>(), store.diagnostics)
            store.close()
        }
        val (store, canvas) = scene { playVolumeKitchen() }
        val provider = canvas.accessibilityNodeProvider
        val before = store.revision
        for ((id, action, arguments) in listOf(
            Triple(0, AccessibilityAction.ACTION_SCROLL_FORWARD, null),
            Triple(0, AccessibilityAction.ACTION_SET_PROGRESS, progress(1f)),
            Triple(1, AccessibilityAction.ACTION_CLICK, null),
            Triple(1, AccessibilityAction.ACTION_SET_PROGRESS, null),
            Triple(1, AccessibilityAction.ACTION_SET_PROGRESS, Bundle()),
            Triple(1, AccessibilityAction.ACTION_SET_PROGRESS, progress(Float.NaN)),
            Triple(2, AccessibilityAction.ACTION_LONG_CLICK, null),
        )) {
            assertFalse("Element $id refuses action ${action.id}", provider.performAction(id, action.id, arguments))
            assertEquals("A refused action sends nothing (element $id, action ${action.id})", before, store.revision)
        }
        assertEquals("The elements are still there", 4, canvas.createAccessibilityNodeInfo().childCount)
        assertEquals("The application is still running", null, store.failure)
        assertEquals("Nothing was refused by the application", emptyList<String>(), store.diagnostics)
        store.close()
    }

    @Test
    fun aScreenReaderMovesThroughTheElementsAndAnUnknownOneIsRefused() {
        val (store, canvas) = scene { playVolumeKitchen() }
        val provider = canvas.accessibilityNodeProvider
        val before = store.revision
        val focus = AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS
        val clear = AccessibilityAction.ACTION_CLEAR_ACCESSIBILITY_FOCUS
        assertFalse("Nothing is focused at first", provider.createAccessibilityNodeInfo(1)!!.isAccessibilityFocused)
        assertFalse("Focus that is not held cannot be cleared", provider.performAction(1, clear.id, null))
        assertTrue("A screen reader moves to the slider", provider.performAction(1, focus.id, null))
        val held = provider.createAccessibilityNodeInfo(1)!!
        assertTrue("The slider says it holds accessibility focus", held.isAccessibilityFocused)
        assertTrue("It now offers to give focus up, not to take it", clear in held.actionList && focus !in held.actionList)
        assertFalse("The button does not hold it", provider.createAccessibilityNodeInfo(0)!!.isAccessibilityFocused)
        assertFalse("Focus already held is not taken twice", provider.performAction(1, focus.id, null))
        assertFalse("Another element cannot clear it", provider.performAction(0, clear.id, null))
        assertTrue("The slider gives it up", provider.performAction(1, clear.id, null))
        assertFalse("And no longer holds it", provider.createAccessibilityNodeInfo(1)!!.isAccessibilityFocused)
        assertTrue("The screen reader moves on to the menu item", provider.performAction(2, focus.id, null))
        assertEquals("Moving focus sends the application nothing", before, store.revision)

        for (unknown in listOf(4, 5, -2, -7, Int.MAX_VALUE, Int.MIN_VALUE)) {
            assertNull("There is no element $unknown", provider.createAccessibilityNodeInfo(unknown))
            for (action in listOf(AccessibilityAction.ACTION_CLICK, focus, clear, AccessibilityAction.ACTION_SCROLL_FORWARD)) {
                assertFalse("Element $unknown takes no action ${action.id}", provider.performAction(unknown, action.id, null))
            }
        }
        assertEquals("An unknown element sends nothing", before, store.revision)
        assertEquals("The application is still running", null, store.failure)
        assertEquals("Nothing was refused by the application", emptyList<String>(), store.diagnostics)
        store.close()
    }

    @Test
    fun aSceneWithNoElementsStaysOnePlainViewAndAScrollingSceneKeepsItsScrollActions() {
        val (plain, still) = scene { }
        assertNull("A scene with no elements has no node provider", still.accessibilityNodeProvider)
        val quiet = still.createAccessibilityNodeInfo()
        assertEquals("It has no children", 0, quiet.childCount)
        assertFalse("It does not say it scrolls", quiet.isScrollable)
        assertFalse("It offers no scroll", AccessibilityAction.ACTION_SCROLL_FORWARD in quiet.actionList)
        assertFalse("It performs no scroll", still.performAccessibilityAction(AccessibilityAction.ACTION_SCROLL_FORWARD.id, null))
        assertEquals("The application is still running", null, plain.failure)
        plain.close()

        val (scrolling, canvas) = scene(scrolls = true) { playVolumeKitchen() }
        val provider = canvas.accessibilityNodeProvider
        val whole = provider.createAccessibilityNodeInfo(AccessibilityNodeProvider.HOST_VIEW_ID)!!
        assertEquals("A scrolling scene lists its elements", 4, whole.childCount)
        assertTrue("And still says it scrolls", whole.isScrollable)
        val before = scrolling.revision
        for (action in ScrollActions.offered) {
            assertTrue("It still offers scroll action ${action.id}", action in whole.actionList)
            assertTrue("An assistive service performs action ${action.id} on the scene itself", provider.performAction(AccessibilityNodeProvider.HOST_VIEW_ID, action.id, null))
        }
        assertEquals("Each scroll reached the application", before + ScrollActions.offered.size, scrolling.revision)
        assertEquals("The application handled every one", null, scrolling.failure)
        assertEquals("Nothing was refused", emptyList<String>(), scrolling.diagnostics)
        scrolling.close()

        val (pressed, under) = scene(scrolls = true) { playVolumeKitchen() }
        val from = pressed.revision
        assertTrue("A button in a scrolling scene is still pressed", under.accessibilityNodeProvider.performAction(0, AccessibilityAction.ACTION_CLICK.id, null))
        assertEquals("Its press and release reached the application", from + 2, pressed.revision)
        assertEquals("The application handled them", null, pressed.failure)
        assertEquals("Neither was refused", emptyList<String>(), pressed.diagnostics)
        pressed.close()

        val (unscrolled, fixed) = scene { playVolumeKitchen() }
        assertFalse("A scene that does not scroll takes no scroll for itself", fixed.accessibilityNodeProvider.performAction(AccessibilityNodeProvider.HOST_VIEW_ID, AccessibilityAction.ACTION_SCROLL_FORWARD.id, null))
        assertEquals("The application is still running", null, unscrolled.failure)
        unscrolled.close()
    }

    /** The cases the SwiftUI host's `PointerInputTests` and the FerroUI host's `scene/access.rs` pin, so every host
     * presses an element at the same place. */
    @Test
    fun anElementPressesWhereAHandWould() {
        val go = Element(Part.BUTTON, "Go", 10.0, 20.0, 40.0, 10.0, 0.0, 0.0, 0.0, false)
        assertEquals("A button presses, then releases, at its centre",
            listOf(Touch.pointer(3, 30.0, 25.0, true, false), Touch.pointer(3, 30.0, 25.0, false, false)), go.presses(3))
        assertEquals("A click is that press", go.presses(3), go.acted(3, AccessibilityAction.ACTION_CLICK.id, null))
        assertEquals("A button takes a click only", listOf(AccessibilityAction.ACTION_CLICK), go.offered())

        val speed = Element(Part.SLIDER, "Speed", 0.0, 0.0, 100.0, 8.0, 5.0, 0.0, 10.0, false)
        for ((value, x) in listOf(5.0 to 50.0, 0.0 to 0.0, 10.0 to 100.0, 2.5 to 25.0, -4.0 to 0.0, 99.0 to 100.0)) {
            assertEquals("$value presses at $x along the slider",
                listOf(Touch.pointer(1, x, 4.0, true, false), Touch.pointer(1, x, 4.0, false, false)), speed.presses(1, value))
        }
        assertEquals("One step is a twentieth of the range", 5.5 to 4.5, speed.stepped(true) to speed.stepped(false))
        assertEquals("Forward lands one step on", speed.presses(1, 5.5), speed.acted(1, AccessibilityAction.ACTION_SCROLL_FORWARD.id, null))
        assertEquals("Backward lands one step back", speed.presses(1, 4.5), speed.acted(1, AccessibilityAction.ACTION_SCROLL_BACKWARD.id, null))
        assertEquals("A set value lands at its place", speed.presses(1, 7.5), speed.acted(1, AccessibilityAction.ACTION_SET_PROGRESS.id, progress(7.5f)))
        assertEquals("A set value past the end lands at the end", 100.0, speed.acted(1, AccessibilityAction.ACTION_SET_PROGRESS.id, progress(40f))?.first()?.x)
        assertNull("A value that is no number has no place", speed.presses(1, Double.NaN))
        assertNull("A slider is not clicked", speed.acted(1, AccessibilityAction.ACTION_CLICK.id, null))

        val full = speed.copy(value = 10.0)
        assertEquals("A slider at its end steps back only", listOf(AccessibilityAction.ACTION_SCROLL_BACKWARD, AccessibilityAction.ACTION_SET_PROGRESS), full.offered())
        assertNull("So forward is refused", full.acted(1, AccessibilityAction.ACTION_SCROLL_FORWARD.id, null))
        assertEquals("A slider at its start steps on only", listOf(AccessibilityAction.ACTION_SCROLL_FORWARD, AccessibilityAction.ACTION_SET_PROGRESS), speed.copy(value = 0.0).offered())
        val flat = Element(Part.SLIDER, "Flat", 0.0, 0.0, 10.0, 2.0, 1.0, 1.0, 1.0, false)
        assertEquals("A slider with no range offers no action", emptyList<AccessibilityAction>(), flat.offered())
        assertNull("And has no place to press: nothing is divided by nothing", flat.presses(2, 1.0))
        assertEquals("The parts by role", listOf(Part.PRESSED, Part.SLID, Part.PRESSED, Part.PRESSED, Part.READ),
            (0L..4L).map { Part.of(go.copy(role = it)) })
    }

    /** The provider over a scene held in hand, so every touch it sends is seen: an announce-only element (role 4)
     * is read but takes no action, as on the SwiftUI and FerroUI hosts. */
    @Test
    fun theProviderSendsExactlyThePressesAndAnAnnouncementTakesNoAction() {
        val elements = listOf(
            Element(Part.BUTTON, "Go", 10.0, 20.0, 40.0, 10.0, 0.0, 0.0, 0.0, false),
            Element(Part.SLIDER, "Speed", 0.0, 40.0, 100.0, 8.0, 5.0, 0.0, 10.0, false),
            Element(ANNOUNCED, "Score: 3", 5.0, 60.0, 20.0, 10.0, 0.0, 0.0, 0.0, false))
        var shown: Scene? = Scene(SCENE_WIDE, SCENE_TALL, 0.0, emptyList(), emptyList(), elements)
        val sent = mutableListOf<Touch>()
        val host = View(context).apply { layout(0, 0, WIDE, TALL) }
        val provider = SceneNodes(host, { shown }, { 7L }) { sent += it }
        assertTrue("The scene has elements to show", provider.any)

        val score = provider.createAccessibilityNodeInfo(2)!!
        assertEquals("An announcement is the platform's text", "android.widget.TextView", score.className)
        assertEquals("Score: 3", score.contentDescription)
        assertEquals(Rect(10, 120, 50, 140), bounds(score))
        assertFalse("It cannot be pressed", score.isClickable || AccessibilityAction.ACTION_CLICK in score.actionList)
        assertEquals("It offers only to take a screen reader's focus", listOf(AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS), score.actionList)
        for (action in listOf(AccessibilityAction.ACTION_CLICK, AccessibilityAction.ACTION_SCROLL_FORWARD, AccessibilityAction.ACTION_SET_PROGRESS)) {
            assertFalse("An announcement takes no action ${action.id}", provider.performAction(2, action.id, progress(1f)))
        }
        assertTrue("A screen reader can still move to it and read it", provider.performAction(2, AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS.id, null))
        assertEquals("None of that sent a touch", emptyList<Touch>(), sent)

        assertTrue(provider.performAction(0, AccessibilityAction.ACTION_CLICK.id, null))
        assertEquals("A click is one press and one release at the button's centre, for scene 7",
            listOf(Touch.pointer(7, 30.0, 25.0, true, false), Touch.pointer(7, 30.0, 25.0, false, false)), sent)
        sent.clear()
        assertTrue(provider.performAction(1, AccessibilityAction.ACTION_SCROLL_FORWARD.id, null))
        assertTrue(provider.performAction(1, AccessibilityAction.ACTION_SCROLL_BACKWARD.id, null))
        assertTrue(provider.performAction(1, AccessibilityAction.ACTION_SET_PROGRESS.id, progress(2.5f)))
        assertEquals("Each range action is a press and a release along the slider",
            listOf(55.0 to true, 55.0 to false, 45.0 to true, 45.0 to false, 25.0 to true, 25.0 to false), sent.map { Math.round(it.x * 1e6) / 1e6 to it.down })
        assertTrue("Every one is a pointer over scene 7 at the slider's middle height, with no Shift",
            sent.all { it.kind == Touch.POINTER && it.ordinal == 7L && it.y == 44.0 && !it.shift })
        sent.clear()

        shown = Scene(SCENE_WIDE, SCENE_TALL, TOO_FAR_OUT, emptyList(), emptyList(), elements)
        assertFalse("A scene with no scale shows nothing to press", provider.performAction(0, AccessibilityAction.ACTION_CLICK.id, null))
        assertFalse("Its elements are not on screen", provider.createAccessibilityNodeInfo(0)!!.isVisibleToUser)
        shown = Scene(SCENE_WIDE, SCENE_TALL, 0.0, emptyList(), emptyList(), listOf(elements[0].copy(x = 400.0)))
        assertFalse("An element outside the view is not shown to the user", provider.createAccessibilityNodeInfo(0)!!.isVisibleToUser)
        assertNull("An element that has gone has no node", provider.createAccessibilityNodeInfo(1))
        shown = null
        assertFalse("A canvas with no scene has no elements", provider.any)
        assertNull(provider.createAccessibilityNodeInfo(0))
        assertFalse(provider.performAction(0, AccessibilityAction.ACTION_CLICK.id, null))
        assertEquals("Nothing more was sent", emptyList<Touch>(), sent)
    }

    /** Someone exploring by touch hears the element under the finger, and a screen reader hears focus move
     * (WCAG 4.1.2): each is one event that names the element, sent up through the view's parent. */
    @Test
    fun exploringByTouchAnnouncesTheElementUnderTheFinger() {
        val elements = listOf(
            Element(Part.BUTTON, "Go", 10.0, 20.0, 40.0, 10.0, 0.0, 0.0, 0.0, false),
            Element(Part.SLIDER, "Speed", 0.0, 40.0, 100.0, 8.0, 5.0, 0.0, 10.0, false),
            Element(Part.BUTTON, "Under", 10.0, 20.0, 40.0, 10.0, 0.0, 0.0, 0.0, false))
        val heard = mutableListOf<Triple<Int, String, String>>()
        val parent = object : FrameLayout(context) {
            override fun requestSendAccessibilityEvent(child: View, event: AccessibilityEvent): Boolean {
                heard += Triple(event.eventType, event.contentDescription.toString(), event.className.toString())
                return true
            }
        }
        val host = View(context)
        parent.addView(host)
        host.layout(0, 0, WIDE, TALL)
        val sent = mutableListOf<Touch>()
        val provider = SceneNodes(host, { Scene(SCENE_WIDE, SCENE_TALL, 0.0, emptyList(), emptyList(), elements) }, { 7L }) { sent += it }
        val services = shadowOf(context.getSystemService(AccessibilityManager::class.java))

        assertFalse("With no assistive service a hover is the platform's", provider.hovered(40f, 50f, false))
        assertTrue("Focus still moves", provider.performAction(0, AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS.id, null))
        assertTrue(provider.performAction(0, AccessibilityAction.ACTION_CLEAR_ACCESSIBILITY_FOCUS.id, null))
        assertEquals("But nobody is listening, so nothing is announced", emptyList<Triple<Int, String, String>>(), heard)

        services.setEnabled(true)
        assertFalse("A service that does not explore by touch leaves a hover to the platform", provider.hovered(40f, 50f, false))
        services.setTouchExplorationEnabled(true)
        assertTrue("A finger over the button is the button's (20 by 25 in scene units)", provider.hovered(40f, 50f, false))
        assertTrue("Moving inside it is still the button's", provider.hovered(42f, 52f, false))
        assertTrue("Moving onto the slider is the slider's", provider.hovered(100f, 90f, false))
        assertTrue("Moving off every element ends the slider's hover", provider.hovered(280f, 190f, false))
        assertFalse("Bare canvas is the view's own", provider.hovered(281f, 190f, false))
        assertFalse("A place that is no number is nowhere", provider.hovered(Float.NaN, 50f, false))
        assertTrue("A finger back on the button", provider.hovered(40f, 50f, false))
        assertTrue("Lifting it ends the button's hover", provider.hovered(40f, 50f, true))
        assertFalse("Lifting it again is the view's own", provider.hovered(40f, 50f, true))
        val button = "android.widget.Button"
        assertEquals("Each element is entered and left once, by name; of two in one place the first is hit", listOf(
            Triple(AccessibilityEvent.TYPE_VIEW_HOVER_ENTER, "Go", button), Triple(AccessibilityEvent.TYPE_VIEW_HOVER_EXIT, "Go", button),
            Triple(AccessibilityEvent.TYPE_VIEW_HOVER_ENTER, "Speed", "android.widget.SeekBar"), Triple(AccessibilityEvent.TYPE_VIEW_HOVER_EXIT, "Speed", "android.widget.SeekBar"),
            Triple(AccessibilityEvent.TYPE_VIEW_HOVER_ENTER, "Go", button), Triple(AccessibilityEvent.TYPE_VIEW_HOVER_EXIT, "Go", button)), heard)
        heard.clear()

        assertTrue(provider.performAction(1, AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS.id, null))
        assertTrue(provider.performAction(1, AccessibilityAction.ACTION_CLEAR_ACCESSIBILITY_FOCUS.id, null))
        assertEquals("A listening screen reader hears focus arrive at the slider and leave it", listOf(
            Triple(AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED, "Speed", "android.widget.SeekBar"),
            Triple(AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED, "Speed", "android.widget.SeekBar")), heard)
        assertEquals("Hovering and focus send the application nothing", emptyList<Touch>(), sent)
        for ((place, inside) in listOf((10.0 to 20.0) to true, (49.999 to 29.999) to true, (50.0 to 25.0) to false, (30.0 to 30.0) to false,
                                       (9.999 to 25.0) to false, (30.0 to 19.999) to false, (Double.NaN to 25.0) to false, (30.0 to Double.NaN) to false)) {
            assertEquals("The button's box holds $place: $inside", inside, elements[0].holds(place.first, place.second))
        }
    }

    private companion object {
        const val WIDE = 300
        const val TALL = 200
        const val SCENE_WIDE = 150.0
        const val SCENE_TALL = 100.0
        /** The row codes of native.td: a scene marker, an accessible element and its range point. */
        const val SCENE = 20L
        const val ELEMENT = 22L
        const val POINT = 7L
        /** The told scene record's row: the region, its key, then its node. */
        const val SCENE_ROW = 2L
        /** The role of an element that is announced only. */
        const val ANNOUNCED = 4L
        /** A zoom so small that, as the scale a canvas takes, it is nought. */
        const val TOO_FAR_OUT = 1e-60
    }
}
