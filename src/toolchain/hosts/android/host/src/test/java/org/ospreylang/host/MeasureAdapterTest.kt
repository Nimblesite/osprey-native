package org.ospreylang.host

import android.system.Os
import java.io.File
import java.nio.file.Files
import java.time.Duration
import kotlin.concurrent.thread
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowSystemClock

@RunWith(RobolectricTestRunner::class)
class MeasureAdapterTest {
    @get:Rule
    val temporary = TemporaryFolder()

    private fun ask(paths: List<String>, limit: Long = 100_000, deadline: Long = 60_000, slice: String = "measured") =
        Ask(16L, "measure", paths.map { AskField(1, 0L, it) } +
            listOf(AskField(2, limit, ""), AskField(3, deadline, ""), AskField(4, 0L, slice)))

    private fun measure(request: Ask): Triple<Outcome, List<Pair<String, String>>, MeasureAdapter> {
        val adapter = MeasureAdapter()
        val staged = StagedSlices()
        var outcome: Outcome? = null
        adapter.perform(request, staged) { outcome = it }
        val writes = mutableListOf<Pair<String, String>>()
        staged.publish { key, value -> writes.add(key to value) }
        return Triple(outcome ?: error("Measurement completes synchronously"), writes, adapter)
    }

    private fun document(request: Ask): JSONObject {
        val (outcome, writes, adapter) = measure(request)
        assertEquals("The adapter advertises only folder measurement", setOf("measure-folders"), adapter.kinds)
        assertEquals("A successful measurement completes with the literal null", "null", (outcome as Outcome.Done).text)
        assertEquals("Measurement stages exactly the requested slice", request.text(4), writes.single().first)
        return JSONObject(writes.single().second)
    }

    private fun entries(folder: JSONObject): Map<String, JSONObject> {
        val array = folder.getJSONArray("entries")
        return (0 until array.length()).associate { index ->
            val entry = array.getJSONObject(index)
            entry.getString("name") to entry
        }
    }

