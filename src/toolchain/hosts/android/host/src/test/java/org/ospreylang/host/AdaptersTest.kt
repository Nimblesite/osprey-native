package org.ospreylang.host

import android.content.Intent
import com.sun.net.httpserver.HttpServer
import java.io.File
import java.net.InetSocketAddress
import java.nio.charset.StandardCharsets
import java.util.Collections
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

@RunWith(RobolectricTestRunner::class)
class AdaptersTest {
    @get:Rule
    val temporary = TemporaryFolder()

    private fun ask(kind: String, vararg fields: AskField) =
        Ask(Ask.CAPABILITIES.indexOf(kind) + 1L, "ticket", fields.toList())

    private fun text(field: Long, value: String) = AskField(field, 0L, value)
    private fun number(field: Long, value: Long) = AskField(field, value, "")

    private fun perform(adapter: Adapter, ask: Ask): Pair<Outcome, List<Pair<String, String>>> {
        val staged = StagedSlices()
        var answer: Outcome? = null
        adapter.perform(ask, staged) { answer = it }
        val writes = mutableListOf<Pair<String, String>>()
        staged.publish { key, value -> writes.add(key to value) }
        return (answer ?: error("The adapter must complete synchronously")) to writes
    }

    private fun refused(adapter: Adapter, ask: Ask): String {
        val outcome = perform(adapter, ask).first
        assertTrue("A refused ask must carry its reason", outcome is Outcome.Refused)
        return (outcome as Outcome.Refused).why
    }

    @Test
    fun storeReadsListsAndDeletesOnlyBoundedNamesInsideItsRoot() {
        val root = temporary.newFolder("store")
        val adapter = StoreAdapter(root)
        assertEquals("The store advertises exactly its four operations",
            setOf("store-read", "store-write", "store-list", "store-delete"), adapter.kinds)
        val nested = File(root, "folder/nested")
        assertTrue("The fixture's nested directory is created", nested.mkdirs())
        File(nested, "b.txt").writeText("bravo", Charsets.UTF_8)
        File(nested, "a.txt").writeText("a\nb", Charsets.UTF_8)
        File(root, "top.txt").writeText("top", Charsets.UTF_8)

        val missing = perform(adapter, ask("store-read", text(1, "absent"), number(2, 10), text(3, "read")))
        assertEquals("A missing store file reports found=false without staging a value",
            """{"found":false}""", (missing.first as Outcome.Done).text)
        assertTrue("A missing store file has no text to stage", missing.second.isEmpty())

        for ((name, expected) in listOf("folder/nested/a.txt" to "a\nb", "folder//nested//a.txt" to "a\nb")) {
            val result = perform(adapter, ask("store-read", text(1, name), number(2, 100), text(3, "document")))
            assertEquals("An existing store file reports found=true", """{"found":true}""", (result.first as Outcome.Done).text)
            assertEquals("The store stages the file's exact UTF-8 text under the requested key",
                listOf("document" to expected), result.second)
        }
        assertEquals("A file exactly at its byte limit is accepted", "top",
            perform(adapter, ask("store-read", text(1, "top.txt"), number(2, 3), text(3, "s"))).second.single().second)
        assertEquals("A file beyond its byte limit is refused with both sizes", "3 bytes exceeds the 2 byte limit",
            refused(adapter, ask("store-read", text(1, "top.txt"), number(2, 2), text(3, "s"))))
        for (limit in listOf(-1L, Int.MAX_VALUE.toLong())) {
            assertEquals("Negative and unrepresentable file limits are refused", "Invalid file byte limit",
                refused(adapter, ask("store-read", text(1, "top.txt"), number(2, limit), text(3, "s"))))
        }
        for (name in listOf("", "/absolute", "../escape", "folder/../../escape")) {
            assertEquals("Every empty, absolute, or parent-escaping store name is rejected", "Invalid store name",
                refused(adapter, ask("store-read", text(1, name), number(2, 20), text(3, "s"))))
        }
        assertEquals("A store write with an invalid name fails before any native store access", "Invalid store name",
            refused(adapter, ask("store-write", text(1, "../escape"), text(2, "never written"))))

        val listed = perform(adapter, ask("store-list", text(1, "folder/nested")))
        assertEquals("Directory names are returned in lexical order", """{"names":["a.txt","b.txt"]}""",
            (listed.first as Outcome.Done).text)
        for (name in listOf("not-there", "top.txt")) {
            val empty = perform(adapter, ask("store-list", text(1, name)))
            assertEquals("A missing folder or plain file lists no child names", """{"names":[]}""",
                (empty.first as Outcome.Done).text)
        }
        assertEquals("Deleting a file returns an empty result object", "{}",
            (perform(adapter, ask("store-delete", text(1, "top.txt"))).first as Outcome.Done).text)
        assertFalse("The deleted store file no longer exists", File(root, "top.txt").exists())
        assertEquals("Deleting an absent file is still an empty successful result", "{}",
            (perform(adapter, ask("store-delete", text(1, "top.txt"))).first as Outcome.Done).text)
    }

