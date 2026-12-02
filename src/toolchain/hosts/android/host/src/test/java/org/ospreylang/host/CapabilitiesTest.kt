package org.ospreylang.host

import android.os.Handler
import android.os.Looper
import java.util.Collections
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLooper

@RunWith(RobolectricTestRunner::class)
class CapabilitiesTest {
    private fun ask(kind: String, ticket: String = "ticket", words: String = "") =
        Ask(Ask.CAPABILITIES.indexOf(kind) + 1L, ticket, listOf(AskField(1, 0L, words)))

    @Test
    fun documentsAndStagedSlicesPreserveEveryExactValue() {
        val quoted = Doc.quote("quote=\" slash=\\ controls=\n\r\t\b\u000C\u0001 unicode=Å")
        assertEquals("JSON quoting escapes quotes, slashes, every control, and retains Unicode",
            "\"quote=\\\" slash=\\\\ controls=\\n\\r\\t\\b\\f\\u0001 unicode=Å\"", quoted)
        assertEquals("A document retains member order and compact punctuation",
            """{"s":"x","a":[1,true,false],"empty":{},"n":-12}""",
            Doc.obj(listOf("s" to Doc.str("x"), "a" to Doc.arr(listOf(Doc.num(1), Doc.bool(true), Doc.bool(false))),
                "empty" to Doc.obj(emptyList()), "n" to Doc.num(-12))))
        assertEquals("An empty array is compact", "[]", Doc.arr(emptyList()))

        val staged = StagedSlices()
        staged.write("one", "first")
        staged.write("two", "second")
        staged.write("one", "third")
        val published = mutableListOf<Pair<String, String>>()
        staged.publish { key, value -> published.add(key to value) }
        assertEquals("Staged writes publish in insertion order, including repeated keys",
            listOf("one" to "first", "two" to "second", "one" to "third"), published)
        assertEquals("A bare chooser outcome retains its path", "/tmp/file", Outcome.Bare("/tmp/file").path)
        assertEquals("A refusal retains its reason", "why", Outcome.Refused("why").why)
        assertEquals("A done outcome retains compact text", "{}", Outcome.Done("{}").text)
    }

    @Test
    fun runnerCompletesOnMainAndPublishesOnlySuccessfulSlices() {
        val workerThreads = Collections.synchronizedList(mutableListOf<Thread>())
        val posted = AtomicInteger()
        val adapter = object : Adapter {
            override val kinds = setOf("store-read")
            override fun perform(ask: Ask, staged: StagedSlices, done: (Outcome) -> Unit) {
                workerThreads.add(Thread.currentThread())
                staged.write("staged", ask.text(1))
                done(when (ask.text(1)) {
                    "done" -> Outcome.Done("{\"ok\":true}")
                    "bare" -> Outcome.Bare("/picked")
                    else -> Outcome.Refused("no")
                })
                posted.incrementAndGet()
            }
        }
        val published = mutableListOf<Pair<String, String>>()
        val runner = Runner(listOf(adapter), Handler(Looper.getMainLooper())) { key, value ->
            published.add(key to value)
        }
        try {
            assertTrue("Cancellation is always a known capability", runner.knows("cancel"))
            assertTrue("A registered adapter kind is known", runner.knows("store-read"))
            assertFalse("An unregistered adapter kind is unknown", runner.knows("http"))
            var unknown: Outcome? = null
            runner.run(Ask(0L, "unknown", emptyList())) { unknown = it }
            assertEquals("An unknown capability is refused synchronously with its kind",
                "Unknown capability ", (unknown as Outcome.Refused).why)

            for ((words, expectedText) in listOf("done" to "{\"ok\":true}", "bare" to "/picked", "refused" to "no")) {
                val outcomes = Collections.synchronizedList(mutableListOf<Outcome>())
                val expectedPosts = posted.get() + 1
                runner.run(ask("store-read", ticket = words, words = words)) { outcome ->
                    assertEquals("Every adapter completion lands on Android's main looper",
                        Looper.getMainLooper(), Looper.myLooper())
                    outcomes.add(outcome)
                }
                val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(5)
                while (posted.get() < expectedPosts && System.nanoTime() < deadline) Thread.sleep(5)
                assertEquals("The adapter posted this completion before the main looper idles", expectedPosts, posted.get())
                ShadowLooper.idleMainLooper()
                val outcome = outcomes.single()
                when (words) {
                    "done" -> assertEquals("A successful completion retains its document", expectedText, (outcome as Outcome.Done).text)
                    "bare" -> assertEquals("A chooser completion retains its bare path", expectedText, (outcome as Outcome.Bare).path)
                    else -> assertEquals("A failed completion retains its refusal", expectedText, (outcome as Outcome.Refused).why)
                }
            }
            assertEquals("Only the successful completion publishes its staged write",
                listOf("staged" to "done"), published)
            assertEquals("All adapter work ran off the main thread", 3, workerThreads.size)
            workerThreads.forEach { assertNotSame("Capability work never runs on the test's main thread", Thread.currentThread(), it) }

            var cancelled: Outcome? = null
            runner.run(ask("cancel", words = "never-started")) { cancelled = it }
            assertEquals("Cancelling an absent ticket succeeds with an empty object", "{}",
                (cancelled as Outcome.Done).text)
        } finally {
            runner.close()
        }
    }

