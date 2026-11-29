// A pressed link, cleaned (074), with no WebView: what the question a page's script asks is
// answered, who the engine asks, and what the script must have in it.
package com.tigercodes.webtiger.webview

import com.tigercodes.webtiger.core.LinkAsked
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.EngineKind
import com.tigercodes.webtiger.core.v1.HostRequest
import com.tigercodes.webtiger.core.v1.LoginSet
import com.tigercodes.webtiger.core.v1.WebViewCreate
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private const val LOGIN_SET = "0f8b1c9e-2d47-4a6b-9c3e-5a1d7e8f9a0b"
private const val PAGE = "https://news.example.com/story"
private const val TAILED = "https://shop.example.org/thing?utm_source=news&id=7"
private const val CLEAN = "https://shop.example.org/thing?id=7"

class CleanLinksTest {
    @Test
    fun theQuestionIsAnsweredWithAnAddressOfTheWebOrNothing() {
        val asked = ArrayList<String>()
        val answers = HashMap<String, String?>()
        val question =
            CleanLinks.Question { link ->
                asked.add(link)
                answers[link]
            }
        answers[TAILED] = CLEAN
        assertEquals(CLEAN, question.instead(TAILED))
        // Nobody has anything to say of it: as it is written.
        assertEquals("", question.instead("https://shop.example.org/other?utm_source=news"))
        // An answer that is no address of the web is no answer: nothing of it reaches the page.
        for (answer in listOf("javascript:document.title='ran'", "data:text/html,x", "file:///etc/hosts", "shop.example.org/thing", "")) {
            answers[TAILED] = answer
            assertEquals(answer, "", question.instead(TAILED))
        }
        assertEquals(7, asked.size)
    }

    @Test
    fun whatIsNoLinkToAskAboutIsNotAskedAbout() {
        val asked = ArrayList<String>()
        val question =
            CleanLinks.Question { link ->
                asked.add(link)
                CLEAN
            }
        assertEquals("", question.instead(null))
        assertEquals("", question.instead(""))
        assertEquals("a link too long to ask about", "", question.instead("https://shop.example.org/" + "a".repeat(CleanLinks.LONGEST)))
        assertEquals(emptyList<String>(), asked)
        // The longest that is asked about.
        val longest = "https://shop.example.org/" + "a".repeat(CleanLinks.LONGEST - 25)
        assertEquals(CLEAN, question.instead(longest))
        assertEquals(listOf(longest), asked)
    }

    @Test
    fun aQuestionThatFailsLeavesTheLinkAsWritten() {
        val question = CleanLinks.Question { throw IllegalStateException("the core has gone") }
        assertEquals("", question.instead(TAILED))
    }

    @Test
    fun theEngineAsksTheCoreAndHandsOnOnlyAnAddressOfTheWeb() =
        runTest {
            val pages = FakePages()
            val core = ScriptedCore()
            val engine = SystemWebViewEngine(pages)
            engine.answer(HostRequest(web_view_create = WebViewCreate(web_view_id = 4, engine = EngineKind.ENGINE_KIND_CHROMIUM, login_set = LoginSet(id = LOGIN_SET))))
            val page = pages.made.last()

            // With no core to ask, a pressed link is as it is written.
            assertNull(page.host.cleanedLink(TAILED, PAGE, 4))

            engine.attach(core)
            core.setCleaned(CLEAN, TAILED)
            assertEquals(CLEAN, page.host.cleanedLink(TAILED, PAGE, 4))
            assertNull("the core had nothing to say of it", page.host.cleanedLink(CLEAN, PAGE, 4))
            // The core is asked about the link as it was given, in the page and the web view
            // it was said to be in.
            assertEquals(listOf(LinkAsked(TAILED, PAGE, 4), LinkAsked(CLEAN, PAGE, 4)), core.linksAsked)
            // What the core says that is no address of the web is not handed on.
            core.setCleaned("javascript:void(0)", TAILED)
            assertNull(page.host.cleanedLink(TAILED, PAGE, 4))
            // And nothing of it is the core's to be told: asking reports nothing.
            assertTrue(core.reports.isEmpty())
        }

    @Test
    fun theScriptTakesItsQuestionOutOfThePageAndAsksOnlyOfTheEnginesOwnClicksOnLinksOfThePage() {
        val script = CleanLinks.SCRIPT
        assertTrue("it takes the question for itself", script.contains("var ask = window.${CleanLinks.NAME};"))
        assertTrue("and its name out of the page", script.contains("delete window.${CleanLinks.NAME};"))
        assertTrue("a frame asks nothing", script.contains("window !== window.top"))
        assertTrue("a click a script made, or one a listener of the page's stopped, is not asked about", script.contains("!event.isTrusted || event.defaultPrevented"))
        assertTrue("nor one with a key held", script.contains("event.ctrlKey || event.metaKey || event.shiftKey || event.altKey"))
        assertTrue("nor a link that says download", script.contains("link.hasAttribute('download')"))
        assertTrue("after the page's own listeners, not before", script.trimEnd().endsWith("}, false);\n}());"))
        assertTrue("the link says again what the page wrote", script.contains("link.setAttribute('href', written)"))
        assertFalse("it reads no words of the page", script.contains("textContent") || script.contains("innerText") || script.contains("getSelection"))
    }
}
