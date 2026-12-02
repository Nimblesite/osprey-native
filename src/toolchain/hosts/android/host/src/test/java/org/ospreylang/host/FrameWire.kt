package org.ospreylang.host

import java.io.ByteArrayOutputStream
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** A frame written the way an application's runtime writes one ([NATIVE-SHM-LAYOUT]): view rows, scene rows,
 * asks and one text run, little-endian at the offsets the bridge ABI spells, read back through the host's own
 * checks. The suites write frames no example application tells, and frames the checks must refuse. */
class FrameWire {
    private val views = ByteArrayOutputStream()
    private val shapes = ByteArrayOutputStream()
    private val asks = ByteArrayOutputStream()
    private val text = ByteArrayOutputStream()
    private var rows = 0

    /** `words` appended to the text run; its offset and length. */
    fun words(words: String): Pair<Long, Long> = bytes(words.toByteArray(Charsets.UTF_8))

    /** Raw bytes appended to the text run, UTF-8 or not; their offset and length. */
    fun bytes(raw: ByteArray): Pair<Long, Long> {
        val at = text.size().toLong()
        text.write(raw)
        return at to raw.size.toLong()
    }

    /** One view row; its index. */
    fun row(kind: Long, parent: Long = -1, action: Long = -1, words: String = "", hint: String = "",
            ink: Long = 0, fill: Long = 0, size: Double = 0.0, padding: Double = 0.0, spacing: Double = 0.0,
            radius: Double = 0.0, weight: Long = 400, width: Double = 0.0, height: Double = 0.0, grow: Double = 0.0,
            flags: Long = 0, border: Long = 0, range: Pair<Long, Long>? = null): Int {
        val (at, length) = range ?: words(words)
        val (hintAt, hintLength) = words(hint)
        put(views, 152) {
            it.putLong(kind).putLong(parent).putLong(action).putLong(at).putLong(length).putLong(ink).putLong(fill)
                .putDouble(size).putDouble(padding).putDouble(spacing).putDouble(radius).putLong(weight)
                .putDouble(width).putDouble(height).putDouble(grow).putLong(flags).putLong(border)
                .putLong(hintAt).putLong(hintLength)
        }
        return rows++
    }

    fun row(kind: Kind, parent: Int = -1, action: Long = -1, words: String = "", hint: String = "", ink: Long = 0,
            fill: Long = 0, size: Double = 0.0, padding: Double = 0.0, spacing: Double = 0.0, radius: Double = 0.0,
            weight: Long = 400, width: Double = 0.0, height: Double = 0.0, grow: Double = 0.0, flags: Long = 0,
            border: Long = 0): Int =
        row(kind.row, parent.toLong(), action, words, hint, ink, fill, size, padding, spacing, radius, weight, width, height,
            grow, flags, border)

    /** A told region ([NATIVE-SHM-NODES]): its key and its component tree, as records, lists and typed fields. */
    fun region(key: String, node: Tree) {
        val region = row(Kind.RECORD.row, hint = "region", weight = 0)
        told(region, "key", Tree.Str(key))
        told(region, "node", node)
    }

    /** The application's theme record. */
    fun theme(theme: Tree) = told(-1, "theme", theme)

    /** One told value named `name` under row `parent`; a field's weight says which type it is. */
    fun told(parent: Int, name: String, value: Tree) {
        val under = parent.toLong()
        when (value) {
            is Tree.Str -> row(Kind.FIELD.row, under, words = value.value, hint = name, weight = 0)
            is Tree.Bit -> row(Kind.FIELD.row, under, hint = name, weight = 3, ink = if (value.value) 1 else 0)
            is Tree.Num -> if (value.value >= 0) row(Kind.FIELD.row, under, hint = name, weight = 2, size = value.value)
                else row(Kind.FIELD.row, under, hint = name, weight = 4, size = -value.value)
            is Tree.Arr -> {
                val list = row(Kind.LIST.row, under, hint = name, weight = 0)
                value.items.forEach { told(list, "", it) }
            }
            is Tree.Obj -> {
                val record = row(Kind.RECORD.row, under, hint = name, weight = 0)
                value.members.forEach { (member, inner) -> told(record, member, inner) }
            }
            Tree.Null -> Unit
        }
    }

    /** One scene row: its code, index, five values, colour, depth and words. */
    fun shape(code: Long, index: Long = 0, values: List<Double> = listOf(0.0, 0.0, 0.0, 0.0, 0.0), colour: Long = 0,
              depth: Long = 0, words: String = "") {
        val (at, length) = words(words)
        put(shapes, 88) { buffer ->
            buffer.putLong(code).putLong(index)
            values.forEach { buffer.putDouble(it) }
            buffer.putLong(colour).putLong(depth).putLong(at).putLong(length)
        }
    }

    /** One ask row: field 0 starts an ask with its code and ticket, a later field is one of its arguments. */
    fun ask(field: Long, number: Long, words: String = "") {
        val (at, length) = words(words)
        put(asks, 32) { it.putLong(field).putLong(number).putLong(at).putLong(length) }
    }

    /** A view run cut short of a whole row. */
    fun torn() = views.write(ByteArray(8))

    /** The frame, through the host's checks: what it shows, or the refusal it throws. */
    fun read(): Shown = Rows.read(buffer(shapes), buffer(views), buffer(text), buffer(asks))

    private fun put(into: ByteArrayOutputStream, stride: Int, fill: (ByteBuffer) -> Unit) {
        val row = ByteBuffer.allocate(stride).order(ByteOrder.LITTLE_ENDIAN)
        fill(row)
        into.write(row.array())
    }

    private fun buffer(from: ByteArrayOutputStream): ByteBuffer = ByteBuffer.wrap(from.toByteArray()).order(ByteOrder.LITTLE_ENDIAN)
}
