package org.ospreylang.host

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.DashPathEffect
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Shader
import android.os.Bundle
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import android.widget.FrameLayout
import kotlin.math.abs
import kotlin.math.pow

// Implements [NATIVE-SHM-SCENE] for the Android host: the scene a canvas row
// claims, drawn with the platform's own canvas, and its pointer, key and
// measure events delivered as typed calls that name the canvas by its ordinal.
// A zoom of 0 fits the scene to its region whole.

/** Draws the scene `row` names into `box`, building its canvas the first time. */
internal fun showScene(box: FrameLayout, store: Store, row: Int, ordinal: Long, scrolls: Boolean = false) {
    if (box.childCount == 0) box.addView(SceneView(box.context))
    val scene = box.getChildAt(0) as SceneView
    scene.bind(store, row, ordinal, scrolls)
    scene.refresh()
}

/** Bound to its store on every frame, before it draws, so each draw and event reads the current row. */
private class SceneView(context: Context) : View(context) {
    private lateinit var store: Store
    private var row = 0
    private var ordinal = -1L
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val stroke = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private var scale = 1.0f
    private var sentWidth = 0.0
    private var sentHeight = 0.0

    private var scrolls = false

    /** The scene's accessible elements as virtual nodes ([UI-MACHINE-A11Y]); a canvas not yet bound has none. */
    private val nodes = SceneNodes(this, { if (::store.isInitialized) store.scene(row) else null }, { ordinal }) { store.send(it) }

    // A key reaches only the view that holds focus: a keyboard moves focus to the scene, and a press on it leaves
    // focus there, so its keys and page keys arrive (WCAG 2.1.1, [UI-SCENE-SCROLL]).
    init {
        isFocusable = true
        isFocusableInTouchMode = true
    }

    /** `scrolls` when the scene takes the wheel, the page keys and the assistive scroll actions
     * ([UI-SCENE-SCROLL]). A scene that scrolls is always shown to assistive services, which otherwise skip a
     * view with no words of its own and would never be offered its scroll. */
    fun bind(store: Store, row: Int, ordinal: Long, scrolls: Boolean) {
        this.store = store
        this.row = row
        this.ordinal = ordinal
        this.scrolls = scrolls
        importantForAccessibility = if (scrolls) IMPORTANT_FOR_ACCESSIBILITY_YES else IMPORTANT_FOR_ACCESSIBILITY_AUTO
    }

    /** Reads the scene the frame gave this canvas and draws it again. */
    fun refresh() {
        invalidate()
        nodes.refreshed()
    }

    /** A scene with elements shows each to assistive services; one with none stays one plain view. */
    override fun getAccessibilityNodeProvider(): AccessibilityNodeProvider? = nodes.takeIf { it.any }

    /** Someone exploring by touch hears the element under the finger; any other hover is the platform's. */
    override fun dispatchHoverEvent(event: MotionEvent): Boolean =
        nodes.hovered(event.x, event.y, event.actionMasked == MotionEvent.ACTION_HOVER_EXIT) || super.dispatchHoverEvent(event)

    /** Window pixels in scene units. Null while the scene has no scale (it is zoomed out to nothing) and for a
     * place a device reports as no number: neither is a place in the scene, and a division by nought or a value
     * that is not finite must never reach the application ([NATIVE-SHM-EVENT]). */
    private fun units(pixels: Float): Double? = if (scale > 0f && pixels.isFinite()) pixels / scale.toDouble() else null

    override fun onSizeChanged(width: Int, height: Int, was: Int, were: Int) {
        if (!isShown || (abs(width - sentWidth) < 1.0 && abs(height - sentHeight) < 1.0)) return
        val wide = units(width.toFloat()) ?: return
        val tall = units(height.toFloat()) ?: return
        sentWidth = width.toDouble()
        sentHeight = height.toDouble()
        store.send(Touch.viewed(ordinal, wide, tall))
    }

    override fun onDraw(canvas: Canvas) {
        val scene = store.scene(row) ?: return
        scale = scene.scaleIn(width, height)
        canvas.save()
        canvas.scale(scale, scale)
        scene.shapes.forEach { draw(canvas, it, scene) }
        canvas.restore()
    }

