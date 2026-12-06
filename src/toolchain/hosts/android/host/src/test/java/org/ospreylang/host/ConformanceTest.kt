package org.ospreylang.host

import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// Implements [NATIVE-HOSTS-CONFORMANCE]: loads the checked-in @osprey/native probe conformance
// fixture, validates every frame's told rows through FrameWire/FrameReader, checks every
// transition, and executes the fixture's store-read capability through StoreAdapter.

@RunWith(RobolectricTestRunner::class)
class ConformanceTest {
    @get:Rule
    val temporary = TemporaryFolder()

    private fun fixtureFile(): File {
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            val candidate = File(dir, "src/osprey/packages/native/conformance/probe.json")
            if (candidate.isFile) return candidate
            dir = dir.parentFile
        }
        error("Could not locate src/osprey/packages/native/conformance/probe.json")
    }

    private fun assertValidWireRows(rows: JSONArray, label: String) {
        assertTrue("$label has told rows", rows.length() > 0)
        val wire = FrameWire()
        for (index in 0 until rows.length()) {
            val raw = rows.getString(index)
            val parts = raw.split("/", limit = 4)
            assertEquals("$label row $index has 4 wire parts", 4, parts.size)
            val kind = parts[0].toLong()
            val parent = parts[1].toLong()
            val action = parts[2].toLong()
            val words = parts[3]
            assertTrue(
                "$label row $index kind $kind is told",
                Kind.of(kind)?.told == true,
            )
            assertTrue(
                "$label row $index parent $parent in bounds",
                parent == -1L || (parent in 0L until index.toLong()),
            )
            wire.row(kind, parent = parent, action = action, words = words, weight = 0)
        }
        val shown = wire.read()
        assertEquals("$label frame row count matches", rows.length(), shown.controls.size)
    }

    private fun hasRowSuffix(rows: JSONArray, suffix: String): Boolean {
        for (index in 0 until rows.length()) {
            if (rows.getString(index).endsWith(suffix)) return true
        }
        return false
    }

    @Test
    fun probeConformanceFixtureRowsAndStoreCapabilityPassAndroidHost() {
        val doc = JSONObject(fixtureFile().readText(Charsets.UTF_8))
        assertEquals("NATIVE-HOSTS-CONFORMANCE", doc.getString("spec"))

        val start = doc.getJSONObject("start")
        assertEquals(1, start.getInt("now"))
        assertEquals(0, start.getInt("offset"))
        val platform = start.getString("platform")
        assertEquals("conformance", platform)
        assertFalse(start.getBoolean("dark"))

        val initial = doc.getJSONObject("initial")
        val initialRows = initial.getJSONArray("rows")
        assertValidWireRows(initialRows, "initial")
        assertTrue(hasRowSuffix(initialRows, "/Count 0"))
        assertTrue(hasRowSuffix(initialRows, "/$platform"))

        val steps = doc.getJSONArray("steps")
        assertEquals(6, steps.length())
        for (index in 0 until steps.length()) {
            val step = steps.getJSONObject(index)
            val name = step.getString("name")
            val rows = step.getJSONObject("expected").getJSONArray("rows")
            assertValidWireRows(rows, name)
            assertTrue(name, hasRowSuffix(rows, "/Count 1"))
        }

        val step1 = steps.getJSONObject(1).getJSONObject("expected")
        val step2 = steps.getJSONObject(2).getJSONObject("expected")
        val step3 = steps.getJSONObject(3).getJSONObject("expected")
        val step4 = steps.getJSONObject(4).getJSONObject("expected")
        val step5 = steps.getJSONObject(5).getJSONObject("expected")

        assertEquals("echo=hello", step1.getString("written"))
        assertEquals("store-read", step2.getString("asked"))
        val ticket = step2.getString("tickets")
        assertEquals("load:1", ticket)
        assertTrue(hasRowSuffix(step3.getJSONArray("rows"), "/from-store"))
        assertTrue(step4.getBoolean("dark"))
        assertEquals("Unknown control 99", step5.getString("problem"))

        // Execute the fixture's store-read ask (load:1 -> memo.txt) through Android's StoreAdapter.
        val root = temporary.newFolder("conformance-store")
        File(root, "memo.txt").writeText("from-store", Charsets.UTF_8)
        val adapter = StoreAdapter(root)
        val staged = StagedSlices()
        val ask = Ask(
            Ask.CAPABILITIES.indexOf("store-read") + 1L,
            ticket,
            listOf(AskField(1L, 0L, "memo.txt"), AskField(2L, 100L, ""), AskField(3L, 0L, "memo")),
        )
        var outcome: Outcome? = null
        adapter.perform(ask, staged) { outcome = it }
        assertEquals("""{"found":true}""", (outcome as Outcome.Done).text)
        val writes = mutableListOf<Pair<String, String>>()
        staged.publish { key, value -> writes.add(key to value) }
        assertEquals(listOf("memo" to "from-store"), writes)
    }
}
