// The adapter suite's System WebView run for Preview (100), as far as the adapter goes: against
// the real WebView and the suite's own pages, with a core whose answers the test scripts. Where
// the shell draws a Preview, the adapter asks the core about each navigation of the whole page
// that the core has allowed and the WebView asks about. What the core says goes to a Preview, or
// back out of one, is said to the core, and then refused there in the words the adapter has for
// any refusal; the page stays where it is. Where the shell draws none, nothing is asked. Which
// page is a Site's and which a Preview's is the core's to know (its own suite's, and the fast
// path's).
//
// The WebView says that a person's press began a navigation, and not whether a link, a script
// or a form made it (074's first test): a press that is no server's sending a load on is asked
// about as a link. Nor does it say whose document had a link: none is said. It asks nothing of
// a load the adapter itself began. The test site answers by two names, 127.0.0.1 and localhost:
// two sites, to an engine.
package com.tigercodes.webtiger.webview

import androidx.test.ext.junit.runners.AndroidJUnit4
import com.tigercodes.webtiger.core.PreviewAsked
import com.tigercodes.webtiger.core.PreviewVerdict
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class SystemWebViewPreviewTest : AdapterTestCase() {
    /** The site by its other name: another site, to an engine. */
    private val other get() = "http://localhost:${site.port}"

    /** Where the page's link to another site leads, as the page wrote it; its script and its form go there too. */
    private val away get() = "$other/reached?utm_source=news&id=7"

    @Before
    fun drawsPreviews() {
        engine.drawsPreviews = true
    }

    /** A web view at the page of links with tails. */
    private fun atThePage(id: Long) {
        create(id)
        load(id, site.url("/tailed-links"))
        await(id, "the page to load") { finished(it) && hasTitle("Links with tails")(it) }
    }

    /** The addresses a web view's pages have committed at, in order. */
    private fun committed(id: Long): List<String> = reports(id).mapNotNull { it.navigation_committed?.url }

    /** What the adapter said of a web view's Previews, in order. */
    private fun said(id: Long): List<String> =
        reports(id).mapNotNull { report ->
            report.preview_requested?.let { "preview ${it.url} from '${it.from}'" } ?: report.preview_came_back?.let { "back ${it.url}" }
        }

    /** What the adapter said of a web view since `mark`, without what a page says of itself as it loads. */
    private fun told(id: Long, mark: Int): List<String> =
        names(reports(id).drop(mark)).filter { it != "title" && it != "history" && it != "address" && !it.startsWith("doing") }

    @Test
    fun aLinkPressedToAnotherSiteThatTheCoreSaysGoesToAPreviewIsSaidAndThenRefused() {
        atThePage(1)
        core.setPreview(PreviewVerdict.OPEN, away)
        val mark = reports(1).size
        tap(1, "away")
        await(1, "the Preview to be asked for") { said(1).isNotEmpty() }
        Thread.sleep(500)

        // Said, and then refused: by then the core has opened the Preview, and takes the
        // refusal for what it is. Whose document had the link is not said.
        assertEquals(listOf("preview $away from ''"), said(1))
        assertEquals(listOf("preview", "failed(net.cancelled)"), told(1, mark))
        assertEquals(listOf(away), reports(1).drop(mark).mapNotNull { it.navigation_failed?.url })
        // Asked once, of the press, as a link a person pressed, from the page it was pressed
        // in; the page's own load, the adapter's, was not asked about.
        val page = site.url("/tailed-links")
        assertEquals(listOf(PreviewAsked(away, page, 1, userGesture = true, link = true)), core.previewsAsked.filter { it.webViewId == 1L })
        // The page stays where it is: the link's site was not asked. (The WebView asked the
        // page whether it may be left before it asked the adapter, as it does of every
        // navigation it asks about, 074: the page says so in its title.)
        assertFalse("the link's site was not asked", site.requests.contains("/reached"))
        val view = checkNotNull(webView(1))
        assertEquals(page, onMain { view.url })
        assertEquals(listOf(page), committed(1))
        assertEquals("Links with tails, asked to leave 1", onMain { view.title })
    }

    @Test
    fun aLinkWithinTheSiteThatTheCoreSaysNothingOfGoesWhereItLeads() {
        atThePage(1)
        tap(1, "near")
        val near = site.url("/reached?utm_source=news&id=7")
        await(1, "the link's page") { committed(1).lastOrNull() == near }

        assertEquals("asked once, as a link a person pressed", listOf(true to true), core.previewsAsked.filter { it.webViewId == 1L }.map { it.userGesture to it.link })
        assertEquals(emptyList<String>(), said(1))
    }

    @Test
    fun aScriptAndAFormThatAPressSetOffAreAskedAboutAsALinkAndGoWhereTheyLeadWhenTheCoreSaysNothing() {
        // The WebView does not tell them from a link (074): each is asked about as a press on
        // a link. The core here says nothing of where they go, and each goes there.
        atThePage(1)
        tap(1, "sent")
        await(1, "the script's page") { committed(1).lastOrNull() == away }
        atThePage(2)
        tap(2, "submit")
        await(2, "the form's page") { committed(2).lastOrNull() == away }

        assertEquals("a script a press set off", listOf(PreviewAsked(away, site.url("/tailed-links"), 1, userGesture = true, link = true)), core.previewsAsked.filter { it.webViewId == 1L })
        assertEquals("a form sent by a press", listOf(PreviewAsked(away, site.url("/tailed-links"), 2, userGesture = true, link = true)), core.previewsAsked.filter { it.webViewId == 2L })
        assertEquals(emptyList<String>(), said(1) + said(2))
    }

    @Test
    fun anAddressAServerSendsAPreviewsPageOnToThatTheCoreSaysGoesBackIsSaidAndTheLoadEnds() {
        val back = "$other/kinds"
        core.setPreview(PreviewVerdict.BACK, back)
        create(1)
        val mark = reports(1).size
        load(1, site.url("/to-kinds-elsewhere?port=${site.port}"))
        await(1, "the load to end") { reports -> reports.drop(mark).any { it.navigation_failed != null } }
        Thread.sleep(500)

        // Said first, and then the load that was under way said to have ended there.
        assertEquals(listOf("back $back"), said(1))
        assertEquals(listOf("started", "back", "failed(net.cancelled)"), told(1, mark))
        assertEquals("a server's doing: no press, and no link", listOf(false to false), core.previewsAsked.filter { it.webViewId == 1L }.map { it.userGesture to it.link })
        assertFalse("where it was sent was not asked for", site.requests.contains("/kinds"))
        assertEquals(emptyList<String>(), committed(1))
    }

    @Test
    fun aLinkThatOpensAWindowOfItsOwnAndAFramesNavigationAreNotAskedAbout() {
        // A link that opens a window of its own: a window is asked for, and nothing else of
        // the page that had it.
        core.setPreview(PreviewVerdict.OPEN, away)
        atThePage(1)
        tap(1, "apart")
        awaitWindow(askedBy = 1)
        // A page whose frame, of another site, has a link that sends the frame on.
        create(2)
        load(2, site.url("/holds-a-link?target=_self"))
        await(2, "the page and its frame to load") { finished(it) && hasTitle("Holds a link, ready")(it) }
        val before = site.requests.count { it == "/arrived" }
        tap(2, "frame")
        await(2, "the frame's link to be followed") { site.requests.count { it == "/arrived" } > before }
        Thread.sleep(500)

        assertEquals("nothing of the page's", emptyList<PreviewAsked>(), core.previewsAsked.filter { it.webViewId == 1L })
        assertEquals("nothing of the frame's", emptyList<PreviewAsked>(), core.previewsAsked.filter { it.webViewId == 2L })
        assertEquals(emptyList<String>(), said(1) + said(2))
    }

    @Test
    fun whereTheShellDrawsNoPreviewNothingIsAskedAndALinkGoesWhereItLeads() {
        engine.drawsPreviews = false
        core.setPreview(PreviewVerdict.OPEN, away)
        atThePage(1)
        tap(1, "away")
        await(1, "the link's page") { committed(1).lastOrNull() == away }

        assertEquals(emptyList<PreviewAsked>(), core.previewsAsked)
        assertEquals(emptyList<String>(), said(1))
    }
}