    private fun draw(canvas: Canvas, shape: Shape, scene: Scene) {
        when (shape) {
            is Shape.Rect -> {
                fill.color = argb(shape.colour)
                placed(canvas, shape.x, shape.y, shape.w, shape.h, shape.angle) { canvas.drawRect(it, fill) }
            }
            is Shape.Disc -> {
                fill.color = argb(shape.colour)
                canvas.drawCircle(shape.x.toFloat(), shape.y.toFloat(), shape.radius.toFloat(), fill)
            }
            is Shape.Strip -> strip(canvas, shape)
            is Shape.Glyphs -> glyphs(canvas, shape.text, shape.x, shape.y, shape.size, shape.colour, 0)
            is Shape.Lettering -> glyphs(canvas, shape.text, shape.x, shape.y, shape.size, shape.colour, shape.anchor)
            is Shape.Sprite -> sprite(canvas, shape, scene)
            is Shape.Path -> path(canvas, shape)
        }
    }

    private fun strip(canvas: Canvas, shape: Shape.Strip) {
        stroke.color = argb(shape.colour)
        stroke.strokeWidth = shape.stroke.toFloat()
        val walked = Path()
        shape.points.firstOrNull()?.let { walked.moveTo(it.first.toFloat(), it.second.toFloat()) }
        shape.points.drop(1).forEach { walked.lineTo(it.first.toFloat(), it.second.toFloat()) }
        canvas.drawPath(walked, stroke)
    }

    private fun glyphs(canvas: Canvas, text: String, x: Double, y: Double, size: Double, colour: Long, anchor: Long) {
        if (text.isEmpty()) return
        fill.color = argb(colour)
        fill.textSize = size.toFloat()
        val at = x.toFloat() - when (anchor) {
            1L -> fill.measureText(text) / 2
            2L -> fill.measureText(text)
            else -> 0f
        }
        canvas.drawText(text, at, y.toFloat(), fill)
    }

    /** Draws in a box given as the scene gives it: by its centre, turned about it by `angle` radians. */
    private fun placed(canvas: Canvas, x: Double, y: Double, w: Double, h: Double, angle: Double, draw: (RectF) -> Unit) {
        canvas.save()
        canvas.translate(x.toFloat(), y.toFloat())
        canvas.rotate(Math.toDegrees(angle).toFloat())
        draw(RectF((-w / 2).toFloat(), (-h / 2).toFloat(), (w / 2).toFloat(), (h / 2).toFloat()))
        canvas.restore()
    }

    /** A picture at its tint's opacity. One that is not there is a plain quad; one still being read is drawn when it lands. */
    private fun sprite(canvas: Canvas, shape: Shape.Sprite, scene: Scene) {
        val source = scene.atlas.getOrNull(shape.atlas)
        val read = source?.let { Sprites.read(it) { postInvalidate() } ?: return }
        val picture = read?.bitmap
        if (read != null && picture == null) store.diagnoseOnce("no picture at $source")
        fill.color = argb(if (picture == null) plainQuad(shape) else shape.tint)
        placed(canvas, shape.x, shape.y, shape.w, shape.h, shape.angle) {
            if (picture == null) canvas.drawRect(it, fill) else canvas.drawBitmap(picture, null, it, fill)
        }
    }

    private fun path(canvas: Canvas, shape: Shape.Path) {
        val walked = walked(shape)
        val paint = paint(shape)
        when (val outline = shape.outline) {
            is Outline.Fill -> canvas.drawPath(walked, paint.apply { style = Paint.Style.FILL })
            is Outline.Stroke -> canvas.drawPath(walked, paint.apply {
                style = Paint.Style.STROKE
                strokeWidth = outline.width.toFloat()
                strokeJoin = if (outline.bevel) Paint.Join.ROUND else Paint.Join.MITER
                if (outline.dashes.isNotEmpty()) pathEffect = DashPathEffect(outline.dashes.map { it.toFloat() }.toFloatArray(), 0f)
            })
        }
    }

