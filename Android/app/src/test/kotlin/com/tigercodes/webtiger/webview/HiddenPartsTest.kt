// What a rule hides (080, 082), with no WebView: what the questions a document's script asks
// are answered, who the engine asks, and what the script must have in it.
package com.tigercodes.webtiger.webview

import com.tigercodes.webtiger.core.NamesAsked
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

/** A core that says nothing of what a page's names hide. */
private val NOTHING_BY_NAME: (String, String) -> String = { _, _ -> "" }

class HiddenPartsTest {
    @Test
    fun theQuestionIsAnsweredWithWhatIsSaidOfThePage() {
        val asked = ArrayList<String>()
        val question =
            HiddenParts.Question({ page ->
                asked.add(page)
                if (page == SHOP) SELECTORS else ""
            }, NOTHING_BY_NAME)
        assertEquals(SELECTORS, question.hidden(SHOP))
        assertEquals("nothing is said of it: nothing is hidden", "", question.hidden("https://news.example.org"))
        assertEquals(listOf(SHOP, "https://news.example.org"), asked)
    }

    @Test
    fun whatIsNoPageToAskAboutIsNotAskedAbout() {
        val asked = ArrayList<String>()
        val question =
            HiddenParts.Question({ page ->
                asked.add(page)
                SELECTORS
            }, NOTHING_BY_NAME)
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
        val question = HiddenParts.Question({ throw IllegalStateException("the core has gone") }, { _, _ -> throw IllegalStateException("the core has gone") })
        assertEquals("", question.hidden(SHOP))
        assertEquals("", question.having(SHOP, ".box"))
    }

    @Test
    fun theQuestionAboutNamesIsAnsweredWithWhatIsSaidOfThePageAndTheNames() {
        val asked = ArrayList<Pair<String, String>>()
        val question =
            HiddenParts.Question({ "" }) { page, names ->
                asked.add(page to names)
                if (page == SHOP && ".box" in names.split('\n')) ".box" else ""
            }
        assertEquals(".box", question.having(SHOP, "#top\n.box\n.kept"))
        assertEquals("none of these names is a rule's", "", question.having(SHOP, "#top\n.kept"))
        assertEquals("nothing is said of that page", "", question.having("https://news.example.org", ".box"))
        // The names go on as they were said, a name to a line.
        assertEquals(listOf(SHOP to "#top\n.box\n.kept", SHOP to "#top\n.kept", "https://news.example.org" to ".box"), asked)
    }

    @Test
    fun whatIsNoQuestionAboutNamesIsNotAsked() {
        val asked = ArrayList<String>()
        val question =
            HiddenParts.Question({ "" }) { _, names ->
                asked.add(names)
                ".box"
            }
        // No page, and one too long to be anybody's.
        assertEquals("", question.having(null, ".box"))
        assertEquals("", question.having("", ".box"))
        assertEquals("", question.having("https://" + "a".repeat(HiddenParts.LONGEST_ORIGIN), ".box"))
        // No names; and more than a question may be, which the script never sends.
        assertEquals("", question.having(SHOP, null))
        assertEquals("", question.having(SHOP, ""))
        assertEquals("", question.having(SHOP, ".".repeat(HiddenParts.LONGEST_QUESTION + 1)))
        assertEquals(emptyList<String>(), asked)
        // The longest that is asked.
        val longest = "." + "a".repeat(HiddenParts.LONGEST_QUESTION - 1)
        assertEquals(".box", question.having(SHOP, longest))
        assertEquals(listOf(longest), asked)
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
            assertEquals("", page.host.hiddenHaving(SHOP, ".box", 4))

            engine.attach(core)
            // A core that says nothing of it hides nothing.
            assertEquals("", page.host.hidden(SHOP, 4))
            core.setHidden { asked -> if (asked.pageUrl == SHOP && asked.webViewId == 4L) SELECTORS else "" }
            assertEquals(SELECTORS, page.host.hidden(SHOP, 4))
            assertEquals("", page.host.hidden("https://news.example.org", 4))
            assertEquals(listOf(PageAsked(SHOP, 4), PageAsked(SHOP, 4), PageAsked("https://news.example.org", 4)), core.pagesAsked)
            // The same of what a page's names hide (082): the page, the names and the web view.
            assertEquals("", page.host.hiddenHaving(SHOP, ".box\n#top", 4))
            core.setHiddenHaving { names -> if (names.pageUrl == SHOP && names.webViewId == 4L && ".box" in names.names.split('\n')) ".box" else "" }
            assertEquals(".box", page.host.hiddenHaving(SHOP, ".box\n#top", 4))
            assertEquals("", page.host.hiddenHaving(SHOP, "#top", 4))
            assertEquals(listOf(NamesAsked(SHOP, ".box\n#top", 4), NamesAsked(SHOP, ".box\n#top", 4), NamesAsked(SHOP, "#top", 4)), core.namesAsked)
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
        assertTrue("only text is taken for an answer", script.contains("if (typeof hidden !== 'string' || hidden === '') { return; }"))
        assertTrue(
            "each selector is a rule by itself, which the sheet refuses alone",
            script.contains("try { sheet.insertRule(selector + ' { display: none !important; }', sheet.cssRules.length); } catch (ignored) {}"),
        )
        assertTrue("the sheet is the document's own, beside any it has", script.contains("document.adoptedStyleSheets = document.adoptedStyleSheets.concat(sheet);"))
        assertTrue("and is put back where a page took it away", script.contains("if (document.adoptedStyleSheets.indexOf(sheet) < 0) {"))
        assertFalse("nothing is put in the page's own tree", script.contains("createElement") || script.contains("appendChild") || script.contains("innerHTML"))
        assertFalse("it reads no words of the page", script.contains("textContent") || script.contains("innerText") || script.contains("getSelection"))
        assertFalse("and runs nothing that is text", script.contains("eval(") || script.contains("Function("))
    }

    @Test
    fun theScriptWatchesTheDocumentAndAsksAboutItsNamesWithinItsBounds() {
        val script = HiddenParts.SCRIPT
        assertTrue(
            "it is told of what arrives, and of a class or an id that changes",
            script.contains("watching.observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ['class', 'id'] });"),
        )
        assertTrue("it asks as a frame is to be drawn", script.contains("frame.call(window, askNow);") && script.contains("var frame = window.requestAnimationFrame;"))
        assertFalse("and by no clock of its own", script.contains("setTimeout") || script.contains("setInterval"))
        assertTrue("with the page it is in, and the names", script.contains("hidden = ask.having(page, names);"))
        // The bounds (082 D5) are in it as the app has them.
        assertTrue(script.contains("if (count >= ${HiddenParts.MOST_NAMES} || one.length > ${HiddenParts.LONGEST_NAME + 1} || asked.has(one)) { return; }"))
        assertTrue(script.contains("length + fresh[end].length + 1 <= ${HiddenParts.LONGEST_QUESTION})"))
        assertTrue("past the most it stops watching", script.contains("if (count >= ${HiddenParts.MOST_NAMES} && watching !== null) { watching.disconnect(); watching = null; }"))
        // And a suite's own are in the script it asks for.
        val few = HiddenParts.script(mostNames = 50, longestQuestion = 200, longestName = 12)
        assertTrue(few.contains("if (count >= 50 || one.length > 13 || asked.has(one)) { return; }"))
        assertTrue(few.contains("length + fresh[end].length + 1 <= 200)"))
        // It reads names, and nothing else of a page.
        assertFalse(script.contains("textContent") || script.contains("innerText") || script.contains("value"))
    }
}
