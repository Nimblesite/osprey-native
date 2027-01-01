package org.ospreylang.host

import android.graphics.Rect
import android.os.Bundle
import android.view.View
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
import android.view.accessibility.AccessibilityNodeProvider
import kotlin.math.roundToInt

// Implements [UI-MACHINE-A11Y] and [UI-MARKUP-A11Y] for the Android host (WCAG 1.3.1, 2.1.1 and 4.1.2): each
// accessible element of a scene (scene row code 22) is one virtual node under the scene's view, with its role,
// plain-words label, value, state and place on screen. An assistive action is sent as the pointer press and
// release a hand would send at the same place, as the SwiftUI host's `SceneAccess.presses` and the FerroUI host's
// `scene/access.rs` send it, so the application cannot tell a screen reader from a hand.

/** What an element is to an assistive service, with the platform class that names it. */
internal enum class Part(val className: String) {
    /** A button, a popup's opener or a menu item: pressed. */
    PRESSED("android.widget.Button"),
    /** A slider: stepped and set along its range. */
    SLID("android.widget.SeekBar"),
    /** Announce only: read, never acted on. */
    READ("android.widget.TextView");

    companion object {
        /** The roles native.td gives an element row's `index`. */
        const val BUTTON = 0L
        const val SLIDER = 1L
        const val POPUP = 2L
        const val MENU_ITEM = 3L

        /** The part an element plays. A role that is not one to press or slide takes no action. */
        fun of(element: Element) = when (element.role) {
            BUTTON, POPUP, MENU_ITEM -> PRESSED
            SLIDER -> SLID
            else -> READ
        }
    }
}

/** One step of a slider is this share of its range, as every host steps it ([UI-MACHINE-A11Y]). */
internal const val SLIDER_STEPS = 20.0

/** How far along the slider's range `value` lies, from 0 to 1, clamped. Null for a range with no length and for
 * a value that is no number: neither is a place along it. */
internal fun Element.along(value: Double): Double? {
    val span = max - min
    return if (span > 0 && value.isFinite()) ((value - min) / span).coerceIn(0.0, 1.0) else null
}

/** The slider's value one step on (`forward`) or back. */
internal fun Element.stepped(forward: Boolean): Double = value + (max - min) / SLIDER_STEPS * if (forward) 1 else -1

/** A press and its release over the scene numbered `ordinal`, in scene units: at the element's centre, or at
 * `value`'s place along a slider. Null when `value` has no place along it. */
internal fun Element.presses(ordinal: Long, value: Double? = null): List<Touch>? {
    val across = if (value == null) w / 2 else w * (along(value) ?: return null)
    return listOf(true, false).map { Touch.pointer(ordinal, x + across, y + h / 2, it, false) }
}

/** True when the place `x`, `y`, in scene units, lies in the element's box. A place that is no number lies nowhere. */
internal fun Element.holds(x: Double, y: Double) = x >= this.x && x < this.x + w && y >= this.y && y < this.y + h

/** The actions the element takes: a press for what is pressed, the range actions for a slider that can still
 * move that way, and none for an element that is only read. */
internal fun Element.offered(): List<AccessibilityAction> = when (Part.of(this)) {
    Part.PRESSED -> listOf(AccessibilityAction.ACTION_CLICK)
    Part.SLID -> listOfNotNull(
        AccessibilityAction.ACTION_SCROLL_FORWARD.takeIf { value < max },
        AccessibilityAction.ACTION_SCROLL_BACKWARD.takeIf { value > min },
        AccessibilityAction.ACTION_SET_PROGRESS.takeIf { max > min })
    Part.READ -> emptyList()
}

/** What the action numbered `action` sends for this element; null when the element does not take it. */
internal fun Element.acted(ordinal: Long, action: Int, arguments: Bundle?): List<Touch>? {
    if (offered().none { it.id == action }) return null
    if (action == AccessibilityAction.ACTION_CLICK.id) return presses(ordinal)
    return presses(ordinal, slid(action, arguments) ?: return null)
}