    /** One path's steps, in scene units, with its move-to origin applied.
     * The platform's path has no SVG arc, so an arc step lands as cubics. */
    private fun walked(shape: Shape.Path): Path {
        val path = Path()
        var x = shape.moved?.first?.toFloat() ?: 0f
        var y = shape.moved?.second?.toFloat() ?: 0f
        for (step in shape.steps) {
            addStep(path, x, y, step)
            x = lastX(step, x)
            y = lastY(step, y)
        }
        return path
    }

    private fun addStep(path: Path, x: Float, y: Float, step: Step) {
        when (step) {
            is Step.Move -> path.moveTo(step.x.toFloat(), step.y.toFloat())
            is Step.Line -> path.lineTo(step.x.toFloat(), step.y.toFloat())
            is Step.Curve -> path.quadTo(step.cx.toFloat(), step.cy.toFloat(), step.x.toFloat(), step.y.toFloat())
            is Step.Cubic -> path.cubicTo(step.x1.toFloat(), step.y1.toFloat(), step.x2.toFloat(),
                                          step.y2.toFloat(), step.x.toFloat(), step.y.toFloat())
            is Step.Arc -> arc(path, x, y, step)
            is Step.Polygon -> step.points.forEachIndexed { index, point ->
                if (index == 0) path.moveTo(point.first.toFloat(), point.second.toFloat())
                else path.lineTo(point.first.toFloat(), point.second.toFloat())
            }
            is Step.Close -> path.close()
        }
    }

    private fun lastX(step: Step, was: Float) = when (step) {
        is Step.Move -> step.x.toFloat(); is Step.Line -> step.x.toFloat(); is Step.Curve -> step.x.toFloat()
        is Step.Cubic -> step.x.toFloat(); is Step.Arc -> step.x.toFloat(); is Step.Close -> was
        is Step.Polygon -> step.points.lastOrNull()?.first?.toFloat() ?: was
    }

    private fun lastY(step: Step, was: Float) = when (step) {
        is Step.Move -> step.y.toFloat(); is Step.Line -> step.y.toFloat(); is Step.Curve -> step.y.toFloat()
        is Step.Cubic -> step.y.toFloat(); is Step.Arc -> step.y.toFloat(); is Step.Close -> was
        is Step.Polygon -> step.points.lastOrNull()?.second?.toFloat() ?: was
    }

    /** One SVG arc, in at most quarter-turn cubic pieces. */
    private fun arc(path: Path, x0: Float, y0: Float, step: Step.Arc) {
        val x2 = step.x.toFloat()
        val y2 = step.y.toFloat()
        var rx = kotlin.math.abs(step.rx.toFloat())
        var ry = kotlin.math.abs(step.ry.toFloat())
        if (rx == 0f || ry == 0f || (x0 == x2 && y0 == y2)) {
            path.lineTo(x2, y2)
            return
        }
        val phi = Math.toRadians(step.rotation)
        val cosPhi = kotlin.math.cos(phi).toFloat()
        val sinPhi = kotlin.math.sin(phi).toFloat()
        val turned = turnedHalf(x0, y0, x2, y2, cosPhi, sinPhi)
        val grown = stretchOf(turned, rx, ry)
        rx *= grown
        ry *= grown
        val centre = centreOf(x0, y0, x2, y2, rx, ry, cosPhi, sinPhi, step, turned.first, turned.second)
        sweepOf(path, x0, y0, x2, y2, centre, rx, ry, cosPhi, sinPhi, step)
    }

    /** The endpoints' half-displacement, rotated out of the arc's own frame. */
    private fun turnedHalf(x0: Float, y0: Float, x2: Float, y2: Float,
                           cosPhi: Float, sinPhi: Float): Pair<Float, Float> {
        val halfX = (x0 - x2) / 2
        val halfY = (y0 - y2) / 2
        return (cosPhi * halfX + sinPhi * halfY) to (-sinPhi * halfX + cosPhi * halfY)
    }

    /** The radii grow to reach endpoints their original size cannot. */
    private fun stretchOf(turned: Pair<Float, Float>, rx: Float, ry: Float): Float {
        val stretch = (turned.first / rx).toDouble().pow(2) + (turned.second / ry).toDouble().pow(2)
        return if (stretch > 1.0) kotlin.math.sqrt(stretch).toFloat() else 1f
    }

