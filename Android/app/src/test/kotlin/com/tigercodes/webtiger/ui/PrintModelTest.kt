// Printing the page the window shows (105), against a scripted core: Print… can be chosen where
// the core says the page may be printed now, and asks for the page the window shows, a Preview's
// while there is one. The command bar offers it there, and Ctrl+P asks for it, as on a desktop.
package com.tigercodes.webtiger.ui

import androidx.compose.ui.input.key.Key
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PrintModelTest {
    private suspend fun TestScope.opened(core: ScriptedCore): BrowserModel = BrowserModel(unconfinedSession(core)).also { it.open() }

    /** The window with tab 2 in front, and a Preview of tab 7 over it where asked: whether the page it shows may be printed now, as the core says. */
    private fun window(printable: Boolean, preview: Boolean = false): WindowSnapshot =
        WindowSnapshot(
            window_id = 1,
            tab = TabView(tab_id = 2, web_view_id = 5, title = "A long page"),
            preview = TabView(tab_id = 7, web_view_id = 8, title = "Your order").takeIf { preview },
            printable = printable,
        )

    /** The tabs the window asked to have printed, in order. */
    private fun printed(core: ScriptedCore): List<Long> = core.requests.mapNotNull { it.print_page }.map { it.tab_id }

    @Test
    fun thePageIsPrintedWhereTheCoreSaysItMayBeNow() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            core.emit(window(printable = false), subscription = 3)
            assertFalse("a page the core says may not be printed: an empty tab's, or a window's that is printing", model.canPrint)
            model.printThePage()
            assertEquals("nothing is asked of the core", emptyList<Long>(), printed(core))

            core.emit(window(printable = true), subscription = 3)
            assertTrue(model.canPrint)
            model.printThePage()
            assertEquals(listOf(2L), printed(core))
        }

    @Test
    fun whileAPreviewIsShownItsPageIsTheOnePrinted() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            core.emit(window(printable = true, preview = true), subscription = 3)
            model.printThePage()
            assertEquals("the page the window shows: the Preview's (100 D9)", listOf(7L), printed(core))
        }

    @Test
    fun theCommandBarOffersPrintWhereThePageMayBePrintedAndCtrlPAsksForIt() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            core.emit(window(printable = false), subscription = 3)
            assertFalse("not where the page may not be printed", model.barCommands().any { it.name == "page.print" })

            core.emit(window(printable = true), subscription = 3)
            val print = model.barCommands().single { it.name == "page.print" }
            assertEquals(R.string.print_print, print.words)
            assertFalse("no Save as PDF of the window's own: the system's printing has it (105 D4)", model.barCommands().any { it.name == "page.save_pdf" })
            print.action()
            assertEquals(listOf(2L), printed(core))

            assertEquals(KeyCommand.Print, keyCommand(Key.P, ctrl = true, shift = false, alt = false, meta = false))
            model.perform(KeyCommand.Print, openLocation = {}, showHistory = {})
            assertEquals(listOf(2L, 2L), printed(core))
        }
}