    @Test
    fun realTreesCountAllocationVisibilityLinksAndDepthWithoutFollowingLinks() {
        val root = temporary.newFolder("tree")
        val visible = File(root, "a.txt").apply { writeText("a".repeat(4_096), Charsets.UTF_8) }
        val hidden = File(root, ".hidden").apply { writeText("secret", Charsets.UTF_8) }
        val hardA = File(root, "hard-a").apply { writeText("h".repeat(4_096), Charsets.UTF_8) }
        val hardB = File(root, "hard-b")
        Files.createLink(hardB.toPath(), hardA.toPath())
        val directory = File(root, "dir")
        assertTrue("The nested fixture directory is created", directory.mkdir())
        File(directory, "child.txt").writeText("child", Charsets.UTF_8)
        File(directory, ".nested-hidden").writeText("hidden", Charsets.UTF_8)
        val nested = File(directory, "nested")
        assertTrue("The deeper fixture directory is created", nested.mkdir())
        File(nested, "deep.txt").writeText("deep", Charsets.UTF_8)
        val link = File(root, "link")
        Files.createSymbolicLink(link.toPath(), visible.toPath())

        val result = document(ask(listOf(root.path))).getJSONArray("folders").getJSONObject(0)
        assertEquals("The measured path is the exact requested path", root.path, result.getString("path"))
        assertEquals("A readable existing folder has no error", "", result.getString("error"))
        assertFalse("An existing folder is not missing", result.getBoolean("missing"))
        assertFalse("A small complete walk is not truncated", result.getBoolean("truncated"))
        assertEquals("A readable tree has no unreadable folders", 0, result.getLong("unreadable"))
        val listed = entries(result)
        assertEquals("Every direct child is listed exactly once",
            setOf("a.txt", ".hidden", "hard-a", "hard-b", "dir", "link"), listed.keys)
        assertEquals("Totals count each direct item and every descendant", 10L, result.getLong("items"))
        assertEquals("Total allocation is the sum of listed entries",
            listed.values.sumOf { it.getLong("bytes") }, result.getLong("bytes"))
        assertEquals("Visible allocation is the sum of visible entry totals",
            listed.values.sumOf { it.getLong("visible") }, result.getLong("visible"))

        val visibleEntry = listed.getValue("a.txt")
        val visibleBytes = Os.lstat(visible.path).st_blocks * 512
        assertEquals("A regular file contributes its allocated blocks", visibleBytes, visibleEntry.getLong("bytes"))
        assertEquals("A visible file contributes the same visible bytes", visibleBytes, visibleEntry.getLong("visible"))
        assertEquals("A file contains no descendants", 0L, visibleEntry.getLong("items"))
        assertFalse("A plain file is visible", visibleEntry.getBoolean("hidden"))
        assertFalse("A plain file is not a folder", visibleEntry.getBoolean("folder"))
        assertFalse("A plain file is not a symbolic link", visibleEntry.getBoolean("link"))
        assertFalse("A stat-able plain file is not guarded", visibleEntry.getBoolean("guarded"))
        assertEquals("An entry retains its full path", visible.path, visibleEntry.getString("path"))

        val hiddenEntry = listed.getValue(".hidden")
        assertEquals("A hidden file still contributes allocated bytes", Os.lstat(hidden.path).st_blocks * 512,
            hiddenEntry.getLong("bytes"))
        assertEquals("A hidden file contributes no visible bytes", 0L, hiddenEntry.getLong("visible"))
        assertTrue("A leading dot marks an entry hidden", hiddenEntry.getBoolean("hidden"))
        val linkEntry = listed.getValue("link")
        assertTrue("The real directory walk includes the symbolic link", Files.isSymbolicLink(link.toPath()))
        assertFalse("A link to a file is not walked as a folder", linkEntry.getBoolean("folder"))

        val hardAllocation = Os.lstat(hardA.path).st_blocks * 512
        assertEquals("Two names for one inode contribute its allocation only once", hardAllocation,
            listed.getValue("hard-a").getLong("bytes") + listed.getValue("hard-b").getLong("bytes"))
        val directoryEntry = listed.getValue("dir")
        assertTrue("A directory is marked as a folder", directoryEntry.getBoolean("folder"))
        assertEquals("A folder entry counts all descendants but not itself", 4L, directoryEntry.getLong("items"))
        assertEquals("Nested visible bytes exclude the hidden descendant",
            directoryEntry.getLong("bytes") - Os.lstat(File(directory, ".nested-hidden").path).st_blocks * 512,
            directoryEntry.getLong("visible"))
        val volume = result.getJSONObject("volume")
        assertEquals("Linux measurements have no synthetic volume name", "", volume.getString("name"))
        assertTrue("Volume capacity is nonnegative", volume.getLong("total") >= 0L)
        assertTrue("Volume availability is nonnegative", volume.getLong("available") >= 0L)
    }

