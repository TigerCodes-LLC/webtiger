// What a rule hides (080), with no WebView: what the question a document's script asks is
// answered, who the engine asks, and what the script must have in it.
package com.tigercodes.webtiger.webview

import com.tigercodes.webtiger.core.PageAsked
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.EngineKind
import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.LoginSet
import com.tigercodes.webtiger.core.v1.WebViewCreate
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

private const val HIDES_LOGIN_SET = "0f8b1c9e-2d47-4a6b-9c3e-5a1d7e8f9a0b"
private const val SHOP = "https://shop.example.com"
private const val SELECTORS = ".box\ndiv.offer > p"

class HiddenPartsTest {
    @Test
    fun theQuestionIsAnsweredWithWhatIsSaidOfThePage() {
        val asked = ArrayList<String>()
        val question =
            HiddenParts.Question { page ->
                asked.add(page)
                if (page == SHOP) SELECTORS else ""
            }
        assertEquals(SELECTORS, question.hidden(SHOP))
        assertEquals("nothing is said of it: nothing is hidden", "", question.hidden("https://news.example.org"))
        assertEquals(listOf(SHOP, "https://news.example.org"), asked)
    }

    @Test
    fun whatIsNoPageToAskAboutIsNotAskedAbout() {
        val asked = ArrayList<String>()
        val question =
            HiddenParts.Question { page ->
                asked.add(page)
                SELECTORS
            }
        assertEquals("", question.hidden(null))
        assertEquals("", question.hidden(""))
        assertEquals("an origin too long to be anybody's", "", question.hidden("https://" + "a".repeat(HiddenParts.LONGEST_ORIGIN)))
        assertEquals(emptyList<String>(), asked)
        // The longest that is asked about.
        val longest = "https://" + "a".repeat(HiddenParts.LONGEST_ORIGIN - 8)
        assertEquals(SELECTORS, question.hidden(longest))
        assertEquals(listOf(longest), asked)
    }

    @Test
    fun aQuestionThatFailsHidesNothing() {
        val question = HiddenParts.Question { throw IllegalStateException("the core has gone") }
        assertEquals("", question.hidden(SHOP))
    }

    @Test
    fun theEngineAsksTheCoreAboutThePageAndTheWebViewItWasSaidToBeIn() =
        runTest {
            val pages = FakePages()
            val core = ScriptedCore()
            val engine = SystemWebViewEngine(pages)
            engine.answer(HostRequest(web_view_create = WebViewCreate(web_view_id = 4, engine = EngineKind.ENGINE_KIND_CHROMIUM, login_set = LoginSet(id = HIDES_LOGIN_SET))))
            val page = pages.made.last()

            // With no core to ask, nothing is hidden.
            assertEquals("", page.host.hidden(SHOP, 4))

            engine.attach(core)
            // A core that says nothing of it hides nothing.
            assertEquals("", page.host.hidden(SHOP, 4))
            core.setHidden { asked -> if (asked.pageUrl == SHOP && asked.webViewId == 4L) SELECTORS else "" }
            assertEquals(SELECTORS, page.host.hidden(SHOP, 4))
            assertEquals("", page.host.hidden("https://news.example.org", 4))
            assertEquals(listOf(PageAsked(SHOP, 4), PageAsked(SHOP, 4), PageAsked("https://news.example.org", 4)), core.pagesAsked)
            // And nothing of it is the core's to be told: asking reports nothing.
            assertTrue(core.reports.isEmpty())
        }

    @Test
    fun theScriptTakesItsQuestionOutOfThePageAndPutsEachSelectorInASheetByItself() {
        val script = HiddenParts.SCRIPT
        assertTrue("it takes the question for itself", script.contains("var ask = window.${HiddenParts.NAME};"))
        assertTrue("and its name out of the page", script.contains("delete window.${HiddenParts.NAME};"))
        assertTrue("the page says whose it is: its own origin", script.contains("page = String(location.origin);"))
        assertTrue("and a frame, the last of the origins above it", script.contains("page = String(above[above.length - 1]);"))
        assertTrue("a page that is nobody's asks nothing", script.contains("if (page === '' || page === 'null') { return; }"))
        assertTrue("only text is taken for an answer", script.contains("if (typeof said === 'string') { hidden = said; }"))
        assertTrue(
            "each selector is a rule by itself, which the sheet refuses alone",
            script.contains("try { sheet.insertRule(selector + ' { display: none !important; }', sheet.cssRules.length); } catch (ignored) {}"),
        )
        assertTrue("the sheet is the document's own, beside any it has", script.contains("document.adoptedStyleSheets = document.adoptedStyleSheets.concat(sheet);"))
        assertFalse("nothing is put in the page's own tree", script.contains("createElement") || script.contains("appendChild") || script.contains("innerHTML"))
        assertFalse("it reads no words of the page", script.contains("textContent") || script.contains("innerText") || script.contains("getSelection"))
        assertFalse("and runs nothing that is text", script.contains("eval(") || script.contains("Function("))
    }
}
