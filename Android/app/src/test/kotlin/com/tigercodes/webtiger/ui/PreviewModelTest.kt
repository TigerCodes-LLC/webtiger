// A window's Preview (100), against a scripted core: the window says it as the core last did;
// sends the page's commands, its zoom, its find and the answer to its question to it while it
// is shown, and to the tab in front otherwise; draws it as a sheet where it has no room for a
// panel; and asks the core to keep it or to close it, for the window, only while there is one.
package com.tigercodes.webtiger.ui

import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.DialogKind
import com.tigercodes.webtiger.core.v1.DialogPrompt
import com.tigercodes.webtiger.core.v1.DownloadPrompt
import com.tigercodes.webtiger.core.v1.FindView
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.NavigationCommand
import com.tigercodes.webtiger.core.v1.PromptView
import com.tigercodes.webtiger.core.v1.TabView
import com.tigercodes.webtiger.core.v1.WindowSnapshot
import com.tigercodes.webtiger.core.v1.ZoomChange
import com.tigercodes.webtiger.core.v1.ZoomView
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PreviewModelTest {
    private suspend fun TestScope.opened(core: ScriptedCore): BrowserModel = BrowserModel(unconfinedSession(core)).also { it.open() }

    /**
     * The window with its Site in front, at rest with nowhere to go back to; and over it, when
     * asked for, a Preview that is loading and has somewhere to go back to. `change` changes
     * what is said of either.
     */
    private fun window(preview: Boolean, change: (WindowSnapshot) -> WindowSnapshot = { it }): WindowSnapshot =
        change(
            WindowSnapshot(
                window_id = 1,
                tab =
                    TabView(
                        tab_id = 2,
                        web_view_id = 5,
                        title = "Mail",
                        load_state = LoadState.LOAD_STATE_IDLE,
                        zoom = ZoomView(percent = 100, can_zoom_in = true, can_zoom_out = true),
                    ),
                preview =
                    TabView(
                        tab_id = 7,
                        web_view_id = 8,
                        title = "Your order",
                        can_go_back = true,
                        load_state = LoadState.LOAD_STATE_LOADING,
                        zoom = ZoomView(percent = 125, can_zoom_in = true, can_zoom_out = true),
                    ).takeIf { preview },
            ),
        )

    /** Each command the model sent, by its tab. */
    private fun commands(core: ScriptedCore): List<String> = core.requests.mapNotNull { it.tab_command }.map { "${it.tab_id} ${it.command}" }

    /** Each change of zoom the model asked for, by its tab. */
    private fun zooms(core: ScriptedCore): List<String> = core.requests.mapNotNull { it.zoom_page }.map { "${it.tab_id} ${it.change}" }

    /** Each find the model asked for, by its tab and its text. */
    private fun finds(core: ScriptedCore): List<String> = core.requests.mapNotNull { it.find_in_page }.map { "${it.tab_id} ${it.text.ifEmpty { "(stop)" }}" }

    /** Each answer the model gave, by its tab and its prompt. */
    private fun answers(core: ScriptedCore): List<String> = core.requests.mapNotNull { it.answer_prompt }.map { "${it.tab_id} ${it.prompt_id}" }

    @Test
    fun thePagesCommandsAndZoomGoToThePreviewWhileItIsShownAndToTheTabInFrontOtherwise() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            core.emit(window(preview = true), subscription = 3)

            assertEquals("Your order", model.preview?.title)
            assertEquals("the tab in front is the Site's still", "Mail", model.tab.title)
            assertEquals(7L, model.pageShown.tab_id)
            assertTrue("Back is the Preview's", model.pageShown.can_go_back)
            assertTrue("and so is Stop", model.pageShownIsLoading)
            model.perform(NavigationCommand.NAVIGATION_COMMAND_BACK)
            assertEquals(listOf("7 ${NavigationCommand.NAVIGATION_COMMAND_BACK}"), commands(core))
            // Zoom too: the level said is the Preview's page's, and a change is asked of its tab.
            assertEquals(125, model.zoom?.percent)
            model.zoom(ZoomChange.ZOOM_CHANGE_IN)
            assertEquals(listOf("7 ${ZoomChange.ZOOM_CHANGE_IN}"), zooms(core))

            // Gone: the commands are the tab's again.
            core.emit(window(preview = false), subscription = 3)
            assertNull(model.preview)
            assertEquals(2L, model.pageShown.tab_id)
            assertFalse(model.pageShown.can_go_back)
            assertFalse(model.pageShownIsLoading)
            assertEquals(100, model.zoom?.percent)
            model.perform(NavigationCommand.NAVIGATION_COMMAND_RELOAD)
            assertEquals("2 ${NavigationCommand.NAVIGATION_COMMAND_RELOAD}", commands(core).last())
            model.zoom(ZoomChange.ZOOM_CHANGE_OUT)
            assertEquals("2 ${ZoomChange.ZOOM_CHANGE_OUT}", zooms(core).last())
        }

    @Test
    fun theFindIsInThePageShownAndStopsWhenAPreviewComesOrGoes() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            core.emit(window(preview = false), subscription = 3)
            model.openFind()
            model.find("order")
            assertEquals(listOf("2 order"), finds(core))

            // A Preview comes: the find stops in the Site's page, and the bar closes.
            core.emit(window(preview = true), subscription = 3)
            assertFalse("the bar closed", model.isFinding)
            assertEquals(listOf("2 order", "2 (stop)"), finds(core))

            // Found in the Preview's page: asked of its tab, and what is said is its own.
            model.openFind()
            model.find("order")
            assertEquals("7 order", finds(core).last())
            core.emit(
                window(preview = true) { said ->
                    said.copy(
                        tab = said.tab?.copy(find = FindView(text = "order", answered = true)),
                        preview = said.preview?.copy(find = FindView(text = "order", answered = true, found = true, counted = true, matches = 3, current = 1)),
                    )
                },
                subscription = 3,
            )
            assertEquals("the Preview's, and not the Site's (not found)", BrowserModel.FindOutcome.Match(current = 1, of = 3), model.findOutcome)
            assertTrue("the same Preview: the bar stays", model.isFinding)

            // Gone: the find stops in the Preview's tab, and the bar closes.
            core.emit(window(preview = false), subscription = 3)
            assertFalse(model.isFinding)
            assertEquals(listOf("2 order", "2 (stop)", "7 order", "7 (stop)"), finds(core))
        }

    @Test
    fun theQuestionShownIsThePreviewsAndIsAnsweredForItsTab() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            // The Site's page says something, and waits; the Preview's offers a file.
            val fromTheSite = PromptView(prompt_id = 4, dialog = DialogPrompt(site = "mail.example.com", kind = DialogKind.DIALOG_KIND_ALERT, message = "From the Site"))
            val aFile = PromptView(prompt_id = 9, download = DownloadPrompt(site = "shop.example.net", file_name = "Order.pdf"))
            core.emit(window(preview = true) { it.copy(tab = it.tab?.copy(prompt = fromTheSite), preview = it.preview?.copy(prompt = aFile)) }, subscription = 3)
            assertEquals("the Preview's question is the one shown", 9L, model.prompt?.prompt_id)
            model.answerPrompt(allow = true)
            assertEquals("answered for the Preview's tab", listOf("7 9"), answers(core))

            // The Preview's page says something in its turn.
            val fromThePreview = PromptView(prompt_id = 10, dialog = DialogPrompt(site = "shop.example.net", kind = DialogKind.DIALOG_KIND_CONFIRM, message = "From the Preview"))
            core.emit(window(preview = true) { it.copy(tab = it.tab?.copy(prompt = fromTheSite), preview = it.preview?.copy(prompt = fromThePreview)) }, subscription = 3)
            assertEquals(10L, model.prompt?.prompt_id)

            // Gone: the Site's question is the one shown, and is answered for its tab.
            core.emit(window(preview = false) { it.copy(tab = it.tab?.copy(prompt = fromTheSite)) }, subscription = 3)
            assertEquals(4L, model.prompt?.prompt_id)
            model.answerPrompt(allow = true)
            assertEquals(listOf("7 9", "2 4"), answers(core))
        }

    @Test
    fun thePreviewIsASheetWhereTheWindowHasNoRoomForAPanel() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            // A phone's window: no room for a sidebar, nor for a panel. Its bar asks what the
            // Site's page asks.
            model.hasRoomForSidebar = false
            val fromTheSite = PromptView(prompt_id = 4, dialog = DialogPrompt(site = "mail.example.com", kind = DialogKind.DIALOG_KIND_ALERT, message = "From the Site"))
            core.emit(window(preview = false) { it.copy(tab = it.tab?.copy(prompt = fromTheSite)) }, subscription = 3)
            assertFalse("no Preview, no sheet", model.previewIsASheet)
            assertEquals("the window's bar asks the Site's question", 4L, model.windowAsks?.prompt_id)
            // A Preview whose page asks: a sheet, which asks it itself, and the window's bar
            // asks nothing.
            val aFile = PromptView(prompt_id = 9, download = DownloadPrompt(site = "shop.example.net", file_name = "Order.pdf"))
            core.emit(window(preview = true) { it.copy(preview = it.preview?.copy(prompt = aFile)) }, subscription = 3)
            assertTrue("a Preview in a narrow window is a sheet", model.previewIsASheet)
            assertEquals("the question shown is the Preview's", 9L, model.prompt?.prompt_id)
            assertNull("the window's bar asks nothing under a sheet", model.windowAsks)
            // The window made wide: the Preview is a panel, and the window's bar asks its question.
            model.hasRoomForSidebar = true
            assertFalse("a wide window draws a panel", model.previewIsASheet)
            assertEquals("the window's bar asks the Preview's question over a panel", 9L, model.windowAsks?.prompt_id)
        }

    @Test
    fun keepingAndClosingAreAskedForTheWindowOnlyWhileThereIsAPreview() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = opened(core)
            fun asked(): List<String> = core.requests.mapNotNull { request -> request.keep_preview?.let { "keep ${it.window_id}" } ?: request.close_preview?.let { "close ${it.window_id}" } }
            core.emit(window(preview = false), subscription = 3)
            model.keepPreview()
            model.closePreview()
            assertEquals("with no Preview, nothing is asked", emptyList<String>(), asked())

            core.emit(window(preview = true), subscription = 3)
            model.keepPreview()
            model.closePreview()
            assertEquals(listOf("keep 1", "close 1"), asked())
        }
}
