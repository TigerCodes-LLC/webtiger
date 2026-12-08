// The adapter suite's System WebView run, for printing (105 §3.6). What a page's own print()
// says, from its top frame and from each of its frames, with whose document called it; that the
// page sees print() as a function of its own, and nothing of the adapter's; and what the engine
// answers the core's print with nothing of the system's, as fake mode's engine and every engine a
// test makes have. The system's printing itself is another app's screen, which no test shows
// (105 §8). The test site answers by two names, 127.0.0.1 and localhost: two sites, to an engine.
package com.tigercodes.webtiger.webview

import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.ShowPrint
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

internal class SystemWebViewPrintTest : AdapterTestCase() {
    /** What a web view's pages asked by print(), in order: the origin of the document that called it, and whether it is the page's own or a frame's. */
    private fun asks(id: Long = 1): List<String> = reports(id).mapNotNull { it.print_asked }.map { "${it.origin} ${if (it.top_frame) "top" else "frame"}" }

    /** The prints shown for a web view's page that have been closed, in order. */
    private fun closings(id: Long = 1): List<String> = reports(id).mapNotNull { it.print_ended }.map { if (it.printed) "printed" else "not printed" }

    /** The page's own origin, as an origin is written. */
    private val origin: String get() = site.url("/").trimEnd('/')

    /** /prints in web view 1, with its three frames loaded. */
    private fun printsPage() {
        create(1)
        load(1, site.url("/prints"))
        await(1, "the page and its three frames") { finished(it) && hasTitle("Prints ready")(it) }
    }

    private fun showPrint(id: Long) = answer(HostRequest(show_print = ShowPrint(web_view_id = id, job_name = "Prints")))

    @Test
    fun aPagesOwnPrintIsSaidWithTheOriginOfTheDocumentThatCalledIt() {
        printsPage()

        // The page's top frame.
        run(1, "print()")
        await(1, "the page's ask") { asks().size == 1 }
        assertEquals(listOf("$origin top"), asks())

        // A frame of its own origin; one of another (the same server by its other name); and
        // one sandboxed, whose document has no origin of its own: no site's.
        for ((frame, said) in listOf("same" to "$origin frame", "other" to "http://localhost:${site.port} frame", "boxed" to "null frame")) {
            val before = asks().size
            run(1, "ask('$frame')")
            await(1, "the $frame frame's ask") { asks().size == before + 1 }
            assertEquals("the $frame frame", said, asks().last())
        }

        // Pressed with a finger, as a person presses the page's own button: the same.
        tap(1, "print")
        await(1, "the button's ask") { asks().size == 5 }
        assertEquals("$origin top", asks().last())
        assertTrue("nothing is shown that the core did not ask for", closings().isEmpty())
    }

    @Test
    fun aPageSeesPrintAsAFunctionOfItsOwnAndNothingOfTheAdapters() {
        printsPage()
        // print() is a function, called print, that takes nothing and gives nothing back; and the
        // page is given no ear of the adapter's to call.
        assertEquals(
            "\"function print 0 undefined undefined\"",
            run(1, "return [typeof print, print.name, print.length, String(print()), typeof window.${PrintAsks.NAME}].join(' ')"),
        )
    }

    @Test
    fun aPrintWithNothingOfTheSystemsIsAnsweredAsShownAndSaidClosedWithoutPrinting() {
        printsPage()
        assertNull("the engine shows nothing of the system's unless the app gives it", onMain { engine.printer })

        assertNotNull("answered as shown", showPrint(1).ack)
        await(1, "the print's closing") { closings().isNotEmpty() }
        assertEquals(listOf("not printed"), closings())
        assertTrue("the core's print is no ask of the page's", asks().isEmpty())
    }

    @Test
    fun aPrintForAWebViewThereIsNoneOfIsRefused() {
        assertEquals("webview.unknown", showPrint(99).error?.code)
    }
}