    @Test
    fun httpUsesRealLoopbackRequestsAndBoundsBodiesAndMetadata() {
        val requests = Collections.synchronizedList(mutableListOf<Triple<String, String, String>>())
        val server = HttpServer.create(InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/") { exchange ->
            val requestBody = exchange.requestBody.readBytes().toString(StandardCharsets.UTF_8)
            requests.add(Triple(exchange.requestMethod, exchange.requestHeaders.getFirst("X-Request") ?: "", requestBody))
            when (exchange.requestURI.path) {
                "/redirect" -> {
                    exchange.responseHeaders.add("Location", "/ok")
                    exchange.sendResponseHeaders(302, -1)
                }
                "/large" -> {
                    val body = "abcdef".toByteArray(StandardCharsets.UTF_8)
                    exchange.sendResponseHeaders(200, body.size.toLong())
                    exchange.responseBody.use { it.write(body) }
                }
                "/headers" -> {
                    for (index in 0 until 101) exchange.responseHeaders.add("X-H-$index", "v")
                    exchange.sendResponseHeaders(200, -1)
                }
                else -> {
                    val status = if (exchange.requestURI.path == "/error") 418 else 201
                    val body = (if (status == 418) "teapot" else "héllo").toByteArray(StandardCharsets.UTF_8)
                    exchange.responseHeaders.add("X-Reply", "yes")
                    exchange.sendResponseHeaders(status, body.size.toLong())
                    exchange.responseBody.use { it.write(body) }
                }
            }
            exchange.close()
        }
        server.start()
        try {
            val adapter = HttpAdapter()
            assertEquals("HTTP is the adapter's only kind", setOf("http"), adapter.kinds)
            val base = "http://127.0.0.1:${server.address.port}"
            val ok = perform(adapter, ask("http", text(1, "POST"), text(2, "$base/ok"),
                text(3, "X-Request"), text(3, "exact"), text(4, "payload"), number(5, 100), number(6, 5_000), text(7, "body")))
            val okJson = JSONObject((ok.first as Outcome.Done).text)
            assertEquals("The real server's status is returned", 201, okJson.getInt("status"))
            assertEquals("The exact decoded response body is staged", listOf("body" to "héllo"), ok.second)
            val headers = okJson.getJSONArray("headers")
            val rendered = (0 until headers.length()).map { headers.getString(it) }
            assertEquals("Response header records are sorted", rendered.sorted(), rendered)
            assertTrue("Response header names are lowercase and values retained",
                rendered.contains("""{"name":"x-reply","value":"yes"}"""))
            assertEquals("The real server received the method, header, and request body",
                listOf(Triple("POST", "exact", "payload")), requests)

            val defaulted = perform(adapter, ask("http", text(2, "$base/ok"), number(5, 100), number(6, 5_000), text(7, "b")))
            assertEquals("An empty request method defaults to GET", "GET", requests.last().first)
            assertEquals("A bodyless request sends no bytes", "", requests.last().third)
            assertEquals("The default-method response is staged", "héllo", defaulted.second.single().second)

            val error = perform(adapter, ask("http", text(2, "$base/error"), number(5, 100), number(6, 5_000), text(7, "b")))
            assertEquals("An HTTP error status is a result rather than a transport refusal", 418,
                JSONObject((error.first as Outcome.Done).text).getInt("status"))
            assertEquals("An HTTP error response reads its error stream", listOf("b" to "teapot"), error.second)
            val redirect = perform(adapter, ask("http", text(2, "$base/redirect"), number(5, 100), number(6, 5_000), text(7, "b")))
            assertEquals("Redirects are not followed", 302, JSONObject((redirect.first as Outcome.Done).text).getInt("status"))
            assertEquals("A redirect with no body stages empty text", listOf("b" to ""), redirect.second)
            assertEquals("Oversized responses are refused at the first byte beyond the limit", "4 bytes exceeds the 3 byte limit",
                refused(adapter, ask("http", text(2, "$base/large"), number(5, 3), number(6, 5_000), text(7, "b"))))
            assertEquals("Response metadata is capped at one hundred records", "The response metadata exceeds its limit",
                refused(adapter, ask("http", text(2, "$base/headers"), number(5, 10), number(6, 5_000), text(7, "b"))))
            for (limit in listOf(-1L, Int.MAX_VALUE.toLong())) {
                assertEquals("Invalid response limits never open a connection", "Invalid response byte limit",
                    refused(adapter, ask("http", text(2, "$base/ok"), number(5, limit), number(6, 1), text(7, "b"))))
            }
            for (url in listOf("http://example.com/", "ftp://127.0.0.1/file")) {
                assertEquals("Only HTTPS or loopback HTTP URLs are permitted",
                    "Only https URLs, or http on this machine, are allowed",
                    refused(adapter, ask("http", text(2, url), number(5, 10), number(6, 1), text(7, "b"))))
            }
        } finally {
            server.stop(0)
        }
    }