    /** The arc's centre, from the endpoint-to-centre conversion. */
    private fun centreOf(x0: Float, y0: Float, x2: Float, y2: Float, rx: Float, ry: Float,
                         cosPhi: Float, sinPhi: Float, step: Step.Arc, x1: Float, y1: Float): Pair<Float, Float> {
        val numerator = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1
        val denominator = rx * rx * y1 * y1 + ry * ry * x1 * x1
        val sign = if (step.large != step.sweep) 1f else -1f
        val held = if (denominator == 0f) 0f else numerator / denominator
        val multiple = sign * kotlin.math.sqrt(kotlin.math.max(0f, held))
        val cx = multiple * rx * y1 / ry
        val cy = -multiple * ry * x1 / rx
        return (cosPhi * cx - sinPhi * cy + (x0 + x2) / 2) to (sinPhi * cx + cosPhi * cy + (y0 + y2) / 2)
    }

    private fun sweepOf(path: Path, x0: Float, y0: Float, x2: Float, y2: Float,
                        centre: Pair<Float, Float>, rx: Float, ry: Float,
                        cosPhi: Float, sinPhi: Float, step: Step.Arc) {
        val ux = (x0 - centre.first) / rx
        val uy = (y0 - centre.second) / ry
        val vx = (x2 - centre.first) / rx
        val vy = (y2 - centre.second) / ry
        var theta = turning(1f, 0f, ux, uy)
        var delta = turning(ux, uy, -vx, -vy)
        val tau = 2.0 * Math.PI
        if (!step.sweep && delta > 0) delta -= tau
        if (step.sweep && delta < 0) delta += tau
        val pieces = kotlin.math.ceil(kotlin.math.abs(delta) / (Math.PI / 2)).toInt().coerceAtLeast(1)
        for (piece in 0 until pieces) {
            val from = theta + delta * piece / pieces
            val to = theta + delta * (piece + 1) / pieces
            cubic(path, centre, rx, ry, cosPhi, sinPhi, from, to)
        }
    }

    /** The signed angle from one unit vector to another. */
    private fun turning(ux: Double, uy: Double, vx: Double, vy: Double): Double {
        val dot = ux * vx + uy * vy
        val length = kotlin.math.sqrt(ux * ux + uy * uy) * kotlin.math.sqrt(vx * vx + vy * vy)
        val angle = kotlin.math.acos((dot / length).coerceIn(-1.0, 1.0))
        return if (ux * vy - uy * vx < 0) -angle else angle
    }

    private fun turning(ux: Float, uy: Float, vx: Float, vy: Float) =
        turning(ux.toDouble(), uy.toDouble(), vx.toDouble(), vy.toDouble())

    /** One cubic piece of the arc, between `from` and `to`. */
    private fun cubic(path: Path, centre: Pair<Float, Float>, rx: Float, ry: Float,
                      cosPhi: Float, sinPhi: Float, from: Double, to: Double) {
        val alpha = 4.0 / 3.0 * kotlin.math.tan((to - from) / 4)
        val at = pointAt(centre, rx, ry, cosPhi, sinPhi, from)
        val near = pointAt(centre, rx, ry, cosPhi, sinPhi, to)
        val slopeAt = slopeAt(rx, ry, cosPhi, sinPhi, from)
        val slopeNear = slopeAt(rx, ry, cosPhi, sinPhi, to)
        path.cubicTo(
            (at.first + alpha * slopeAt.first).toFloat(), (at.second + alpha * slopeAt.second).toFloat(),
            (near.first - alpha * slopeNear.first).toFloat(), (near.second - alpha * slopeNear.second).toFloat(),
            near.first.toFloat(), near.second.toFloat())
    }

    private fun pointAt(centre: Pair<Float, Float>, rx: Float, ry: Float, cosPhi: Float,
                        sinPhi: Float, angle: Double): Pair<Double, Double> {
        val x = rx * kotlin.math.cos(angle)
        val y = ry * kotlin.math.sin(angle)
        return ((cosPhi * x - sinPhi * y) + centre.first) to
            ((sinPhi * x + cosPhi * y) + centre.second)
    }

