package org.ospreylang.host

// Implements [NATIVE-SHM-EVENT]: one host event is one typed call — a kind,
// the control it names, two texts, two numbers and two flags. Nothing is
// encoded; what a control means is the application's, through the binding its
// number names.

data class Touch(val kind: Long, val ordinal: Long = 0, val words: String = "",
                 val detail: String = "", val x: Double = 0.0, val y: Double = 0.0,
                 val down: Boolean = false, val shift: Boolean = false) {
    companion object {
        /** The event kinds the application's ui::Hosting declares. */
        const val CONTROL: Long = 0
        const val KEY: Long = 1
        const val POINTER: Long = 2
        const val VIEWED: Long = 3
        const val POINT: Long = 4
        const val STROKE: Long = 5
        const val ENCLOSE: Long = 6
        const val LASSO: Long = 7
        const val COMPLETED: Long = 8
        const val PHASE: Long = 9
        const val FRAME: Long = 10
        const val APPEARANCE: Long = 11
        const val SCROLLED: Long = 14

        /** One notch of a wheel that counts lines, in window points ([UI-SCENE-SCROLL]). */
        const val WHEEL_LINE: Double = 40.0

        /** The control numbered `ordinal` delivering `words`: empty for a tap,
         * true/false for a switch, a key for a picker, text for a field. */
        fun control(ordinal: Long, words: String) = Touch(CONTROL, ordinal, words)

        /** A key going down or up over the scene numbered `ordinal`. */
        fun key(ordinal: Long, name: String, down: Boolean) =
            Touch(KEY, ordinal, name, down = down)

        /** The pointer over the scene numbered `ordinal`, in scene units. */
        fun pointer(ordinal: Long, x: Double, y: Double, down: Boolean, shift: Boolean) =
            Touch(POINTER, ordinal, x = x, y = y, down = down, shift = shift)

        /** The wheel or a trackpad scrolled over the scene numbered `ordinal` with the pointer at `x`, `y`: `across`
         * and `down` are the distance in scene units, positive toward what lies right and below ([UI-SCENE-SCROLL]).
         * Each distance is plain decimal text, as every host writes it: `40`, `-0.25`, never an exponent. */
        fun scrolled(ordinal: Long, x: Double, y: Double, across: Double, down: Double, shift: Boolean) =
            Touch(SCROLLED, ordinal, distance(across), distance(down), x, y, shift = shift)

        /** A distance as plain decimal text; adding zero writes a negative zero as `0`. One that is no number is
         * written by name as the Rust hosts write it (`NaN`, `inf`, `-inf`), which the application refuses. */
        private fun distance(value: Double) = when {
            value.isNaN() -> "NaN"
            value.isInfinite() -> if (value > 0) "inf" else "-inf"
            else -> java.math.BigDecimal.valueOf(value + 0.0).stripTrailingZeros().toPlainString()
        }

        /** A wheel's turn as a scroll: `right` and `away` are the notches Android reports (positive toward the right
         * and away from the user), `line` the pixels one notch moves and `scale` the pixels of one scene unit. */
        fun wheeled(ordinal: Long, x: Double, y: Double, right: Double, away: Double, line: Double, scale: Double, shift: Boolean) =
            scrolled(ordinal, x / scale, y / scale, right * line / scale, -away * line / scale, shift)

        /** Page Down (`down`) or Page Up over the focused scrolling scene, `wide` by `tall` scene units: one scroll
         * of a whole view from its centre, across instead when Shift is held, which the scroll then does not carry
         * (WCAG 2.1.1). */
        fun paged(ordinal: Long, wide: Double, tall: Double, down: Boolean, across: Boolean): Touch {
            val toward = if (down) 1.0 else -1.0
            return scrolled(ordinal, wide / 2, tall / 2, if (across) toward * wide else 0.0, if (across) 0.0 else toward * tall, false)
        }

        /** The scene numbered `ordinal` measured in scene units. */
        fun viewed(ordinal: Long, width: Double, height: Double) =
            Touch(VIEWED, ordinal, x = width, y = height)

        /** The capability under `ticket` finished: its result text when it
         * succeeded, or the host's reason when it failed. */
        fun completed(ticket: String, result: String) =
            Touch(COMPLETED, words = ticket, detail = result, down = true)

        fun completedFailed(ticket: String, reason: String) =
            Touch(COMPLETED, words = ticket, detail = reason, down = false)

        /** A lifecycle phase, such as `active` or `closed`. */
        fun phase(name: String) = Touch(PHASE, words = name)

        /** One display frame, `elapsed` seconds after the last. */
        fun frame(elapsed: Double) = Touch(FRAME, x = elapsed)

        /** The system appearance changed. */
        fun appearance(dark: Boolean) = Touch(APPEARANCE, down = dark)
    }
}