/** The value a range action asks a slider for; null when a set carries no value. */
private fun Element.slid(action: Int, arguments: Bundle?): Double? = when (action) {
    AccessibilityAction.ACTION_SCROLL_FORWARD.id -> stepped(true)
    AccessibilityAction.ACTION_SCROLL_BACKWARD.id -> stepped(false)
    else -> arguments?.takeIf { it.containsKey(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE) }
        ?.getFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE)?.toDouble()
}

/** The virtual nodes of the scene `scene` gives, under the view `host` that draws it: one per element, numbered
 * by its place in the scene's list. `ordinal` numbers the scene for the application and `send` delivers a touch
 * to it. */
internal class SceneNodes(private val host: View, private val scene: () -> Scene?, private val ordinal: () -> Long,
                          private val send: (Touch) -> Unit) : AccessibilityNodeProvider() {
    private var focused = NOWHERE
    private var hovering = NOWHERE
    private var told: List<Element> = emptyList()

    private val elements get() = scene()?.access ?: emptyList()

    /** True when the scene has an element to show; a scene with none stays one plain view. */
    val any get() = elements.isNotEmpty()

    /** The scene was told again: assistive services read its elements again when they changed. The view's parent
     * gathers these, so a scene that changes every frame does not flood them. */
    fun refreshed() {
        val now = elements
        if (now == told) return
        told = now
        if (focused >= now.size) focused = NOWHERE
        if (hovering >= now.size) hovering = NOWHERE
        host.parent?.notifySubtreeAccessibilityStateChanged(host, host, AccessibilityEvent.CONTENT_CHANGE_TYPE_SUBTREE)
    }

    /** The finger of someone exploring by touch is at `x`, `y` in the view's pixels, or has left it (`gone`): the
     * element it left says so, and the one now under it is read out (WCAG 4.1.2). True when the touch was an
     * element's, so the view does not also speak for itself; false whenever nobody explores by touch. */
    fun hovered(x: Float, y: Float, gone: Boolean): Boolean {
        if (!exploring()) return false
        val was = hovering
        hovering = if (gone) NOWHERE else under(x, y)
        if (hovering != was) {
            elements.getOrNull(was)?.let { announce(was, it, AccessibilityEvent.TYPE_VIEW_HOVER_EXIT) }
            elements.getOrNull(hovering)?.let { announce(hovering, it, AccessibilityEvent.TYPE_VIEW_HOVER_ENTER) }
        }
        return hovering != NOWHERE || was != NOWHERE
    }

    private fun exploring() = host.context.getSystemService(AccessibilityManager::class.java)
        ?.let { it.isEnabled && it.isTouchExplorationEnabled } == true

    /** The first element, in the scene's hit order, whose box holds the place `x`, `y` in the view's pixels. */
    private fun under(x: Float, y: Float): Int {
        val shown = scene() ?: return NOWHERE
        val scale = shown.scaleIn(host.width, host.height).toDouble()
        if (!(scale > 0.0)) return NOWHERE
        val found = shown.access.indexOfFirst { it.holds(x / scale, y / scale) }
        return if (found < 0) NOWHERE else found
    }

    override fun createAccessibilityNodeInfo(id: Int): AccessibilityNodeInfo? {
        if (id == HOST_VIEW_ID) return whole()
        val shown = scene() ?: return null
        val element = shown.access.getOrNull(id) ?: return null
        return node(id, element, shown.scaleIn(host.width, host.height))
    }

    /** The view's own node, as the view fills it (its scroll actions included), listing every element. */
    private fun whole(): AccessibilityNodeInfo {
        val info = AccessibilityNodeInfo(host)
        host.onInitializeAccessibilityNodeInfo(info)
        elements.indices.forEach { info.addChild(host, it) }
        return info
    }

    private fun node(id: Int, element: Element, scale: Float): AccessibilityNodeInfo {
        val info = AccessibilityNodeInfo(host, id)
        info.packageName = host.context.packageName
        info.className = Part.of(element).className
        info.setParent(host)
        info.contentDescription = element.label
        info.isEnabled = true
        info.isImportantForAccessibility = true
        place(info, element, scale)
        state(info, element)
        element.offered().forEach(info::addAction)
        info.isAccessibilityFocused = focused == id
        info.addAction(if (focused == id) AccessibilityAction.ACTION_CLEAR_ACCESSIBILITY_FOCUS else AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS)
        return info
    }

    /** The element's box on screen: its scene bounds times the scene's scale, from the view's corner. It is
     * shown to the user when any of it lies inside the view. */
    private fun place(info: AccessibilityNodeInfo, element: Element, scale: Float) {
        val box = Rect(pixels(element.x, scale), pixels(element.y, scale),
                       pixels(element.x + element.w, scale), pixels(element.y + element.h, scale))
        info.isVisibleToUser = Rect.intersects(box, Rect(0, 0, host.width, host.height))
        val corner = IntArray(2).also(host::getLocationOnScreen)
        box.offset(corner[0], corner[1])
        info.setBoundsInScreen(box)
    }

    private fun pixels(units: Double, scale: Float) = (units * scale).roundToInt()

    /** What the element is in beyond its name: pressable, a menu item's selection, a slider's value in its range. */
    private fun state(info: AccessibilityNodeInfo, element: Element) {
        when (Part.of(element)) {
            Part.PRESSED -> {
                info.isClickable = true
                if (element.role == Part.MENU_ITEM) info.isSelected = element.selected
            }
            Part.SLID -> info.rangeInfo = AccessibilityNodeInfo.RangeInfo(AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_FLOAT,
                element.min.toFloat(), element.max.toFloat(), element.value.toFloat())
            Part.READ -> Unit
        }
    }

    override fun performAction(id: Int, action: Int, arguments: Bundle?): Boolean {
        if (id == HOST_VIEW_ID) return host.performAccessibilityAction(action, arguments)
        val shown = scene() ?: return false
        val element = shown.access.getOrNull(id) ?: return false
        return when (action) {
            AccessibilityAction.ACTION_ACCESSIBILITY_FOCUS.id -> focus(id, element)
            AccessibilityAction.ACTION_CLEAR_ACCESSIBILITY_FOCUS.id -> blur(id, element)
            else -> act(element, shown.scaleIn(host.width, host.height), action, arguments)
        }
    }

    /** Sends what the action stands for. A scene with no scale shows nothing, so, as for a hand, nothing in it
     * can be pressed ([NATIVE-SHM-EVENT]). */
    private fun act(element: Element, scale: Float, action: Int, arguments: Bundle?): Boolean {
        if (!(scale > 0f)) return false
        val touches = element.acted(ordinal(), action, arguments) ?: return false
        touches.forEach(send)
        return true
    }

    private fun focus(id: Int, element: Element): Boolean {
        if (focused == id) return false
        focused = id
        host.invalidate()
        announce(id, element, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED)
        return true
    }

    private fun blur(id: Int, element: Element): Boolean {
        if (focused != id) return false
        focused = NOWHERE
        host.invalidate()
        announce(id, element, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED)
        return true
    }

    /** Tells the assistive services that are listening what happened to one element. */
    private fun announce(id: Int, element: Element, type: Int) {
        if (host.context.getSystemService(AccessibilityManager::class.java)?.isEnabled != true) return
        val event = AccessibilityEvent(type)
        event.setSource(host, id)
        event.packageName = host.context.packageName
        event.className = Part.of(element).className
        event.contentDescription = element.label
        host.parent?.requestSendAccessibilityEvent(host, event)
    }

    private companion object {
        /** No element: none holds accessibility focus, none is under the finger. */
        const val NOWHERE = -1
    }
}