    @Test
    fun boundsMissingPathsInterruptionsAndUnreadableFoldersAreExplicit() {
        val root = temporary.newFolder("bounds")
        File(root, "one").writeText("1", Charsets.UTF_8)
        File(root, "two").writeText("2", Charsets.UTF_8)

        val refused = measure(ask(listOf(root.path), limit = -1))
        assertEquals("A negative entry bound is refused", "Invalid measured entry limit", (refused.first as Outcome.Refused).why)
        assertTrue("A refused measurement stages no partial document", refused.second.isEmpty())
        val expired = document(ask(listOf(root.path), deadline = 0)).getJSONArray("folders").getJSONObject(0)
        assertTrue("A zero deadline truncates before reading children", expired.getBoolean("truncated"))
        assertFalse("An expired existing folder is not reported missing", expired.getBoolean("missing"))
        assertEquals("An expired walk lists no entries", 0, expired.getJSONArray("entries").length())
        assertEquals("An expired walk has zero items", 0L, expired.getLong("items"))

        val limited = document(ask(listOf(root.path), limit = 1)).getJSONArray("folders").getJSONObject(0)
        assertTrue("More children than the entry limit truncate the listing", limited.getBoolean("truncated"))
        assertEquals("Only the requested number of entries is listed", 1, limited.getJSONArray("entries").length())
        assertEquals("Truncating the listing does not stop the totals", 2L, limited.getLong("items"))
        val none = document(ask(listOf(root.path), limit = 0)).getJSONArray("folders").getJSONObject(0)
        assertEquals("A zero entry limit lists no entries but still measures both", 2L, none.getLong("items"))
        assertEquals("A zero entry limit produces an empty entry array", 0, none.getJSONArray("entries").length())

        val missingPath = File(root, "missing/deeper").path
        val multiple = document(ask(listOf(missingPath, root.path))).getJSONArray("folders")
        assertEquals("Each requested folder produces one result in request order", 2, multiple.length())
        val missing = multiple.getJSONObject(0)
        assertTrue("A nonexistent path is marked missing", missing.getBoolean("missing"))
        assertEquals("A missing path has no read error string", "", missing.getString("error"))
        assertEquals("A missing path retains its exact requested path", missingPath, missing.getString("path"))
        assertEquals("A readable second folder still follows a missing first folder", root.path,
            multiple.getJSONObject(1).getString("path"))
        val plain = document(ask(listOf(File(root, "one").path))).getJSONArray("folders").getJSONObject(0)
        assertFalse("A plain file is not reported as a missing folder", plain.getBoolean("missing"))
        assertEquals("A plain file's directory-stream error is reported", File(root, "one").path, plain.getString("error"))

        Thread.currentThread().interrupt()
        try {
            val cancelled = measure(ask(listOf(root.path)))
            assertEquals("An interrupted walk reports cancellation", "cancelled", (cancelled.first as Outcome.Refused).why)
            assertTrue("Cancellation publishes no partial measurement", cancelled.second.isEmpty())
        } finally {
            assertTrue("The test clears its deliberate interrupt", Thread.interrupted())
        }

        val blocked = File(root, "blocked")
        assertTrue("The unreadable fixture directory is created", blocked.mkdir())
        File(blocked, "inside").writeText("hidden", Charsets.UTF_8)
        assertTrue("The fixture becomes unreadable", blocked.setReadable(false, false))
        try {
            val guarded = document(ask(listOf(root.path))).getJSONArray("folders").getJSONObject(0)
            val blockedEntry = entries(guarded).getValue("blocked")
            assertTrue("An unreadable direct folder is guarded", blockedEntry.getBoolean("guarded"))
            assertEquals("An unreadable direct folder contributes no bytes", 0L, blockedEntry.getLong("bytes"))
            assertEquals("An unreadable direct folder contributes no visible bytes", 0L, blockedEntry.getLong("visible"))
            assertEquals("An unreadable direct folder is counted once", 1L, guarded.getLong("unreadable"))
        } finally {
            assertTrue("The fixture is readable again for cleanup", blocked.setReadable(true, false))
        }

        val parent = File(root, "parent")
        val deepBlocked = File(parent, "deep-blocked")
        assertTrue("A deeper unreadable fixture is created", deepBlocked.mkdirs())
        File(deepBlocked, "inside").writeText("hidden", Charsets.UTF_8)
        assertTrue("The deeper fixture becomes unreadable", deepBlocked.setReadable(false, false))
        try {
            val walked = document(ask(listOf(root.path))).getJSONArray("folders").getJSONObject(0)
            assertEquals("A directory that becomes unreadable below the root is counted once", 1L, walked.getLong("unreadable"))
            assertFalse("Its readable parent is not itself guarded", entries(walked).getValue("parent").getBoolean("guarded"))
        } finally {
            assertTrue("The deeper fixture is readable again for cleanup", deepBlocked.setReadable(true, false))
        }
    }