    private fun slopeAt(rx: Float, ry: Float, cosPhi: Float, sinPhi: Float, angle: Double): Pair<Double, Double> {
        val x = -rx * kotlin.math.sin(angle)
        val y = ry * kotlin.math.cos(angle)
        return (cosPhi * x - sinPhi * y) to (sinPhi * x + cosPhi * y)
    }

    /** A path's paint: solid tint or a two-stop linear gradient. */
    private fun paint(shape: Shape.Path): android.graphics.Paint {
        val paint = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG)
        when (val painted = shape.paint) {
            is PaintStyle.Solid -> paint.color = tint(painted.tint)
            is PaintStyle.Linear -> paint.shader = gradient(painted)
        }
        return paint
    }

    private fun gradient(painted: PaintStyle.Linear): Shader {
        val radians = Math.toRadians(painted.angle)
        val dx = kotlin.math.cos(radians).toFloat() * 512f
        val dy = kotlin.math.sin(radians).toFloat() * 512f
        return LinearGradient(256f - dx, 256f - dy, 256f + dx, 256f + dy,
                              tint(painted.from), tint(painted.to), Shader.TileMode.CLAMP)
    }

    private fun tint(value: Tint): Int = when (value) {
        is Tint.Rgb -> Color.argb((value.a * 255).toInt().coerceIn(0, 255), (value.r * 255).toInt().coerceIn(0, 255),
                                  (value.g * 255).toInt().coerceIn(0, 255), (value.b * 255).toInt().coerceIn(0, 255))
        is Tint.Hsl -> {
            val hue = (value.h * 360).toFloat()
            val sat = value.s.toFloat().coerceIn(0f, 1f)
            val light = value.l.toFloat().coerceIn(0f, 1f)
            android.graphics.Color.HSVToColor((value.a * 255).toInt().coerceIn(0, 255), floatArrayOf(hue, sat, light))
        }
    }

    /** A packed `0xRRGGBBAA` colour. */
    private fun argb(packed: Long): Int =
        Color.argb((packed and 0xFF).toInt(), ((packed shr 24) and 0xFF).toInt(),
                   ((packed shr 16) and 0xFF).toInt(), ((packed shr 8) and 0xFF).toInt())

    override fun onTouchEvent(motion: MotionEvent): Boolean {
        val x = units(motion.x) ?: return false
        val y = units(motion.y) ?: return false
        if (motion.actionMasked == MotionEvent.ACTION_DOWN) requestFocus()
        when (motion.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_MOVE ->
                store.send(Touch.pointer(ordinal, x, y, true, false))
            MotionEvent.ACTION_UP -> {
                store.send(Touch.pointer(ordinal, x, y, false, false))
                performClick()
            }
            else -> return false
        }
        return true
    }

    /** A release is the canvas's click, so accessibility services that click it reach the same path. */
    override fun performClick(): Boolean = super.performClick()

    /** A mouse wheel or a trackpad over a scrolling scene: the application hears it and the page stays put. A scene
     * that never asked lets the page scroll, and so does a turn or a place that is no number: a device or an
     * injected event can report one, and it is no scroll ([UI-SCENE-SCROLL] takes numbers only). */
    override fun onGenericMotionEvent(motion: MotionEvent): Boolean {
        val right = motion.getAxisValue(MotionEvent.AXIS_HSCROLL)
        val away = motion.getAxisValue(MotionEvent.AXIS_VSCROLL)
        val numbers = listOf(motion.x, motion.y, right, away).all { it.isFinite() }
        if (!scrolls || !(scale > 0f) || !numbers || motion.actionMasked != MotionEvent.ACTION_SCROLL) return super.onGenericMotionEvent(motion)
        val line = Touch.WHEEL_LINE * resources.displayMetrics.density
        store.send(Touch.wheeled(ordinal, motion.x.toDouble(), motion.y.toDouble(), right.toDouble(), away.toDouble(), line,
                                 scale.toDouble(), motion.metaState and KeyEvent.META_SHIFT_ON != 0))
        return true
    }

    /** Page Down or Page Up on a scrolling scene, as the scroll it makes; null for any other key or scene. */
    private fun paged(code: Int, event: KeyEvent): Touch? {
        val down = when (code) {
            KeyEvent.KEYCODE_PAGE_DOWN -> true
            KeyEvent.KEYCODE_PAGE_UP -> false
            else -> return null
        }
        return paged(PageKey(down, event.isShiftPressed))
    }

    /** One page key's scroll over this scene, a whole view from its centre; null for a scene that does not scroll. */
    private fun paged(key: PageKey): Touch? {
        if (!scrolls) return null
        return key.over(ordinal, units(width.toFloat()) ?: return null, units(height.toFloat()) ?: return null)
    }

    /** A scrolling scene tells assistive services that it scrolls and which scroll actions it takes (WCAG 4.1.2);
     * a scene that never asked offers none. */
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        if (!scrolls) return
        info.isScrollable = true
        ScrollActions.offered.forEach(info::addAction)
    }

    /** A scroll action a screen reader, switch access or voice control performs sends the scroll of the page key
     * it stands for ([UI-SCENE-SCROLL]). Any other action, and any action on a plain scene, is the platform's. */
    override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean {
        val scroll = ScrollActions.key(action)?.let(::paged) ?: return super.performAccessibilityAction(action, arguments)
        store.send(scroll)
        return true
    }

    /** A key that stays the platform's: Tab, which moves focus on so the scene is no keyboard trap (WCAG 2.1.2),
     * and the system's own keys, such as Back, Home and the volume keys. */
    private fun platforms(code: Int, event: KeyEvent) = code == KeyEvent.KEYCODE_TAB || event.isSystem

    override fun onKeyDown(code: Int, event: KeyEvent): Boolean {
        if (platforms(code, event)) return super.onKeyDown(code, event)
        paged(code, event)?.let { store.send(it); return true }
        store.send(Touch.key(ordinal, keyName(code, event), true))
        return true
    }

    override fun onKeyUp(code: Int, event: KeyEvent): Boolean {
        if (platforms(code, event)) return super.onKeyUp(code, event)
        if (paged(code, event) != null) return true
        store.send(Touch.key(ordinal, keyName(code, event), false))
        return true
    }

    /** The letter a key prints, or the key's own name for one that prints nothing: Android reports that as the
     * NUL character, which no text may carry to the application. */
    private fun keyName(code: Int, event: KeyEvent) =
        event.displayLabel.takeIf { it != NO_LABEL }?.toString() ?: keyCodeName(code)

    private fun keyCodeName(code: Int) = KeyEvent.keyCodeToString(code).removePrefix("KEYCODE_").lowercase()
}

