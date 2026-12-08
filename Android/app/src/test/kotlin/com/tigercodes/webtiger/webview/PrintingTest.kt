// Printing a page on Android (105 §3.6), with no WebView and nothing of the system's: what a
// page's print() says and how it is read; what the engine answers the core's ShowPrint, and
// when it says the print closed; and the app's printer, with a window of the test's in front.
package com.tigercodes.webtiger.webview

import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.EngineKind
import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.HostResponse
import com.tigercodes.webtiger.core.v1.LoginSet
import com.tigercodes.webtiger.core.v1.PrintAsked
import com.tigercodes.webtiger.core.v1.SavePdf
import com.tigercodes.webtiger.core.v1.ShowPrint
import com.tigercodes.webtiger.core.v1.WebViewCreate
import com.tigercodes.webtiger.core.v1.WebViewDestroy
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

private const val LOGIN_SET = "0f8b1c9e-2d47-4a6b-9c3e-5a1d7e8f9a0b"

class PrintingTest {
    private val pages = FakePages()
    private val core = ScriptedCore()

    /** What the engine leaves to run once its answer has gone, in order. */
    private val afterwards = ArrayList<() -> Unit>()
    private val engine = SystemWebViewEngine(pages, afterTheAnswer = { afterwards.add(it) }).also { it.attach(core) }

    private fun create(id: Long) = HostRequest(web_view_create = WebViewCreate(web_view_id = id, engine = EngineKind.ENGINE_KIND_CHROMIUM, login_set = LoginSet(id = LOGIN_SET)))

    private fun show(id: Long, jobName: String = "A long page") = HostRequest(show_print = ShowPrint(web_view_id = id, job_name = jobName))

    /** Each print the engine said closed, by its web view, and whether it printed. */
    private fun ended(): List<String> = core.reports.mapNotNull { event -> event.print_ended?.let { "${event.web_view_id} ${if (it.printed) "printed" else "not printed"}" } }

    private fun assertDone(response: HostResponse) {
        assertNull("expected an Ack, got ${response.error?.code}", response.error)
        assertNotNull(response.ack)
    }

    private fun assertRefused(code: String, response: HostResponse) {
        assertEquals(code, response.error?.code)
        assertNull(response.ack)
    }

    /** Runs what the engine left for after its answer. */
    private fun answerGone() {
        val left = afterwards.toList()
        afterwards.clear()
        left.forEach { it() }
    }

    /** A printer of the test's: shows every print it is asked for, or none, and keeps whom to tell when each closes. */
    private class Shows(private val shows: Boolean = true) : Printer {
        val closing = ArrayList<(Boolean) -> Unit>()

        override fun print(document: (String) -> PrintDocumentAdapter?, jobName: String, closed: (Boolean) -> Unit): Boolean {
            document(jobName)
            if (shows) closing.add(closed)
            return shows
        }
    }

    /** A document that lays out and writes nothing: nothing of the system's asks it to here. */
    private class Blank : PrintDocumentAdapter() {
        override fun onLayout(
            oldAttributes: PrintAttributes?,
            newAttributes: PrintAttributes?,
            cancellationSignal: CancellationSignal?,
            callback: LayoutResultCallback?,
            extras: Bundle?,
        ) = Unit

        override fun onWrite(
            pages: Array<out PageRange>?,
            destination: ParcelFileDescriptor?,
            cancellationSignal: CancellationSignal?,
            callback: WriteResultCallback?,
        ) = Unit
    }

    @Test
    fun aPagesPrintIsReadWithWhoseDocumentAskedAndNothingElseIs() {
        assertEquals(PrintAsked(origin = "https://shop.example.com", top_frame = true), PrintAsks.parse("print", "https://shop.example.com", mainFrame = true))
        assertEquals(PrintAsked(origin = "http://localhost:8080", top_frame = false), PrintAsks.parse("print", "http://localhost:8080", mainFrame = false))
        // A document with no origin of its own, a sandboxed frame's: "null", which is no site's.
        assertEquals("null", PrintAsks.parse("print", "null", mainFrame = false)?.origin)
        assertEquals("null", PrintAsks.parse("print", "", mainFrame = false)?.origin)
        // Anything but the word is nobody's ask.
        assertNull(PrintAsks.parse("", "https://shop.example.com", mainFrame = true))
        assertNull(PrintAsks.parse("Print", "https://shop.example.com", mainFrame = true))
        assertNull(PrintAsks.parse("print ", "https://shop.example.com", mainFrame = true))
        // The word read is the word the script says, by the ear it takes out of the page.
        assertTrue(PrintAsks.SCRIPT.contains("tell.postMessage('${PrintAsks.WORD}')"))
        assertTrue(PrintAsks.SCRIPT.contains("delete window.${PrintAsks.NAME};"))
    }

