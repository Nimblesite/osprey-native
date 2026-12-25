package org.ospreylang.host

import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction

// Implements the assistive side of [UI-SCENE-SCROLL] (WCAG 2.1.1 and 4.1.2): a screen reader, switch access or
// voice control scrolls a scrolling scene with the platform's own scroll actions. Each action is the page key it
// stands for, so it sends that key's scroll and the application cannot tell the two apart ([UI-MACHINE-A11Y]).

/** One page key over a scrolling scene: Page Down (`down`) or Page Up, across instead when Shift is held. */
internal data class PageKey(val down: Boolean, val across: Boolean) {
    /** The scroll this key makes over the scene numbered `ordinal`, `wide` by `tall` scene units. */
    fun over(ordinal: Long, wide: Double, tall: Double) = Touch.paged(ordinal, wide, tall, down, across)
}

/** The scroll actions a scrolling scene offers, each with the page key it stands for. */
internal object ScrollActions {
    private val pageDown = PageKey(down = true, across = false)
    private val pageUp = PageKey(down = false, across = false)
    private val pageRight = PageKey(down = true, across = true)
    private val pageLeft = PageKey(down = false, across = true)

    /** Forward and backward follow the reading order of a page: down and up. */
    private val keys = listOf(
        AccessibilityAction.ACTION_SCROLL_FORWARD to pageDown,
        AccessibilityAction.ACTION_SCROLL_BACKWARD to pageUp,
        AccessibilityAction.ACTION_SCROLL_DOWN to pageDown,
        AccessibilityAction.ACTION_SCROLL_UP to pageUp,
        AccessibilityAction.ACTION_SCROLL_RIGHT to pageRight,
        AccessibilityAction.ACTION_SCROLL_LEFT to pageLeft,
        AccessibilityAction.ACTION_PAGE_DOWN to pageDown,
        AccessibilityAction.ACTION_PAGE_UP to pageUp,
        AccessibilityAction.ACTION_PAGE_RIGHT to pageRight,
        AccessibilityAction.ACTION_PAGE_LEFT to pageLeft,
    )

    /** Every action a scrolling scene lists in its node, in the order it lists them. */
    val offered: List<AccessibilityAction> = keys.map { it.first }

    /** The page key the action numbered `action` stands for; null when it is no scroll. */
    fun key(action: Int): PageKey? = keys.firstOrNull { it.first.id == action }?.second
}
