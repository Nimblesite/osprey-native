package org.ospreylang.host

import org.json.JSONException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class JourneyStepsTest {
    private fun text(value: String) = Tree.Str(value)
    private fun number(value: Double) = Tree.Num(value)
    private fun flag(value: Boolean) = Tree.Bit(value)
    private fun array(vararg items: Tree) = Tree.Arr(items.toList())
    private fun obj(vararg members: Pair<String, Tree>) = Tree.Obj(linkedMapOf(*members))

    private fun control(label: String, kind: String = "press", event: Double = 7.0,
                        enabled: Boolean? = null, vararg extra: Pair<String, Tree>): Tree {
        val members = mutableListOf("kind" to text(kind), "label" to text(label), "event" to number(event))
        if (enabled != null) members.add("enabled" to flag(enabled))
        members.addAll(extra)
        return obj(*members.toTypedArray())
    }

    private fun sending(attempt: Attempt): Touch? {
        assertTrue("This step should send its event immediately", attempt is Attempt.Sending)
        return (attempt as Attempt.Sending).touch
    }

    private fun waiting(attempt: Attempt): String {
        assertTrue("This step should wait with an exact reason", attempt is Attempt.Waiting)
        return (attempt as Attempt.Waiting).reason
    }

    @Test
    fun scriptsParseScalarArrayAndPrimitiveWordsAndRejectMalformedSteps() {
        val steps = JourneyStep.parse("""{"steps":[{"wait":"Ready"},{"invoke":["Save","Now"]},{"sleep":0.25},{"gone":false},{"shot":null}]}""")
        assertEquals("Each JSON step retains its verb and typed values become words", listOf(
            JourneyStep("wait", listOf("Ready")), JourneyStep("invoke", listOf("Save", "Now")),
            JourneyStep("sleep", listOf("0.25")), JourneyStep("gone", listOf("false")),
            JourneyStep("shot", listOf("null"))), steps)
        assertEquals("An empty script has no steps", emptyList<JourneyStep>(), JourneyStep.parse("""{"steps":[]}"""))
        assertThrows("A script must contain a steps array", JSONException::class.java) { JourneyStep.parse("{}") }
        assertThrows("A step must be an object", JSONException::class.java) { JourneyStep.parse("""{"steps":["wait"]}""") }
        val empty = assertThrows("A step must have exactly one verb", IllegalArgumentException::class.java) {
            JourneyStep.parse("""{"steps":[{}]}""")
        }
        assertTrue("The one-verb refusal identifies the offending step", empty.message.orEmpty().startsWith("A step is one verb:"))
        assertThrows("Two verbs in one step are rejected", IllegalArgumentException::class.java) {
            JourneyStep.parse("""{"steps":[{"wait":"a","gone":"b"}]}""")
        }
        assertEquals("Android's JSONArray getString coerces a numeric array word to its spelling",
            listOf(JourneyStep("wait", listOf("1"))), JourneyStep.parse("""{"steps":[{"wait":[1]}]}"""))
    }

    @Test
    fun reachedRegionsAndVisibleWordsFollowSlotsDisclosuresAndChosenTabs() {
        val home = obj("kind" to text("slot"), "key" to text("detail"))
        val detail = obj("text" to text("Detail words"))
        val unused = obj("text" to text("Unused words"))
        val root = obj("kind" to text("column"), "child" to home)
        val regions = JourneyRegions(linkedMapOf("unused" to unused, "detail" to detail, "root" to root, "home" to home))
        assertEquals("Only the root and slots reachable from it are on show, in sorted key order",
            listOf(detail, root), regions.nodes)
        assertTrue("Text in a reached slot is visible", regions.shows("Detail"))
        assertFalse("Text only in a disconnected region is not visible", regions.shows("Unused"))

        val cyclicRoot = obj("kind" to text("slot"), "key" to text("cycle"))
        val cycle = obj("kind" to text("slot"), "key" to text("cycle"), "text" to text("Once"))
        val cyclic = JourneyRegions(mapOf("root" to cyclicRoot, "cycle" to cycle))
        assertEquals("A slot cycle is followed once", listOf(cycle, cyclicRoot), cyclic.nodes)
        val withoutRoot = JourneyRegions(mapOf("z" to text("last"), "a" to text("first")))
        assertEquals("Without a root every region is read in sorted key order", listOf(text("first"), text("last")), withoutRoot.nodes)
        val tags = JourneyRegions(mapOf("root" to obj("tags" to array(text("alpha"), text("beta")))))
        assertTrue("Words in a record's string array are visible", tags.shows("beta"))
        assertFalse("Words absent from a record's string array are not visible", tags.shows("gamma"))
        assertFalse("A scalar tree has no object words to search", JourneyRegions(mapOf("root" to text("scalar"))).shows("scalar"))

        val closed = obj("kind" to text("disclosure"), "expanded" to flag(false), "label" to text("More"),
            "child" to obj("text" to text("Hidden detail")))
        val closedRegions = JourneyRegions(mapOf("root" to closed))
        assertTrue("A closed disclosure's own label is visible", closedRegions.shows("More"))
        assertFalse("A closed disclosure's child is not visible", closedRegions.shows("Hidden detail"))
        val expanded = obj("kind" to text("disclosure"), "expanded" to flag(true),
            "child" to obj("text" to text("Hidden detail")))
        assertTrue("An expanded disclosure's child is visible", JourneyRegions(mapOf("root" to expanded)).shows("Hidden detail"))

        val tabs = control("Pages", kind = "tabs", extra = arrayOf(
            "selected" to text("one"),
            "tabs" to array(
                obj("key" to text("one"), "label" to text("One"), "child" to obj("text" to text("First page"))),
                obj("key" to text("two"), "label" to text("Two"), "child" to obj("text" to text("Second page"))))))
        val tabRegions = JourneyRegions(mapOf("root" to tabs))
        assertTrue("Every tab's accessible name is visible", tabRegions.shows("Two"))
        assertTrue("The selected tab's page is visible", tabRegions.shows("First page"))
        assertFalse("An unselected tab's page is not visible", tabRegions.shows("Second page"))
        assertEquals("Waiting succeeds only when its words are on show", null,
            sending(tabRegions.attempt(JourneyStep("wait", listOf("First")))))
        assertEquals("Waiting names the absent words", "nothing shows \"Absent\"",
            waiting(tabRegions.attempt(JourneyStep("wait", listOf("Absent")))))
        assertEquals("Gone waits while words remain visible", "\"One\" still shows",
            waiting(tabRegions.attempt(JourneyStep("gone", listOf("One")))))
        assertEquals("Gone succeeds when words are absent", null,
            sending(tabRegions.attempt(JourneyStep("gone", listOf("Absent")))))
    }

    @Test
    fun invocationTypingTogglingAndChoicesProduceExactControlTouches() {
        val disclosure = control("More", "disclosure", 42.0, null, "expanded" to flag(false))
        val invoked = sending(JourneyRegions(mapOf("root" to disclosure)).attempt(JourneyStep("invoke", listOf("More"))))
        assertEquals("Invoking a closed disclosure opens it", Touch.control(42, "true"), invoked)
        val open = control("More", "disclosure", 43.0, null, "expanded" to flag(true))
        assertEquals("Invoking an expanded disclosure closes it", Touch.control(43, "false"),
            sending(JourneyRegions(mapOf("root" to open)).attempt(JourneyStep("invoke", listOf("More")))))
        val ordinary = control("Save document", event = 8.0)
        assertEquals("Invocation falls back to a contained accessible name", Touch.control(8, ""),
            sending(JourneyRegions(mapOf("root" to ordinary)).attempt(JourneyStep("invoke", listOf("Save")))))
        val titled = obj("kind" to text("press"), "title" to text("Title action"), "event" to number(9.0))
        assertEquals("A control title is an invocable accessible name", Touch.control(9, ""),
            sending(JourneyRegions(mapOf("root" to titled)).attempt(JourneyStep("invoke", listOf("Title action")))))
        val disabled = control("Disabled", enabled = false)
        assertEquals("A disabled control cannot be invoked", "no enabled control is named \"Disabled\"",
            waiting(JourneyRegions(mapOf("root" to disabled)).attempt(JourneyStep("invoke", listOf("Disabled")))))
        assertEquals("An absent invocation reports its requested name", "no enabled control is named \"None\"",
            waiting(JourneyRegions(emptyMap()).attempt(JourneyStep("invoke", listOf("None")))))

        val toggle = control("Wi-Fi", "switch", 10.0, null, "on" to flag(false))
        assertEquals("Toggling an off switch sends true", Touch.control(10, "true"),
            sending(JourneyRegions(mapOf("root" to toggle)).attempt(JourneyStep("toggle", listOf("Wi-Fi")))))
        val on = control("Wi-Fi", "press", 11.0, null, "on" to flag(true))
        assertEquals("Toggling an on switch sends false", Touch.control(11, "false"),
            sending(JourneyRegions(mapOf("root" to on)).attempt(JourneyStep("toggle", listOf("Wi-Fi")))))
        assertEquals("A disabled switch cannot be toggled", "no enabled switch is named \"Wi-Fi\"",
            waiting(JourneyRegions(mapOf("root" to control("Wi-Fi", enabled = false))).attempt(JourneyStep("toggle", listOf("Wi-Fi")))))
        val field = control("Name", kind = "field", event = 12.0, enabled = false)
        assertEquals("Typing targets the named field even while it is disabled", Touch.control(12, "Zoë"),
            sending(JourneyRegions(mapOf("root" to field)).attempt(JourneyStep("type", listOf("Name", "Zoë")))))
        assertEquals("Typing names an absent field", "no field is named \"Absent\"",
            waiting(JourneyRegions(emptyMap()).attempt(JourneyStep("type", listOf("Absent", "x")))))

        fun choiceTree(field: String, label: String, key: String, rowLabel: String = label): Tree =
            control("Picker", "press", 20.0, null, field to array(obj("label" to text(rowLabel), "key" to text(key))))
        for ((field, label, key, rowLabel) in listOf(
            listOf("tabs", "One", "one", "One"), listOf("rows", "Suffix", "suffix", "Count · Suffix"),
            listOf("choices", "key-name", "key-name", "Different label"), listOf("rows", "art", "partial", "Partial choice"))) {
            val tree = choiceTree(field, label, key, rowLabel)
            assertEquals("Choosing $field by exact, suffix, key, or contained words sends the row key", Touch.control(20, key),
                sending(JourneyRegions(mapOf("root" to tree)).attempt(JourneyStep("choose", listOf(label)))))
        }
        val picker = choiceTree("rows", "One", "one")
        assertEquals("A two-word choose selects within the named picker", Touch.control(20, "one"),
            sending(JourneyRegions(mapOf("root" to picker)).attempt(JourneyStep("choose", listOf("Picker", "One")))))
        assertEquals("A missing picker is named in the waiting reason", "nothing named \"Other\" offers \"One\"",
            waiting(JourneyRegions(mapOf("root" to picker)).attempt(JourneyStep("choose", listOf("Other", "One")))))
        assertEquals("An unavailable choice is named in the waiting reason", "nothing offers \"Absent\"",
            waiting(JourneyRegions(mapOf("root" to picker)).attempt(JourneyStep("choose", listOf("Absent")))))

        val shot = JourneyRegions(emptyMap()).attempt(JourneyStep("shot", listOf("finished")))
        assertEquals("A screenshot step records its exact name", Attempt.Recording("finished"), shot)
        val sleep = JourneyRegions(emptyMap()).attempt(JourneyStep("sleep", listOf("0.125")))
        assertEquals("A sleep step retains its fractional seconds", Attempt.Sleeping(0.125), sleep)
        assertThrows("Sleep requires numeric seconds", IllegalArgumentException::class.java) {
            JourneyRegions(emptyMap()).attempt(JourneyStep("sleep", listOf("soon")))
        }
        assertThrows("An unknown verb is rejected", IllegalArgumentException::class.java) {
            JourneyRegions(emptyMap()).attempt(JourneyStep("dance", listOf("now")))
        }
        assertThrows("A verb missing its first word is rejected", IllegalArgumentException::class.java) {
            JourneyRegions(emptyMap()).attempt(JourneyStep("wait", emptyList()))
        }
        val missingSecond = assertThrows("Typing missing its second word is rejected", IllegalArgumentException::class.java) {
            JourneyRegions(mapOf("root" to field)).attempt(JourneyStep("type", listOf("Name")))
        }
        assertEquals("The missing-word error identifies the verb and position", "type needs 2 words", missingSecond.message)
    }

    @Test
    fun outlinesExposeOnlyAccessibleLinesAndWithoutRemovesOneObjectMember() {
        val root = obj("kind" to text("column"),
            "first" to control("Save", event = 1.0),
            "second" to obj("kind" to text("press"), "title" to text("Titled"), "event" to number(2.0), "enabled" to flag(false)),
            "words" to obj("text" to text("Visible text")),
            "closed" to obj("kind" to text("disclosure"), "expanded" to flag(false),
                "child" to obj("text" to text("Invisible text"))))
        assertEquals("The outline lists each control then visible text, including disabled state and a final newline",
            "press \"Save\"\npress \"Titled\" disabled\ntext \"Visible text\"\n",
            JourneyRegions(mapOf("root" to root)).outline)
        assertEquals("An empty outline is just its terminating newline", "\n", JourneyRegions(emptyMap()).outline)

        val original = obj("keep" to text("yes"), "remove" to number(1.0))
        assertEquals("Removing an object member leaves all others unchanged", obj("keep" to text("yes")), original.without("remove"))
        assertEquals("Removing an absent member leaves an equal object", original, original.without("absent"))
        val scalar = text("same")
        assertSame("Removing a member from a scalar returns that scalar", scalar, scalar.without("remove"))
        assertNull("An absent object member remains absent", original.without("remove")["remove"])
    }
}
