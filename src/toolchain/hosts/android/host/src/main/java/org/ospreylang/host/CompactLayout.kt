package org.ospreylang.host

import android.content.Context
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView

// Collapses multi-pane split and aside containers to one navigable pane on compact phone widths
// (< 600 dp), matching the SwiftUI host's CompactLayout ([NATIVE-HOSTS-MOBILE]).

object CompactLayout {
    const val THRESHOLD_DP: Int = 600

    /** Compact width test override; null follows the context's configuration screenWidthDp. */
    @Volatile
    var compactOverride: Boolean? = null

    /** State held in a compact split's tag across frames. */
    internal class SplitState(var selected: Int = 0)

    /** State held in a compact aside's tag across frames. */
    internal class AsideState(var showingAside: Boolean = false)

    /** True when the host should collapse multi-pane containers to one navigable pane. */
    fun isCompact(context: Context, override: Boolean? = compactOverride): Boolean =
        override ?: (context.resources.configuration.screenWidthDp in 1 until THRESHOLD_DP)

    /** Clamps `index` to `[0, count - 1]`, or `0` when `count <= 0`. */
    fun clampedIndex(index: Int, count: Int): Int =
        if (count <= 0) 0 else index.coerceIn(0, count - 1)

    /** Human-readable label for pane `index`, matching SwiftUI's `CompactLayout.paneTitle`. */
    fun paneTitle(node: Tree, index: Int): String {
        val title = node.text("title")
        if (title.isNotEmpty()) return title
        return when (index) {
            0 -> "Sidebar"
            1 -> "Detail"
            else -> "Pane ${index + 1}"
        }
    }

    /** Renders a multi-pane split as a top pane selector bar above the active pane. */
    internal fun split(renderer: ToldRenderer, box: LinearLayout, panes: List<Tree>, path: String,
                       theme: ThemeResolver, inherited: Inherited) {
        val state = ensureSplitContainer(box)
        state.selected = clampedIndex(state.selected, panes.size)
        val strip = box.getChildAt(0) as LinearLayout
        populateSplitBar(strip, panes, state.selected, theme) { index ->
            state.selected = index
            split(renderer, box, panes, path, theme, inherited)
        }
        val active = state.selected
        RenderPages.place(renderer, box.getChildAt(1) as FrameLayout, panes[active], "$path/$active", theme, inherited)
    }

    /** Renders an aside as a toggle bar ("Show Aside" / "Back to Pane") above the active column. */
    internal fun aside(renderer: ToldRenderer, box: LinearLayout, tree: Tree, path: String,
                       theme: ThemeResolver, inherited: Inherited) {
        val state = ensureAsideContainer(box)
        val strip = box.getChildAt(0) as LinearLayout
        val toggle = ensureToggleButton(strip)
        val label = if (state.showingAside) "Back to Pane" else "Show Aside"
        styleNavItem(toggle, label, active = true, theme = theme)
        toggle.setOnClickListener {
            state.showingAside = !state.showingAside
            aside(renderer, box, tree, path, theme, inherited)
        }
        val key = if (state.showingAside) "aside" else "pane"
        RenderPages.place(renderer, box.getChildAt(1) as FrameLayout, tree[key] ?: Tree.Null, "$path/$key", theme, inherited)
    }

    private fun ensureSplitContainer(box: LinearLayout): SplitState {
        val existing = box.tag as? SplitState
        if (existing != null && box.childCount == 2) return existing
        val state = existing ?: SplitState()
        resetVertical(box, state)
        return state
    }

    private fun ensureAsideContainer(box: LinearLayout): AsideState {
        val existing = box.tag as? AsideState
        if (existing != null && box.childCount == 2) return existing
        val state = existing ?: AsideState()
        resetVertical(box, state)
        return state
    }

    private fun resetVertical(box: LinearLayout, tag: Any) {
        box.removeAllViews()
        box.orientation = LinearLayout.VERTICAL
        box.tag = tag
        box.addView(LinearLayout(box.context).apply { orientation = LinearLayout.HORIZONTAL },
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        box.addView(FrameLayout(box.context),
            LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
    }

    private fun populateSplitBar(strip: LinearLayout, panes: List<Tree>, active: Int,
                                 theme: ThemeResolver, onPick: (Int) -> Unit) {
        while (strip.childCount > panes.size) strip.removeViewAt(strip.childCount - 1)
        panes.forEachIndexed { index, pane ->
            val item = (strip.getChildAt(index) as? TextView) ?: TextView(strip.context).also {
                strip.addView(it, LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            }
            item.tag = "split-pane-$index"
            styleNavItem(item, paneTitle(pane, index), active = index == active, theme = theme)
            item.setOnClickListener { onPick(index) }
        }
    }

    private fun ensureToggleButton(strip: LinearLayout): TextView {
        val existing = strip.getChildAt(0) as? TextView
        if (existing != null) return existing
        return TextView(strip.context).also {
            it.tag = "aside-compact-toggle"
            strip.addView(it, LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
    }

    private fun styleNavItem(view: TextView, label: String, active: Boolean, theme: ThemeResolver) {
        view.text = label
        view.textSize = Type.sp("body", Inherited())
        view.setTypeface(Type.face(Inherited(), if (active) "headline" else "body"))
        view.setTextColor(if (active) theme.accent() else theme.text())
        view.setPadding(dp(view.context, 12.0), dp(view.context, 8.0), dp(view.context, 12.0), dp(view.context, 8.0))
    }
}