    private class HoldingAdapter : Adapter {
        override val kinds = setOf("store-read")
        private val entered = CountDownLatch(2)
        val calls = Collections.synchronizedList(mutableListOf<Triple<Ask, StagedSlices, (Outcome) -> Unit>>())

        override fun perform(ask: Ask, staged: StagedSlices, done: (Outcome) -> Unit) {
            calls.add(Triple(ask, staged, done))
            entered.countDown()
        }

        fun awaitCalls(count: Int) {
            val deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(5)
            while (calls.size < count && System.nanoTime() < deadline) Thread.sleep(5)
            assertEquals("The worker received every held request", count, calls.size)
        }

        fun awaitTwo() {
            assertTrue("Both replacement requests reach the worker", entered.await(5, TimeUnit.SECONDS))
        }
    }

    @Test
    fun replacementAndCancellationDiscardLateCompletionsAndTheirWrites() {
        val published = mutableListOf<Pair<String, String>>()
        val adapter = HoldingAdapter()
        val runner = Runner(listOf(adapter), Handler(Looper.getMainLooper())) { key, value -> published.add(key to value) }
        val completions = Collections.synchronizedList(mutableListOf<String>())
        try {
            runner.run(ask("store-read", ticket = "same", words = "old")) { completions.add("old") }
            adapter.awaitCalls(1)
            runner.run(ask("store-read", ticket = "same", words = "new")) { completions.add("new") }
            adapter.awaitTwo()
            adapter.calls[0].let { (ask, staged, done) ->
                staged.write("old", ask.text(1))
                done(Outcome.Done("old"))
            }
            adapter.calls[1].let { (ask, staged, done) ->
                staged.write("new", ask.text(1))
                done(Outcome.Done("new"))
            }
            ShadowLooper.idleMainLooper()
            assertEquals("A replaced request's late completion is discarded", listOf("new"), completions)
            assertEquals("A replaced request's staged slices are discarded", listOf("new" to "new"), published)

            runner.run(ask("store-read", ticket = "cancel-me", words = "cancelled")) { completions.add("cancelled") }
            adapter.awaitCalls(3)
            var cancelOutcome: Outcome? = null
            runner.run(ask("cancel", words = "cancel-me")) { cancelOutcome = it }
            assertEquals("Cancelling a live ticket completes the cancellation itself", "{}",
                (cancelOutcome as Outcome.Done).text)
            adapter.calls[2].let { (ask, staged, done) ->
                staged.write("cancelled", ask.text(1))
                done(Outcome.Done("cancelled"))
            }
            ShadowLooper.idleMainLooper()
            assertEquals("A cancelled request's late completion never reaches its caller", listOf("new"), completions)
            assertEquals("A cancelled request's late slices never publish", listOf("new" to "new"), published)
        } finally {
            runner.close()
        }
    }
}
