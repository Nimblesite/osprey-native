package org.ospreylang.host

import android.app.AlertDialog
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.GradientDrawable
import android.text.InputType
import android.text.Spanned
import android.text.style.BackgroundColorSpan
import android.text.style.ForegroundColorSpan
import android.text.style.StyleSpan
import android.text.style.TypefaceSpan
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.Switch
import android.widget.TextView
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.GraphicsMode
import org.robolectric.Shadows.shadowOf
import org.robolectric.shadows.ShadowAlertDialog
import org.robolectric.shadows.ShadowLooper
import org.robolectric.shadows.ShadowPopupMenu

/** Every told leaf, status and control over Tally's real bridge [NATIVE-SHM-NODES], [UI-COMPONENTS]. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class ControlsGalleryTest {
    private val context = RuntimeEnvironment.getApplication()
    private val density = context.resources.displayMetrics.density

    private fun views(root: View): List<View> = listOf(root) +
        ((root as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())

    private fun node(kind: String, vararg members: Pair<String, Tree>) =
        Tree.Obj(mapOf("kind" to Tree.Str(kind)) + members)

    private fun text(words: String, role: String = "body") = node("text", "text" to Tree.Str(words), "role" to Tree.Str(role))
    private fun num(value: Int) = Tree.Num(value.toDouble())
    private fun flag(value: Boolean) = Tree.Bit(value)
    private fun stack(vararg children: Tree) = node("stack", "children" to Tree.Arr(children.toList()))
    private fun oneText(root: View, words: String) = views(root).filterIsInstance<TextView>().single { it.text.toString() == words }

    private fun token(name: String, light: String) = Tree.Obj(mapOf(
        "name" to Tree.Str(name), "light" to Tree.Str(light), "dark" to Tree.Str(light)))

    private val palette = Tree.Obj(mapOf("tokens" to Tree.Arr(listOf(
        token("text", "#112233"), token("accent", "#336699"), token("onAccent", "#FEFEFE"),
        token("danger", "#CC0000"), token("codeFill", "#EEEEEE"), token("divider", "#123456")))))

    /** Tally over its bridge, with a told page each written frame draws into. */
    private fun tally(): Pair<Store, LinearLayout> {
        val host = Robolectric.buildActivity(android.app.Activity::class.java).setup().get()
        val store = Store(emptyList())
        val page = LinearLayout(host).apply { orientation = LinearLayout.VERTICAL }
        val renderer = ToldRenderer(host, store)
        store.onFrame = { if (it.told) renderer.render(page) }
        store.start(emptyList(), false, "android", host.filesDir.path, 0)
        assertEquals("Tally opens", null, store.failure)
        return store to page
    }

    private fun tell(store: Store, root: Tree, theme: Tree? = null, shapes: FrameWire.() -> Unit = {}) {
        val wire = FrameWire().apply { region("root", root); theme?.let(::theme); shapes() }
        store.adopt(wire.read())
        ShadowLooper.idleMainLooper()
    }

    private fun press(root: View, words: String) {
        val label = views(root).filterIsInstance<TextView>().single {
            it.text.toString() == words || it.contentDescription?.toString() == words }
        var control: View? = label
        while (control != null && !control.isClickable) control = control.parent as? View
        assertTrue("\"$words\" sits in a control that presses", control?.performClick() == true)
        ShadowLooper.idleMainLooper()
    }

    private fun framed(body: Tree, vararg style: Pair<String, Tree>) =
        node("framed", "body" to body, "style" to Tree.Obj(style.toMap()))

    private fun button(label: String, role: String, symbol: String = "", enabled: Boolean = true) = node("button",
        "label" to Tree.Str(label), "role" to Tree.Str(role), "symbol" to Tree.Str(symbol),
        "enabled" to flag(enabled), "event" to num(1))

    private fun buttons() = stack(
        button("Filled", "filled", "add"), button("Prominent", "prominent"),
        button("Destructive", "destructive", "delete"), button("Disabled", "plain", enabled = false),
        framed(button("Icon action", "filled", "check"), "iconOnly" to flag(true), "symbolSize" to num(20)),
        framed(button("Trailing", "plain", "send"), "quietControls" to flag(true),
            "trailingSymbols" to flag(true), "ink" to Tree.Str("accent")),
        button("Unknown symbol", "plain", "not-a-symbol"))

    private fun field(label: String, value: String, commit: String = "live") = node("field",
        "label" to Tree.Str(label), "value" to Tree.Str(value), "prompt" to Tree.Str("$label prompt"),
        "secure" to flag(label == "Name"), "commit" to Tree.Str(commit), "event" to num(3))

    private fun editor(label: String, value: String, inline: Boolean, marks: List<Tree>) = node("editor",
        "label" to Tree.Str(label), "value" to Tree.Str(value), "prompt" to Tree.Str("$label prompt"),
        "inline" to flag(inline), "marks" to Tree.Arr(marks), "event" to num(3))

    private fun mark(line: Int, badge: String, note: String) = Tree.Obj(mapOf(
        "line" to num(line), "badge" to Tree.Str(badge), "note" to Tree.Str(note)))

    private fun fields(commit: String = "submit") = stack(field("Name", "Ada"), field("Submit", "Zoë", commit),
        editor("Notes", "one", false, listOf(mark(2, "error", "Broken"), mark(4, "warning", "Check"))),
        editor("Inline", "short", true, emptyList()))

    private fun choices() = Tree.Arr(listOf(
        Tree.Obj(mapOf("key" to Tree.Str("slow"), "label" to Tree.Str("Slow"))),
        Tree.Obj(mapOf("key" to Tree.Str("fast"), "label" to Tree.Str("Fast")))))

    private fun choiceControls(expanded: Boolean, event: Int = 3) = stack(
        node("toggle", "label" to Tree.Str("Night"), "on" to flag(expanded), "event" to num(event)),
        node("picker", "label" to Tree.Str("Speed"), "selected" to Tree.Str(if (expanded) "missing" else "slow"),
            "choices" to choices(), "event" to num(3)),
        node("disclosure", "title" to Tree.Str(if (expanded) "Details" else "More"), "expanded" to flag(expanded),
            "event" to num(event), "children" to Tree.Arr(listOf(text(if (expanded) "Shown detail" else "Hidden detail")))))

    private fun alert(title: String, visible: Boolean = true) = node("alert", "visible" to flag(visible),
        "title" to Tree.Str(title), "message" to Tree.Str("$title message"), "event" to num(1))

    private fun draw(view: View, width: Int, height: Int): Bitmap {
        view.measure(View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY),
            View.MeasureSpec.makeMeasureSpec(height, View.MeasureSpec.EXACTLY))
        view.layout(0, 0, width, height)
        return Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888).also { view.draw(Canvas(it)) }
    }

    @Test
    fun leavesRestyleRedrawOpenHttpsAndRefuseOtherLinks() {
        val (store, page) = tally()
        fun gallery(suffix: String, url: String, symbol: String = "add") = stack(
            text("small $suffix", "eyebrow"),
            node("rich-text", "runs" to Tree.Arr(listOf(
                Tree.Obj(mapOf("text" to Tree.Str("Bold"), "emphasis" to Tree.Str("strong"))),
                Tree.Obj(mapOf("text" to Tree.Str("Code"), "emphasis" to Tree.Str("code"))),
                Tree.Obj(mapOf("text" to Tree.Str("Slant"), "italic" to flag(true))),
                Tree.Obj(mapOf("text" to Tree.Str("Accent"), "ink" to Tree.Str("accent"))),
                Tree.Obj(mapOf("text" to Tree.Str(suffix)))))),
            node("label", "label" to Tree.Str("Label $suffix"), "symbol" to Tree.Str("check")),
            node("label", "label" to Tree.Str("Plain label $suffix")),
            node("icon", "symbol" to Tree.Str(symbol)),
            node("badge", "label" to Tree.Str("Badge $suffix"), "tone" to Tree.Str("danger"), "symbol" to Tree.Str("warning")),
            node("pair", "label" to Tree.Str("Name"), "value" to Tree.Str(suffix)),
            node("link", "label" to Tree.Str("Open $suffix"), "url" to Tree.Str(url)),
            node("empty", "symbol" to Tree.Str("inbox"), "title" to Tree.Str("Nothing $suffix"), "detail" to Tree.Str("Detail $suffix")),
            node("divider"), framed(text("Inherited $suffix"), "font" to Tree.Str("serif"),
                "textSize" to num(16), "lineHeight" to num(24), "tracking" to Tree.Num(0.1), "italic" to flag(true)))

        tell(store, gallery("A", "https://example.com/a"), palette)
        assertEquals("An eyebrow upper-cases its words", "SMALL A", oneText(page, "SMALL A").text.toString())
        val rich = oneText(page, "BoldCodeSlantAccentA")
        val spans = (rich.text as Spanned).getSpans(0, rich.text.length, Any::class.java)
        assertTrue("Strong and slanted runs keep their styles", spans.filterIsInstance<StyleSpan>().map { it.style }.containsAll(listOf(Typeface.BOLD, Typeface.ITALIC)))
        assertTrue("A code run keeps its monospace face and fill", spans.any { it is TypefaceSpan } && spans.any { it is BackgroundColorSpan })
        assertTrue("An inline ink token colours its run", spans.filterIsInstance<ForegroundColorSpan>().any { it.foregroundColor == 0xFF336699.toInt() })
        assertTrue("A label and badge lead with their symbols", oneText(page, "Label A").compoundDrawables[0] != null && oneText(page, "Badge A").compoundDrawables[0] != null)
        assertNull("A label without a symbol clears its compound images", oneText(page, "Plain label A").compoundDrawables[0])
        val pair = oneText(page, "Name").parent as LinearLayout
        assertEquals("A pair draws its label and value", listOf("Name", "A"), listOf((pair.getChildAt(0) as TextView).text.toString(), (pair.getChildAt(2) as TextView).text.toString()))
        assertEquals("An icon has its authored size and no accessibility label", 0, views(page).filterIsInstance<ImageView>().first().contentDescription.length)
        assertTrue("An empty state draws its title and detail", oneText(page, "Nothing A").text.isNotEmpty() && oneText(page, "Detail A").text.isNotEmpty())
        assertEquals("A divider resolves its theme token", 0xFF123456.toInt(), (views(page).single { it.javaClass == View::class.java }.background as ColorDrawable).color)
        assertTrue("Inherited tracking and leading style framed text", oneText(page, "Inherited A").letterSpacing > 0f && oneText(page, "Inherited A").lineSpacingMultiplier == 1f)

        tell(store, gallery("B", "http://example.com/b", "no-such-symbol"), palette)
        assertEquals("A later frame redraws a leaf in place", "B", (oneText(page, "Name").parent as LinearLayout).let { (it.getChildAt(2) as TextView).text.toString() })
        assertEquals("A non-https link is a visible refusal", context.getString(R.string.refusal_link, "http://example.com/b"), oneText(page, context.getString(R.string.refusal_link, "http://example.com/b")).text.toString())
        assertTrue("An unknown icon is diagnosed", store.diagnostics.contains("no icon for symbol no-such-symbol"))
        tell(store, text("Different kind"))
        assertEquals("A different kind replaces every leaf at the root seat", listOf("Different kind"), views(page).filterIsInstance<TextView>().map { it.text.toString() })

        tell(store, gallery("C", "https://example.com/c"), palette)
        press(page, "Open C")
        assertEquals("An https link opens its own address", "https://example.com/c", shadowOf(context).nextStartedActivity.dataString)
        tell(store, gallery("D", "ftp://example.com/d"), palette)
        val refused = oneText(page, context.getString(R.string.refusal_link, "ftp://example.com/d"))
        refused.performClick()
        assertNull("A link refusal must not retain the previous frame's browser action", shadowOf(context).nextStartedActivity)
        store.close()
    }

    @Test
    fun statusAndMediaRedrawAndPaintTheirValues() {
        val (store, page) = tally()
        fun status(name: String, light: String, dark: String) = stack(
            node("progress", "label" to Tree.Str("Working $name"), "detail" to Tree.Str("Waiting $name")),
            node("meter", "label" to Tree.Str(name), "value" to num(5), "total" to num(10), "tone" to Tree.Str("accent")),
            node("segments", "tones" to Tree.Arr(listOf(Tree.Str("accent"), Tree.Str("danger"), Tree.Str("unknown"))), "label" to Tree.Str("Load $name")),
            node("swatch", "name" to Tree.Str("Swatch $name"), "light" to Tree.Str(light), "dark" to Tree.Str(dark)),
            node("image", "source" to Tree.Str(""), "alt" to Tree.Str("Picture $name")), node("divider"))
        tell(store, status("Half", "#112233", "#445566"), palette)
        assertTrue("Progress draws its spinner and both lines", views(page).any { it is ProgressBar } && oneText(page, "Working Half").text.isNotEmpty() && oneText(page, "Waiting Half").text.isNotEmpty())
        val progress = oneText(page, "Working Half").parent as LinearLayout
        assertEquals("Progress spaces its words after its spinner", 0, (progress.getChildAt(0).layoutParams as LinearLayout.LayoutParams).leftMargin)
        assertEquals("Progress separates label from detail", (8 * density).toInt(), (progress.getChildAt(2).layoutParams as LinearLayout.LayoutParams).leftMargin)
        val meter = oneText(page, "Half").parent as LinearLayout
        val meterPixels = draw(meter.getChildAt(2), 100, 10)
        assertEquals("A meter fills its left half with the accent", 0xFF336699.toInt(), meterPixels.getPixel(25, 5))
        assertEquals("A meter leaves its right half as a soft track", 0x28336699, meterPixels.getPixel(75, 5))
        val segments = views(page).filterIsInstance<LinearLayout>().single { it.contentDescription == "Load Half" }
        assertEquals("Each segment has one equally weighted cell", listOf(1f, 1f, 1f), (0 until 3).map { (segments.getChildAt(it).layoutParams as LinearLayout.LayoutParams).weight })
        val swatch = oneText(page, "Swatch Half").parent as LinearLayout
        val swatchPixels = draw(swatch.getChildAt(0), 112, 64)
        assertEquals("A swatch paints its light face on the left", 0xFF112233.toInt(), swatchPixels.getPixel(20, 32))
        assertEquals("A swatch paints its dark face on the right", 0xFF445566.toInt(), swatchPixels.getPixel(90, 32))
        val image = views(page).filterIsInstance<ImageView>().single()
        assertTrue("An image keeps its alternative text and aspect fitting", image.contentDescription == "Picture Half" && image.scaleType == ImageView.ScaleType.FIT_CENTER)

        tell(store, stack(node("meter", "value" to num(20), "total" to num(10)),
            node("segments", "tones" to Tree.Arr(listOf(Tree.Str("danger"))), "label" to Tree.Str("One")),
            node("swatch", "name" to Tree.Str("Invalid"), "light" to Tree.Str("bad"), "dark" to Tree.Str("not-a-colour"))), palette)
        val blankMeter = views(page).filterIsInstance<LinearLayout>().first { it.childCount == 3 && it.getChildAt(2).javaClass.simpleName == "Bar" }
        assertEquals("An empty meter label leaves no visible label", View.GONE, blankMeter.getChildAt(0).visibility)
        assertEquals("A later segment frame removes extra cells", 1, views(page).filterIsInstance<LinearLayout>().single { it.contentDescription == "One" }.childCount)
        val invalid = draw(oneText(page, "Invalid").let { (it.parent as LinearLayout).getChildAt(0) }, 112, 64)
        assertEquals("Malformed swatch colours paint no colour", 0, invalid.getPixel(20, 32))

        tell(store, node("scene", "event" to num(1)), shapes = {
            shape(20, index = 2, values = listOf(100.0, 100.0, 1.0, 0.0, 0.0))
            shape(0, index = 2, values = listOf(0.0, 0.0, 100.0, 100.0, 0.0), colour = 0xFF0000FF)
        })
        assertNotNull("A scene record binds the shapes at its own row", store.scene(2))
        assertEquals("A scene makes one native canvas", 1, (page.getChildAt(0) as ViewGroup).childCount)
        tell(store, text("After scene"))
        assertEquals("Another kind replaces the scene at the same seat", "After scene", oneText(page, "After scene").text.toString())
        store.close()
    }

    @Test
    fun buttonRolesSymbolsAndPressesFollowTheirFrames() {
        val (store, page) = tally()
        tell(store, buttons(), palette)
        assertEquals("A filled button uses on-accent ink", 0xFFFEFEFE.toInt(), oneText(page, "Filled").currentTextColor)
        assertEquals("A destructive button uses danger ink", 0xFFCC0000.toInt(), oneText(page, "Destructive").currentTextColor)
        assertEquals("A prominent button uses the accent fill", 0xFF336699.toInt(), (oneText(page, "Prominent").background as GradientDrawable).color?.defaultColor)
        val disabled = oneText(page, "Disabled")
        assertTrue("A disabled button is dimmed and disabled", !disabled.isEnabled && disabled.alpha == 0.45f)
        assertTrue("A leading symbol precedes its label", oneText(page, "Filled").compoundDrawables[0] != null)
        assertTrue("An icon-only button hides its words but keeps their accessible name", views(page).filterIsInstance<TextView>().single {
            it.contentDescription == "Icon action" }.let { it.text.isEmpty() && it.contentDescription == "Icon action" })
        assertTrue("A trailing quiet button puts its symbol last and stays clear", oneText(page, "Trailing").let {
            it.compoundDrawables[2] != null && (it.background as GradientDrawable).color?.defaultColor == 0 })
        assertNull("A symbol with no glyph draws no compound image", oneText(page, "Unknown symbol").compoundDrawables[0])
        val kept = oneText(page, "Filled")
        tell(store, buttons(), palette)
        assertTrue("A button keeps its view on a later frame", kept === oneText(page, "Filled"))
        for ((at, label) in listOf("Filled", "Icon action", "Trailing").withIndex()) {
            tell(store, buttons(), palette)
            press(page, label)
            assertEquals("Pressing $label delivers ordinal one", (at + 1).toString(), store.words(2))
        }
        tell(store, text("Not a button"))
        assertEquals("Another kind replaces the button gallery", "Not a button", oneText(page, "Not a button").text.toString())
        tell(store, buttons(), palette)
        val beforeDisabled = store.revision
        views(page).filterIsInstance<TextView>().single { it.text.toString() == "Disabled" }.performClick()
        assertEquals("A disabled button must not deliver its click event", beforeDisabled, store.revision)
        store.close()
    }

    @Test
    fun fieldsEditorsAndTheirTypedOrCommittedWordsReachTally() {
        val (store, page) = tally()
        tell(store, fields())
        val inputs = views(page).filterIsInstance<EditText>()
        assertEquals("Fields and editors draw their frame values", listOf("Ada", "Zoë", "one", "short"), inputs.map { it.text.toString() })
        assertEquals("Each input draws its own prompt", listOf("Name prompt", "Submit prompt", "Notes prompt", "Inline prompt"), inputs.map { it.hint.toString() })
        assertTrue("A secure field uses the password keyboard", inputs[0].inputType and InputType.TYPE_TEXT_VARIATION_PASSWORD != 0)
        assertTrue("An editor uses multiline input", inputs[2].inputType and InputType.TYPE_TEXT_FLAG_MULTI_LINE != 0)
        assertEquals("An editor draws every diagnostic", listOf("Line 2 error Broken", "Line 4 warning Check"), views(page).filterIsInstance<TextView>().map { it.text.toString() }.filter { it.startsWith("Line ") })
        assertEquals("A full editor keeps its authoring height", (180 * density).toInt(), inputs[2].minHeight)
        assertEquals("An inline editor is compact and hides its label", (44 * density).toInt(), inputs[3].minHeight)
        val beforeUnfocused = store.revision
        inputs[0].setText("Unfocused")
        assertEquals("An unfocused live field sends no edit", beforeUnfocused, store.revision)
        inputs[0].requestFocus()
        inputs[0].setText("Grace")
        ShadowLooper.idleMainLooper()
        assertEquals("Typing in a focused live field renames Tally", "Grace's tally", store.words(1))

        tell(store, fields())
        val changed = views(page).filterIsInstance<EditText>().first()
        changed.requestFocus()
        val beforeSettling = store.revision
        tell(store, stack(field("Name", "Frame truth"), field("Submit", "Changed", "submit"),
            editor("Notes", "two", false, listOf(mark(8, "error", "New"))), editor("Inline", "long", true, emptyList())))
        assertEquals("A frame's changed value is truth even under the caret", "Frame truth", changed.text.toString())
        assertEquals("Settling a frame value sends no edit", beforeSettling + 1, store.revision)
        assertEquals("A later editor frame removes stale notes and adds its own", listOf("Line 8 error New"), views(page).filterIsInstance<TextView>().map { it.text.toString() }.filter { it.startsWith("Line ") })
        val submitted = views(page).filterIsInstance<EditText>()[1]
        submitted.setText("Committed")
        submitted.onEditorAction(EditorInfo.IME_ACTION_DONE)
        ShadowLooper.idleMainLooper()
        assertEquals("A submit field delivers its words only on its editor action", "Committed's tally", store.words(1))
        tell(store, fields())
        val editing = views(page).filterIsInstance<EditText>()[2]
        editing.requestFocus()
        editing.setText("Body")
        ShadowLooper.idleMainLooper()
        assertEquals("Editor typing reaches Tally as text", "Body's tally", store.words(1))
        tell(store, text("No fields"))
        assertEquals("Another kind replaces all inputs at the root seat", emptyList<EditText>(), views(page).filterIsInstance<EditText>())

        tell(store, field("Name", "Live"))
        tell(store, field("Name", "Submit only", "submit"))
        val nowSubmit = views(page).filterIsInstance<EditText>().single()
        nowSubmit.requestFocus()
        val before = store.revision
        nowSubmit.setText("Must wait")
        ShadowLooper.idleMainLooper()
        assertEquals("Changing a field to submit-only must stop its live-edit listener", before, store.revision)
        store.close()
    }

    @Test
    fun togglesPickersAndDisclosuresDeliverTheirLatestValues() {
        val (store, page) = tally()
        tell(store, choiceControls(false))
        assertFalse("A closed disclosure hides its body", views(page).filterIsInstance<TextView>().any { it.text == "Hidden detail" })
        views(page).filterIsInstance<Switch>().single().performClick()
        ShadowLooper.idleMainLooper()
        assertEquals("Turning a switch on delivers true", "true's tally", store.words(1))
        tell(store, choiceControls(false))
        press(page, "More")
        assertEquals("Opening a disclosure delivers true", "true's tally", store.words(1))
        tell(store, choiceControls(false))
        press(page, "Slow")
        val popup = ShadowPopupMenu.getLatestPopupMenu()
        assertEquals("A picker offers every choice's label", listOf("Slow", "Fast"), (0 until popup.menu.size()).map { popup.menu.getItem(it).title.toString() })
        popup.menu.getItem(1).javaClass.getMethod("invoke").invoke(popup.menu.getItem(1))
        ShadowLooper.idleMainLooper()
        assertEquals("Choosing a picker item delivers its key", "fast's tally", store.words(1))

        tell(store, choiceControls(true, event = 4))
        assertTrue("A later frame checks and relabels the switch", views(page).filterIsInstance<Switch>().single().isChecked)
        assertEquals("An unknown selected key remains readable", "missing", oneText(page, "missing").text.toString())
        assertTrue("An expanded disclosure reveals its body", oneText(page, "Shown detail").text.isNotEmpty())
        val head = oneText(page, "Details").parent as LinearLayout
        assertEquals("An expanded disclosure turns its chevron", 90f, (head.getChildAt(1) as ImageView).rotation)
        press(page, "Details")
        assertEquals("The changed disclosure uses its latest ordinal", "Use night colours", store.words(9))
        tell(store, choiceControls(true, event = 4))
        views(page).filterIsInstance<Switch>().single().performClick()
        ShadowLooper.idleMainLooper()
        assertEquals("The changed switch uses its latest ordinal", "Use day colours", store.words(9))
        tell(store, choiceControls(false))
        assertFalse("Closing a disclosure removes its revealed body", views(page).filterIsInstance<TextView>().any { it.text == "Shown detail" })
        tell(store, text("Choices gone"))
        assertEquals("Another kind replaces the controls", emptyList<Switch>(), views(page).filterIsInstance<Switch>())
        tell(store, node("unlisted-control"))
        assertEquals("An unknown kind draws its visible refusal", context.getString(R.string.refusal_kind, "unlisted-control"),
            oneText(page, context.getString(R.string.refusal_kind, "unlisted-control")).text.toString())
        store.close()
    }

    @Test
    fun alertsShowDismissDeliverAndFollowTheirLatestFrame() {
        val (store, page) = tally()
        tell(store, alert("Hidden", visible = false))
        assertNull("A hidden alert presents no platform dialog", ShadowAlertDialog.getLatestAlertDialog())
        tell(store, alert("Confirm"))
        val first = ShadowAlertDialog.getLatestAlertDialog()
        assertTrue("A visible alert presents the platform alert", first.isShowing)
        assertEquals("The alert draws its title", "Confirm", shadowOf(first).title.toString())
        assertEquals("The alert draws its message", "Confirm message", shadowOf(first).message.toString())
        first.getButton(AlertDialog.BUTTON_POSITIVE).performClick()
        ShadowLooper.idleMainLooper()
        assertEquals("The alert's OK delivers its ordinal", "1", store.words(2))
        tell(store, alert("Cancel me"))
        val cancelled = ShadowAlertDialog.getLatestAlertDialog()
        val beforeCancel = store.revision
        cancelled.cancel()
        ShadowLooper.idleMainLooper()
        assertFalse("Cancelling dismisses the alert", cancelled.isShowing)
        assertEquals("Cancelling alone sends no OK event", beforeCancel, store.revision)
        tell(store, alert("Dismiss by frame"))
        val dismissed = ShadowAlertDialog.getLatestAlertDialog()
        tell(store, alert("Dismiss by frame", visible = false))
        assertFalse("A hidden later frame dismisses its visible alert", dismissed.isShowing)
        tell(store, alert("Leave by kind"))
        val left = ShadowAlertDialog.getLatestAlertDialog()
        tell(store, text("No alert"))
        assertFalse("Changing the alert's seat to another kind dismisses it", left.isShowing)

        tell(store, alert("Before"))
        tell(store, alert("After"))
        val current = ShadowAlertDialog.getLatestAlertDialog()
        assertEquals("A visible alert must redraw its title from the latest frame", "After", shadowOf(current).title.toString())
        assertEquals("A visible alert must redraw its message from the latest frame", "After message", shadowOf(current).message.toString())
        store.close()
    }
}
