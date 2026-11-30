// The adapter suite's System WebView run, for what a rule hides (080). The WebView is given
// no list of what is hidden; the adapter's script, in every frame, asks as each document
// starts, and puts what it is told in a style sheet of the document's own. Here the core's
// part is played by the test: it says what is hidden in a page, and sees what was asked. What
// is hidden is never drawn, from the page's first script on, in the page and in the frames
// within it; a rule is for the page a tab shows; a selector the WebView will not take is
// left out alone; and a page that is open is not reached into.
//
// And for what a page's names hide (082): the script watches the document, and asks about
// the classes and ids it comes to have, each once, as a frame is about to be drawn; what the
// core says those names hide is hidden, what was there when the page was read and what a
// script added or renamed after; in a frame too, for the page the tab shows; within the
// bounds a question has; and in a sheet that is put back where a page took it away.
// (A web view in no window is asked about as one on the screen is.)
package com.tigercodes.webtiger.webview

import android.annotation.SuppressLint
import android.webkit.WebChromeClient
import android.webkit.WebView
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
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

    /** A web view in a login set, in the window on the screen (where frames are drawn), at an address, waited for by the title its page comes to. */
    private fun stage(id: Long, loginSet: String, url: String, title: String) {
        create(id, loginSet)
        show(id)
        go(id, url, title)
    }

    /** The names a web view's documents asked about, in the order they were asked, whatever questions they came in. */
    private fun namesAsked(id: Long): List<String> = core.namesAsked.filter { it.webViewId == id }.flatMap { it.names.split('\n') }

    /** The core's part: what each of these names hides, wherever it is asked about. */
    private fun byName(vararg hides: Pair<String, String>) {
        val byName = hides.toMap()
        core.setHiddenHaving { asked -> asked.names.split('\n').mapNotNull { byName[it] }.joinToString("\n") }
    }

    @Test
    fun whatAPagesNamesHideIsAskedAsTheDocumentComesToHaveThemEachOnceAndHidden() {
        val set = newLoginSet()
        // The core says nothing of any name: the page is as it was written. Its document
        // asked about every class and id it came to have, each once, in the order they came:
        // what was there when it was read, and then what a script added and renamed.
        stage(1, set, site.url("/grows"), GROWN)
        assertEquals(listOf("#box", ".box", "#kept", ".kept", ".turned", "#late", ".late", "#inner", ".inner"), namesAsked(1))
        assertTrue("with the page it is in", core.namesAsked.all { it.pageUrl == ownOrigin && it.webViewId == 1L })
        assertTrue("in no more questions than the page had frames to ask in", core.namesAsked.size <= 4)
        // And it asked what is hidden whatever it has, as it started, once.
        assertEquals(listOf(PageAsked(ownOrigin, 1)), core.pagesAsked)

        // What the names hide: the box that was there; the division a script added, and not
        // the span within it, which is found by another name; and the paragraph, from when it
        // was given the class.
        byName(".box" to ".box", ".late" to ".late", ".turned" to ".turned")
        stage(2, set, site.url("/grows"), "box none, late none, inner inline, kept none")
        // A rule found by one name that names more: given when the page has that name.
        byName(".late" to ".late > .inner")
        stage(3, set, site.url("/grows"), "box block, late block, inner none, kept block")
        // With what is hidden whatever a page has: both hold.
        everywhere(".kept")
        byName("#box" to "#box")
        stage(4, set, site.url("/grows"), "box none, late block, inner inline, kept none")
        // A selector the WebView will not take is left out alone here too.
        everywhere("")
        byName(".box" to "<<<\n.box:nonsense\n.box")
        stage(5, set, site.url("/grows"), "box none, late block, inner inline, kept block")
    }

    @Test
    fun aFramesDocumentAsksForThePageTheTabShowsAndWhatItsNamesHideIsHiddenInIt() {
        val set = newLoginSet()
        byName(".box" to ".box", ".late" to ".late")
        // In a frame of another site within the page; and in a frame of the page's own site.
        stage(1, set, site.url("/holds-another-site?frame=grows"), "frame: box none, late none, inner inline, kept block")
        stage(2, set, site.url("/holds-another-site?frame=grows&at=127.0.0.1"), "frame: box none, late none, inner inline, kept block")
        for (id in listOf(1L, 2L)) {
            // The page's own document asked about its names, and the frame's about its own;
            // each said the page the tab shows, whoever the frame is.
            val asked = namesAsked(id)
            assertTrue("the page's own names: $asked", asked.containsAll(listOf("#frame", "#picture", "#said")))
            assertTrue("the frame's: $asked", asked.containsAll(listOf(".box", ".late", ".turned")))
            assertEquals(setOf(ownOrigin), core.namesAsked.filter { it.webViewId == id }.map { it.pageUrl }.toSet())
        }
        // As the core plays it: hidden in pages of the other site, the other site's frame in
        // this site's page has nothing hidden; and the other site as itself has.
        core.setHiddenHaving { asked -> if (asked.pageUrl == otherOrigin && ".box" in asked.names.split('\n')) ".box" else "" }
        stage(3, set, site.url("/holds-another-site?frame=grows"), "frame: $GROWN")
        stage(4, set, other("/grows"), "box none, late block, inner inline, kept block")
    }

    /** What a web view by itself asked, with the script as a suite has it: the questions about names, in order. */
    private class Asked {
        val questions = java.util.concurrent.CopyOnWriteArrayList<String>()
        var hides: (String) -> String = { "" }
    }

    /**
     * A web view of the test's own, in no window, with the script given bounds of the suite's
     * choosing, showing a page the test wrote: what its document asked, once its page has
     * come to the title that begins "done". (A web view in no window draws frames all the
     * same, as far as its page can tell: its document asks as one is to be drawn.)
     */
    @SuppressLint("SetJavaScriptEnabled")
    private fun alone(html: String, script: String, asked: Asked): String {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val done = java.util.concurrent.CountDownLatch(1)
        var title = ""
        var view: WebView? = null
        onMain {
            val made = WebView(instrumentation.targetContext)
            view = made
            made.settings.javaScriptEnabled = true
            HiddenParts.hide(
                made,
                hidden = { "" },
                having = { _, names ->
                    asked.questions.add(names)
                    names.split('\n').joinToString("\n") { asked.hides(it) }
                },
                script = script,
            )
            made.webChromeClient =
                object : WebChromeClient() {
                    override fun onReceivedTitle(view: WebView?, said: String?) {
                        if (said.orEmpty().startsWith("done")) {
                            title = said.orEmpty()
                            done.countDown()
                        }
                    }
                }
            made.loadDataWithBaseURL("http://127.0.0.1:9/", html, "text/html", "utf-8", null)
        }
        val came = done.await(30, java.util.concurrent.TimeUnit.SECONDS)
        onMain { view?.destroy() }
        assertTrue("the page never said it was done", came)
        return title
    }

    @Test
    fun aDocumentAsksWithinTheBoundsAQuestionHas() {
        // Eight elements of a class each, one of them longer than a name may be here; the
        // page says it is done once a second and a half has gone by.
        val classes = listOf("c-one", "c-two", "c-three-is-longer-than-a-name-may-be", "c-four", "c-five", "c-six", "c-seven", "c-eight")
        val html =
            "<!doctype html><html class=\"c-root\"><head><title>waiting</title></head><body>" +
                classes.joinToString("") { "<p class=\"$it\">x</p>" } +
                "<script>setTimeout(function () { document.title = 'done'; }, 1500);</script></body></html>"
        val asked = Asked()
        // No name longer than twelve letters, no question longer than fourteen, and no more
        // than five names in all.
        alone(html, HiddenParts.script(mostNames = 5, longestQuestion = 14, longestName = 12), asked)
        // The long name is not asked about, and nothing past the fifth: a question is as many
        // names as fit in it, each with the line's end that follows it reckoned, and one name
        // by itself where no more fit.
        assertEquals(listOf(".c-root", ".c-one\n.c-two", ".c-four", ".c-five"), asked.questions.toList())
        // With the bounds the app has: one question, of them all, the document's first
        // element's among them.
        val whole = Asked()
        alone(html, HiddenParts.SCRIPT, whole)
        assertEquals(listOf((listOf("c-root") + classes).joinToString("\n") { ".$it" }), whole.questions.toList())
        // A name as long as a name may be is asked about, and one a letter longer is not.
        val twelve = "twelve-ltrs-"
        val thirteen = "thirteen-ltrs"
        assertEquals(12 to 13, twelve.length to thirteen.length)
        val long =
            "<!doctype html><html><head><title>waiting</title></head><body><p class=\"$thirteen\">x</p><p id=\"$thirteen\" class=\"$twelve\">x</p>" +
                "<script>setTimeout(function () { document.title = 'done'; }, 1500);</script></body></html>"
        val longest = Asked()
        alone(long, HiddenParts.script(longestName = 12), longest)
        assertEquals(listOf(".$twelve"), longest.questions.toList())
    }

    @Test
    fun whatArrivesBetweenTwoFramesIsOneQuestionHoweverManyTimesTheDocumentSaysSo() {
        // A page that, in one piece of work, adds five things one after another, each in a
        // step of its own: the document is told of each by itself, five times, before any
        // frame is drawn.
        val html =
            "<!doctype html><html><head><title>waiting</title></head><body><script>" +
                "var step = Promise.resolve();" +
                "for (var i = 0; i < 5; i++) { (function (n) { step = step.then(function () {" +
                " var thing = document.createElement('p'); thing.className = 'm' + n; document.body.appendChild(thing); }); }(i)); }" +
                "setTimeout(function () { document.title = 'done'; }, 1500);" +
                "</script></body></html>"
        val asked = Asked()
        alone(html, HiddenParts.SCRIPT, asked)
        assertEquals(listOf(".m0\n.m1\n.m2\n.m3\n.m4"), asked.questions.toList())
    }

    @Test
    fun aSheetAPageTookAwayIsPutBackWithTheNextThingToHide() {
        // A page that has one thing, takes every sheet of the document's away, and then
        // comes to have another; it says how the first was drawn before, how after the
        // sheets were taken, and how both are once the second has been asked about.
        val html =
            "<!doctype html><html><head><title>waiting</title></head><body><div id=\"a\" class=\"first\">A</div><script>" +
                "function drawn(id) { return getComputedStyle(document.getElementById(id)).display; }" +
                "setTimeout(function () { var before = drawn('a'); document.adoptedStyleSheets = []; var taken = drawn('a');" +
                " var b = document.createElement('div'); b.id = 'b'; b.className = 'second'; document.body.appendChild(b);" +
                " setTimeout(function () { document.title = 'done ' + before + ' ' + taken + ' ' + drawn('a') + ' ' + drawn('b'); }, 1500); }, 1500);" +
                "</script></body></html>"
        val asked = Asked()
        asked.hides = { name -> if (name == ".first" || name == ".second") name else "" }
        assertEquals("done none block none none", alone(html, HiddenParts.SCRIPT, asked))
        assertEquals(listOf("#a\n.first", "#b\n.second"), asked.questions.toList())
    }

    private companion object {
        /** What the page with a box in it says where nothing is hidden, and where its box is. */
        const val DRAWN = "box block then block, kept block"
        const val HIDDEN = "box none then none, kept block"

        /** What the page that comes to have things says where nothing is hidden. */
        const val GROWN = "box block, late block, inner inline, kept block"
    }
}
