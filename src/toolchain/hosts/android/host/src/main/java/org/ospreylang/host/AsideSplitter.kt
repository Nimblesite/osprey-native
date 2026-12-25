package org.ospreylang.host

import android.content.Context
import android.os.Bundle
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction
import android.widget.LinearLayout
import android.widget.SeekBar
import kotlin.math.abs

// Implements [UI-COMPONENTS-SPLITTER] for the Android host: the strip between an aside and its pane. It previews
// the column's width while a finger drags it and delivers the width it lands on. It is one adjustable control in
// the semantic tree ([UI-MACHINE-A11Y], WCAG 2.1.1 and 4.1.2): it takes focus, says what it does, tells its
// least, most and present width, and an arrow key, a screen reader's or a switch's range action moves it. Every
// way of moving it delivers the same event, inside the aside's least and most.

/** What the splitter says it does. The told aside carries no label, so every aside's splitter says this. */
private const val RESIZES = "Resize side panel"

/** How far one arrow key or one range step moves the splitter, in the units a drag moves it. */
private const val STEP = 16

/** The least and most width an aside's column takes, in points. */
internal fun limits(tree: Tree): IntRange = tree.count("least")..maxOf(tree.count("most"), tree.count("least"))

/** The aside's column width in points: `moved` on from `from`, inside the frame's least and most. */
internal fun asideWidth(tree: Tree, from: Int = tree.count("width"), moved: Int = 0): Int =
    (from + moved).coerceIn(limits(tree))

/** The splitter of one aside. */
internal class AsideSplitter(context: Context) : View(context) {
    private var tree: Tree = Tree.Null
    private var column: View? = null
    private var send: (Int, Tree) -> Unit = { _, _ -> }
    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private var start = 0.0
    private var from = 0

    init {
        isFocusable = true
        contentDescription = RESIZES
    }

    /** The latest frame's aside, the column it sizes and how a control event reaches the application: what
     * every later move reads. */
    fun bind(aside: Tree, sized: View, deliver: (Int, Tree) -> Unit) {
        tree = aside
        column = sized
        send = deliver
    }

    /** The width after moving `right` to the right: a trailing aside widens as its splitter goes left. */
    private fun moved(from: Int, right: Double): Int =
        asideWidth(tree, from, (if (tree.text("side") == "trailing") -right else right).toInt())

    /** The width one step wider or narrower than the frame's. */
    private fun stepped(wider: Boolean): Int = asideWidth(tree, moved = if (wider) STEP else -STEP)

    /** Delivers `width` to the binding the latest frame issued. */
    private fun resize(width: Int): Boolean {
        send(tree.count("event"), Tree.Num(width.toDouble()))
        return true
    }

    /** One touch of the splitter: a drag previews the column's width from where the finger went down, a lift
     * delivers the width it lands on, and a touch that stayed where it went down is a click. */
    override fun onTouchEvent(motion: MotionEvent): Boolean {
        val sized = column ?: return false
        return when (motion.actionMasked) {
            MotionEvent.ACTION_DOWN -> pressed(motion)
            MotionEvent.ACTION_MOVE -> previewed(sized, moved(from, dragged(motion)))
            MotionEvent.ACTION_UP -> {
                if (abs(motion.rawX - start) <= slop) performClick()
                resize(moved(from, dragged(motion)))
            }
            else -> false
        }
    }

    /** How far right the finger is from where it went down, in points: a touch counts the screen's own pixels. */
    private fun dragged(motion: MotionEvent): Double = (motion.rawX - start) / resources.displayMetrics.density

    private fun pressed(motion: MotionEvent): Boolean {
        start = motion.rawX.toDouble()
        from = asideWidth(tree)
        return true
    }

    private fun previewed(sized: View, width: Int): Boolean {
        sized.layoutParams = LinearLayout.LayoutParams(dp(context, width.toDouble()), ViewGroup.LayoutParams.MATCH_PARENT)
        return true
    }

    /** A click on the splitter: the platform's click event and any listener; nothing is resized. */
    override fun performClick(): Boolean = super.performClick()

    /** Left and Right move the splitter one step that way, as a drag that way does. */
    override fun onKeyDown(code: Int, event: KeyEvent): Boolean = when (code) {
        KeyEvent.KEYCODE_DPAD_RIGHT -> resize(moved(asideWidth(tree), STEP.toDouble()))
        KeyEvent.KEYCODE_DPAD_LEFT -> resize(moved(asideWidth(tree), -STEP.toDouble()))
        else -> super.onKeyDown(code, event)
    }

    /** A screen reader treats the splitter as the platform's seek bar. */
    override fun getAccessibilityClassName(): CharSequence = SeekBar::class.java.name

    /** The range and the moves open from the present width: forward widens, backward narrows. */
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        val width = asideWidth(tree)
        info.rangeInfo = AccessibilityNodeInfo.RangeInfo(AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_INT,
            limits(tree).first.toFloat(), limits(tree).last.toFloat(), width.toFloat())
        info.addAction(AccessibilityAction.ACTION_SET_PROGRESS)
        if (stepped(true) > width) info.addAction(AccessibilityAction.ACTION_SCROLL_FORWARD)
        if (stepped(false) < width) info.addAction(AccessibilityAction.ACTION_SCROLL_BACKWARD)
    }

    /** A range action delivers the width it asks for; a set that names no width is refused. */
    override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean = when (action) {
        AccessibilityAction.ACTION_SCROLL_FORWARD.id -> resize(stepped(true))
        AccessibilityAction.ACTION_SCROLL_BACKWARD.id -> resize(stepped(false))
        AccessibilityAction.ACTION_SET_PROGRESS.id -> set(arguments)
        else -> super.performAccessibilityAction(action, arguments)
    }

    private fun set(arguments: Bundle?): Boolean {
        val asked = arguments?.takeIf { it.containsKey(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE) }
            ?.getFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE) ?: return false
        return resize(asideWidth(tree, asked.toInt()))
    }
}