/** What `KeyEvent.displayLabel` gives for a key that prints nothing. */
private const val NO_LABEL = '\u0000'

/** The colour of a sprite with no picture: its tint, or, for a tint of opaque white, one that tells atlas indexes apart. */
internal fun plainQuad(shape: Shape.Sprite): Long =
    if (shape.tint != 0xFFFF_FFFFL) shape.tint else when (shape.atlas) {
        0 -> 0x87CE_EBFFL
        1 -> 0xFFA5_00FFL
        2 -> 0x55AA_55FFL
        else -> 0x8888_88FFL
    }

/** Atlas images by source, decoded once off the main thread: the canvas that asked draws again when the picture lands. */
private object Sprites {
    /** A file that has been read; `bitmap` is null when it holds no picture. */
    class Read(val bitmap: Bitmap?)
    private val pending = Read(null)
    private val reads = java.util.concurrent.ConcurrentHashMap<String, Read>()

    /** What `source` holds, or null while it is being read. */
    fun read(source: String, landed: () -> Unit): Read? {
        val held = reads.putIfAbsent(source, pending)
        if (held == null) Thread {
            reads[source] = Read(decoded(source))
            landed()
        }.start()
        return held?.takeIf { it !== pending }
    }

    private fun decoded(source: String): Bitmap? = try {
        java.io.File(source).inputStream().use { BitmapFactory.decodeStream(it) }
    } catch (_: java.io.IOException) {
        null
    }
}