    @Test
    fun withNothingOfTheSystemsAPrintIsShownAndSaidClosedWithoutPrintingOnceTheAnswerHasGone() =
        runTest {
            assertRefused("webview.unknown", engine.answer(show(4)))
            assertDone(engine.answer(create(4)))

            assertDone(engine.answer(show(4)))
            assertEquals("nothing is said before the answer has gone", emptyList<String>(), ended())
            answerGone()
            assertEquals(listOf("4 not printed"), ended())
            assertEquals("nothing was asked of the page", emptyList<String>(), pages.made.single().documentsAsked)
        }

    @Test
    fun aPrintTheSystemShowsIsSaidClosedWhenItClosesEvenWhereItsWebViewHasGone() =
        runTest {
            val printer = Shows()
            engine.printer = printer
            assertDone(engine.answer(create(4)))
            assertDone(engine.answer(create(5)))

            assertDone(engine.answer(show(4, "Boarding pass")))
            // A private window's job has no name of the page's (105 D3): the printer gives one.
            assertDone(engine.answer(show(5, "")))
            assertEquals("each page's own document, under its job's name", listOf("Boarding pass"), pages.made[0].documentsAsked)
            assertEquals(listOf(""), pages.made[1].documentsAsked)
            answerGone()
            assertEquals("nothing is said while they are open", emptyList<String>(), ended())

            printer.closing[0](true)
            assertDone(engine.answer(HostRequest(web_view_destroy = WebViewDestroy(web_view_id = 5))))
            printer.closing[1](false)
            assertEquals(listOf("4 printed", "5 not printed"), ended())
        }

    @Test
    fun aPrintTheSystemCannotShowIsRefusedAndAPdfIsNotTheAdaptersToMake() =
        runTest {
            engine.printer = Shows(shows = false)
            assertDone(engine.answer(create(4)))
            assertRefused("print.failed", engine.answer(show(4)))
            answerGone()
            assertEquals(emptyList<String>(), ended())
            // Save as PDF is the system's printing's on Android (105 D4): the core never asks.
            assertRefused("host.unsupported", engine.answer(HostRequest(save_pdf = SavePdf(download_id = 1, web_view_id = 4, file_name = "A long page.pdf"))))
        }

    @Test
    fun theAppsPrinterSaysEachPrintClosedOnceTheWindowIsInFrontAgainAsItsJobSays() {
        val printer = AppPrinter("WebTiger")
        val documents = ArrayList<String>()
        val started = ArrayList<String>()
        // Whether each job was printed, as the system says when it is asked.
        val printedJobs = listOf(true, false)
        printer.starter = { _, name ->
            val job = started.size
            started.add(name)
            val printed: () -> Boolean = { printedJobs[job] }
            printed
        }
        val closed = ArrayList<String>()

        assertTrue(printer.print({ documents.add(it); Blank() }, "A long page") { closed.add("first ${if (it) "printed" else "not printed"}") })
        // A private window's job is named by the app (105 D3), never by its page.
        assertTrue(printer.print({ documents.add(it); Blank() }, "") { closed.add("second ${if (it) "printed" else "not printed"}") })
        assertEquals(listOf("A long page", "WebTiger"), documents)
        assertEquals(listOf("A long page", "WebTiger"), started)
        assertEquals("nothing is said while the system's printing is in front", emptyList<String>(), closed)

        printer.printingClosed()
        assertEquals(listOf("first printed", "second not printed"), closed)
        printer.printingClosed()
        assertEquals("each is said once", 2, closed.size)
    }

    @Test
    fun theAppsPrinterRefusesWhereItHasNoWindowOrNoDocumentOrNoJobIsMade() {
        val printer = AppPrinter("WebTiger")
        var documents = 0
        val blank = { _: String ->
            documents += 1
            Blank()
        }
        // With no window, nothing is made, and nothing started.
        assertFalse(printer.print(blank, "A long page") { fail("never shown") })
        assertEquals(0, documents)

        var starts = 0
        printer.starter = { _, _ ->
            starts += 1
            null
        }
        // A page with no WebView has no document: nothing is started.
        assertFalse(printer.print({ null }, "A long page") { fail("never shown") })
        assertEquals(0, starts)
        // The system made no job: no printing on the device, or its screen would not start.
        assertFalse(printer.print(blank, "A long page") { fail("never shown") })
        assertEquals(1, starts)
        printer.printingClosed()
    }
}
