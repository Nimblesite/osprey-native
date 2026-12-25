package org.ospreylang.host

import android.content.Context
import android.text.InputFilter
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.widget.EditText

// Implements [NATIVE-SHM-EVENT] for typed and pasted text: a field's text reaches the application as the words
// of a control event, and no event text may carry the NUL character: the bridge refuses it and the application
// stops. Pasted text can hold one, so the field itself never takes it in. What the field shows, what a screen
// reader reads from it and what the application hears are then the same text.

/** The NUL character, which no text sent to the application may carry. */
private const val NUL = '\u0000'

/** The text field every renderer makes: one that takes in no NUL character, typed or pasted. */
internal fun fieldOf(context: Context): EditText = EditText(context).apply { filters = filters + WithoutNul }

/** Drops each NUL from the text going into a field and keeps the rest, with its spans, in order. */
private object WithoutNul : InputFilter {
    override fun filter(source: CharSequence, start: Int, end: Int, held: Spanned, from: Int, to: Int): CharSequence? {
        if ((start until end).none { source[it] == NUL }) return null
        val kept = SpannableStringBuilder(source, start, end)
        (kept.length - 1 downTo 0).filter { kept[it] == NUL }.forEach { kept.delete(it, it + 1) }
        return kept
    }
}