    @Test
    fun deadlinesStopDirectAndNestedWalksAtTheirExactBoundaries() {
        fun advanceDeadlineLater(): Thread = thread(name = "measure-deadline") {
            Thread.sleep(50)
            ShadowSystemClock.advanceBy(Duration.ofSeconds(120))
        }
        val direct = temporary.newFolder("deadline-direct")
        val top = File(direct, "top")
        assertTrue("The direct deadline fixture has a folder", top.mkdir())
        File(top, "not-read").writeText("value", Charsets.UTF_8)
        for (index in 0 until 4_000) File(direct, "file-$index").writeText("x", Charsets.UTF_8)
        var later = advanceDeadlineLater()
        val directResult = try {
            document(ask(listOf(direct.path))).getJSONArray("folders").getJSONObject(0)
        } finally {
            later.join(10_000)
        }
        assertFalse("The direct deadline clock thread finishes", later.isAlive)
        assertTrue("A deadline reached while measuring a folder truncates its walk", directResult.getBoolean("truncated"))
        assertEquals("A direct folder whose deadline expired has no measured descendants", 0L,
            entries(directResult).getValue("top").getLong("items"))

        val deep = temporary.newFolder("deadline-deep")
        val parent = File(deep, "parent")
        val pending = File(parent, "pending")
        assertTrue("The nested deadline fixture has a pending folder", pending.mkdirs())
        File(pending, "not-read").writeText("value", Charsets.UTF_8)
        for (index in 0 until 4_000) File(parent, "file-$index").writeText("x", Charsets.UTF_8)
        later = advanceDeadlineLater()
        val deepResult = try {
            document(ask(listOf(deep.path))).getJSONArray("folders").getJSONObject(0)
        } finally {
            later.join(10_000)
        }
        assertFalse("The nested deadline clock thread finishes", later.isAlive)
        assertTrue("A deadline reached with a pending nested folder truncates its walk", deepResult.getBoolean("truncated"))
        assertEquals("The pending folder is counted but its unread child is not", 4_001L,
            entries(deepResult).getValue("parent").getLong("items"))
    }

    @Test
    fun lowLevelTreeHelpersRetainPlatformFactsAndExactDocuments() {
        val root = temporary.newFolder("helpers")
        val file = File(root, "file")
        file.writeText("contents", Charsets.UTF_8)
        assertEquals("Joining paths uses the platform separator", File(root.path, "file").path, join(root.path, "file"))
        val only = children(root.path).single()
        assertEquals("Directory walking returns the child's bare name", "file", only.name)
        assertNotNull("A real child has an lstat result", only.status)
        assertFalse("A regular child is not hidden", only.hidden)
        assertFalse("A regular child is not a folder", only.folder)
        assertFalse("A regular child is not a link", only.link)
        val unknown = Child(".missing", null)
        assertTrue("A null-status child still derives its hidden flag", unknown.hidden)
        assertFalse("A null-status child is not assumed to be a folder", unknown.folder)
        assertFalse("A null-status child is not assumed to be a link", unknown.link)

        val total = Tally(bytes = 1, visible = 2, items = 3, unreadable = 4)
        total.add(Tally(bytes = 10, visible = 20, items = 30, unreadable = 40))
        assertEquals("Tally addition sums allocation", 11L, total.bytes)
        assertEquals("Tally addition sums visible bytes", 22L, total.visible)
        assertEquals("Tally addition sums items", 33L, total.items)
        assertEquals("Tally addition sums unreadable folders", 44L, total.unreadable)
        assertEquals("An opened folder's document retains every supplied field and default entry list",
            """{"path":"/p","error":"bad","missing":true,"truncated":true,"unreadable":44,"bytes":11,"visible":22,"items":33,"volume":"v","entries":[]}""",
            opened("/p", Doc.str("v"), "bad", missing = true, truncated = true, totals = total))
        assertEquals("An opened folder defaults to zero totals", 0L,
            JSONObject(opened("/p", Doc.str("v"), "", missing = false, truncated = false)).getLong("bytes"))
        val actualVolume = JSONObject(volume(root.path))
        assertTrue("A real folder supplies volume capacity", actualVolume.has("total"))
        val fallback = JSONObject(volume(File(root, "no/such/folder").path))
        assertTrue("A wholly missing path still returns a volume document", fallback.has("available"))
    }
}
