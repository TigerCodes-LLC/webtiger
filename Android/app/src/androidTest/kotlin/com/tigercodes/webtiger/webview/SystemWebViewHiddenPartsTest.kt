// The adapter suite's System WebView run, for what a rule hides (080). The WebView is given
// no list of what is hidden; the adapter's script, in every frame, asks as each document
// starts, and puts what it is told in a style sheet of the document's own. Here the core's
// part is played by the test: it says what is hidden in a page, and sees what was asked. What
// is hidden is never drawn, from the page's first script on, in the page and in the frames
// within it; a rule is for the page a tab shows; a selector the WebView will not take is
// left out alone; and a page that is open is not reached into.
package com.tigercodes.webtiger.webview

import androidx.test.ext.junit.runners.AndroidJUnit4
import com.tigercodes.webtiger.core.PageAsked
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class SystemWebViewHiddenPartsTest : AdapterTestCase() {
    /** The address of a path of the site by its other name: another site, to an engine. */
    private fun other(path: String) = "http://localhost:${site.port}$path"

    private val otherOrigin get() = "http://localhost:${site.port}"
    private val ownOrigin get() = "http://127.0.0.1:${site.port}"

    /** A web view in a login set, at an address, waited for by the title its page comes to. */
    private fun show(id: Long, loginSet: String, url: String, title: String) {
        create(id, loginSet)
        go(id, url, title)
    }

    /** Sends a web view to an address, and waits until its pages have come to the title so many times. */
    private fun go(id: Long, url: String, title: String, times: Int = 1) {
        load(id, url)
        try {
            await(id, "the page titled $title") { reports -> reports.count { it.title_changed?.title == title } >= times }
        } catch (late: AssertionError) {
            // What the page did say is what such a failure is read for.
            throw AssertionError("the page said <${lastTitle(id)}> and not <$title>", late)
        }
    }

    /** The core's part: the same is hidden in every page it is asked about. */
    private fun everywhere(selectors: String) {
        core.setHidden { selectors }
    }

    @Test
    fun whatTheCoreSaysIsHiddenFromThePagesFirstScriptOnInThePageAndInTheFramesWithinIt() {
        val set = newLoginSet()
        // The core says nothing: the page is as it was written, and it was asked.
        show(1, set, site.url("/boxed"), DRAWN)
        assertEquals(listOf(PageAsked(ownOrigin, 1)), core.pagesAsked)

        everywhere(".box")
        // The box is not drawn, as the page's first script found it and once the page had
        // loaded; what is not named is drawn.
        show(2, set, site.url("/boxed"), HIDDEN)
        // In a frame of another site within the page; and in a frame of the page's own site.
        show(3, set, site.url("/holds-another-site?frame=boxed"), "frame: $HIDDEN")
        show(4, set, site.url("/holds-another-site?frame=boxed&at=127.0.0.1"), "frame: $HIDDEN")
        // Each document asked, the page's and the frame's (and the empty one a frame begins
        // as, where the WebView starts a script in it), and each said the page it is in: the
        // one the tab shows, whoever the frame is.
        assertEquals(listOf(PageAsked(ownOrigin, 2)), core.pagesAsked.filter { it.webViewId == 2L })
        for (id in listOf(3L, 4L)) {
            val asked = core.pagesAsked.filter { it.webViewId == id }
            assertTrue("the page and its frame each asked: $asked", asked.size >= 2)
            assertEquals(setOf(PageAsked(ownOrigin, id)), asked.toSet())
        }
        // And the question's name is not in the page, for a script of the page's to ask by.
        assertEquals("\"undefined\"", run(2, "return typeof window.${HiddenParts.NAME};"))
    }

    @Test
    fun aRuleIsForThePageATabShowsAndNotForAFramesOwnSite() {
        val set = newLoginSet()
        // The core's part, as the core plays it: the box is hidden in pages of the other site.
        core.setHidden { asked -> if (asked.pageUrl == otherOrigin) ".box" else "" }
        // The other site as itself: hidden.
        show(1, set, other("/boxed"), HIDDEN)
        // As a frame in this site's page: the page is this site's, and nothing is hidden.
        show(2, set, site.url("/holds-another-site?frame=boxed"), "frame: $DRAWN")
        // And the other way about: hidden in pages of this site, the other site's frame
        // within one has its box hidden, and the other site as itself has not.
        core.setHidden { asked -> if (asked.pageUrl == ownOrigin) ".box" else "" }
        show(3, set, site.url("/holds-another-site?frame=boxed"), "frame: $HIDDEN")
        show(4, set, other("/boxed"), DRAWN)
        // A frame within a frame is judged against the page, two frames up: this site's page
        // holds the other site's, which holds the other site's page with the box. Hidden by
        // what is hidden in this site's pages; and not by what is hidden in the other's,
        // though every frame between is the other's.
        val within = site.url("/holds-a-holder?middle=localhost&at=localhost&frame=boxed")
        show(5, set, within, "frame: $HIDDEN")
        core.setHidden { asked -> if (asked.pageUrl == otherOrigin) ".box" else "" }
        show(6, set, within, "frame: $DRAWN")
        assertEquals(setOf(PageAsked(ownOrigin, 6)), core.pagesAsked.filter { it.webViewId == 6L }.toSet())
    }

    @Test
    fun aSelectorTheWebViewWillNotTakeIsLeftOutAloneAndTheRestHold() {
        val set = newLoginSet()
        // What is no selector, a name nobody knows, and the lists' own that is no CSS, with
        // one that is a selector after them: that one holds.
        everywhere("<<<\n.kept:nonsense\n.kept:has-text(Kept)\n.box{\n\n.box")
        show(1, set, site.url("/boxed"), HIDDEN)
        // What would be more than one rule is refused whole: nothing of it reaches the page.
        everywhere(".kept { display: none !important; } .box")
        show(2, set, site.url("/boxed"), DRAWN)
        everywhere(".box } body { display: none")
        show(3, set, site.url("/boxed"), DRAWN)
        // Selectors of several kinds are taken: a list, a child, an attribute, a name that
        // takes selectors of its own.
        for ((id, selector) in listOf("p, .box", "body > div.box", "[class^=\"bo\"]", "div:not(.kept)", ":is(.box, .other)").withIndex()) {
            everywhere(selector)
            val hidesTheParagraphToo = selector == "p, .box"
            show(10L + id, set, site.url("/boxed"), if (hidesTheParagraphToo) "box none then none, kept none" else HIDDEN)
        }
    }

    @Test
    fun aPageThatIsOpenIsNotReachedIntoAndTheNextLoadIsAskedAgain() {
        val set = newLoginSet()
        show(1, set, site.url("/boxed"), DRAWN)
        everywhere(".box")
        // The page that is open is as it was drawn.
        assertEquals("\"block\"", run(1, "return getComputedStyle(document.getElementById('box')).display;"))
        // Its next load is without the box; and the one after, with nothing said, with it.
        go(1, site.url("/boxed?again=1"), HIDDEN)
        everywhere("")
        go(1, site.url("/boxed?again=2"), DRAWN, times = 2)
        assertEquals(3, core.pagesAsked.size)
    }

    @Test
    fun manySelectorsAreNoTroubleAndAPageThatIsNobodysAsksNothing() {
        val set = newLoginSet()
        // Two thousand that name nothing of the page, and one that names the box.
        everywhere((0 until 2000).joinToString("\n") { ".nothing-of-the-page-$it" } + "\n.box")
        show(1, set, site.url("/boxed"), HIDDEN)
        assertEquals(1, core.pagesAsked.size)
        // A blank page is nobody's: its document asks nothing.
        create(2, set)
        load(2, "about:blank")
        await(2, "the blank page to finish") { finished(it) }
        assertTrue(core.pagesAsked.none { it.webViewId == 2L })
    }

    private companion object {
        /** What the page with a box in it says where nothing is hidden, and where its box is. */
        const val DRAWN = "box block then block, kept block"
        const val HIDDEN = "box none then none, kept block"
    }
}