    @Test
    fun hostCallsChooseAndImportedTextHaveExactPlatformBehaviour() {
        val context = RuntimeEnvironment.getApplication()
        val host = HostCallAdapter(context)
        assertEquals("Host calls and chooser kinds are exact", setOf("host-call"), host.kinds)
        assertEquals("The wrong host-call namespace is refused", "This host answers no apple host-calls",
            refused(host, ask("host-call", text(1, "apple"), text(2, "clipboard"))))
        assertEquals("An unknown host-call is refused by name", "This host answers no teleport host-call",
            refused(host, ask("host-call", text(1, "android"), text(2, "teleport"))))
        assertEquals("open-url requires a URL pair", "open-url has no valid url",
            refused(host, ask("host-call", text(1, "android"), text(2, "open-url"))))
        assertEquals("Only secure pages may be opened", "Only https URLs open",
            refused(host, ask("host-call", text(1, "android"), text(2, "open-url"), text(3, "http://example.com"))))
        val opened = perform(host, ask("host-call", text(1, "android"), text(2, "open-url"), text(3, "https://example.com/a?b=c")))
        assertEquals("A secure page returns an empty result", "{}", (opened.first as Outcome.Done).text)
        val intent = shadowOf(context).nextStartedActivity
        assertNotNull("A secure page starts an Android activity", intent)
        assertEquals("The browser intent uses ACTION_VIEW", Intent.ACTION_VIEW, intent.action)
        assertEquals("The browser intent retains the complete URL", "https://example.com/a?b=c", intent.dataString)
        assertTrue("The browser intent can leave the host task", intent.flags and Intent.FLAG_ACTIVITY_NEW_TASK != 0)

        val clipboardFields = arrayOf(text(1, "android"), text(2, "clipboard"))
        val empty = perform(host, ask("host-call", *clipboardFields))
        assertEquals("An empty clipboard reads as empty text", """{"text":""}""", (empty.first as Outcome.Done).text)
        val written = perform(host, ask("host-call", *clipboardFields, text(3, "copied words")))
        assertEquals("Writing clipboard text returns an empty result", "{}", (written.first as Outcome.Done).text)
        val read = perform(host, ask("host-call", *clipboardFields))
        assertEquals("The clipboard returns the exact text just written", """{"text":"copied words"}""",
            (read.first as Outcome.Done).text)

        var launched: Ask? = null
        val choose = ChooseAdapter { asked, done ->
            launched = asked
            done(Outcome.Bare("/imports/picked.txt"))
        }
        assertEquals("The chooser advertises its one kind", setOf("choose-file"), choose.kinds)
        assertEquals("A chooser without types is refused", "choose-file has no valid types",
            refused(choose, ask("choose-file")))
        val chosenAsk = ask("choose-file", text(1, "txt"), text(1, "md"))
        val chosen = perform(choose, chosenAsk)
        assertSame("The chooser receives the original ask", chosenAsk, launched)
        assertEquals("The chooser's bare path is preserved", "/imports/picked.txt", (chosen.first as Outcome.Bare).path)

        val imports = temporary.newFolder("imports")
        File(imports, "one.txt").writeText("one", Charsets.UTF_8)
        File(imports, "two.txt").writeText("twø", Charsets.UTF_8)
        val reader = ReadTextsAdapter(imports)
        assertEquals("Imported text reading has one kind", setOf("read-texts"), reader.kinds)
        val files = perform(reader, ask("read-texts", text(1, File(imports, "one.txt").path),
            text(1, File(imports, "two.txt").path), number(2, 4), text(3, "joined")))
        assertEquals("Reading imports returns an empty object", "{}", (files.first as Outcome.Done).text)
        assertEquals("Multiple imports are joined in request order with one newline", listOf("joined" to "one\ntwø"), files.second)
        assertEquals("An imported file beyond the limit is refused", "4 bytes exceeds the 3 byte limit",
            refused(reader, ask("read-texts", text(1, File(imports, "two.txt").path), number(2, 3), text(3, "x"))))
        val outside = temporary.newFile("outside.txt")
        outside.writeText("secret", Charsets.UTF_8)
        for (path in listOf(outside.path, imports.path, File(imports, "missing.txt").path)) {
            val why = refused(reader, ask("read-texts", text(1, path), number(2, 100), text(3, "x")))
            if (path.endsWith("missing.txt")) assertEquals("A missing import reports its real canonical file failure",
                "${File(path).canonicalPath} (No such file or directory)", why)
            else assertTrue("A file outside the import directory is refused: $why", why.endsWith("is outside the host's files"))
        }
        assertEquals("Invalid import byte limits are refused", "Invalid file byte limit",
            refused(reader, ask("read-texts", text(1, File(imports, "one.txt").path), number(2, -1), text(3, "x"))))
    }
}
