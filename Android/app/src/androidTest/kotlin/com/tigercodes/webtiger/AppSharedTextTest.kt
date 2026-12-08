// WebTiger in other apps' share sheet (107), in the app itself on a device, in fake mode: the
// real core, the real WebView, the window on a real screen, and the system's own handling of
// the entry and of a window that is asked for again. The entry is started as the share sheet
// starts the app chosen in it: no sheet is shown, no other app is started, and the address
// shared is the test site's. Nothing is searched for.
package com.tigercodes.webtiger

import android.content.Context
import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
internal class AppSharedTextTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>
    private val context: Context get() = ApplicationProvider.getApplicationContext()

    /** The process's one site: the app's core starts once, and every window opens on it. */
    private val site get() = AppWindowTest.site

    @Before
    fun launch() {
        InstrumentationRegistry.getInstrumentation().setInTouchMode(true)
        val intent =
            Intent(context, MainActivity::class.java)
                .putExtra(MainActivity.EXTRA_FAKE, true)
                .putExtra(MainActivity.EXTRA_FAKE_START, site.url("/"))
        scenario = ActivityScenario.launch(intent)
    }

    @After
    fun close() {
        scenario.close()
    }

    private fun webViewIn(view: View): WebView? {
        if (view is WebView) return view
        if (view is ViewGroup) {
            for (index in 0 until view.childCount) webViewIn(view.getChildAt(index))?.let { return it }
        }
        return null
    }

    /** The title of the page the window shows: of the WebView that is on the screen. */
    private fun pageTitle(): String {
        var title = ""
        scenario.onActivity { activity -> title = webViewIn(activity.window.decorView)?.title.orEmpty() }
        return title
    }

    private fun awaitPage(title: String) {
        try {
            compose.waitUntil(15_000) { pageTitle() == title }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            // A test site's page on the loopback address, not anyone's browsing.
            throw AssertionError("the page <$title> never showed; the window shows <${pageTitle()}>")
        }
    }

    /** What the address field holds. */
    private fun field(): String =
        compose
            .onNodeWithTag("address-field")
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsProperties.EditableText)
            ?.text
            .orEmpty()

    /**
     * Another app shared some text, and WebTiger was chosen in its share sheet: the entry is
     * started with the system's own "send", and the subject the other app gave, from outside
     * the app, as the sheet starts it.
     */
    private fun sharedElsewhere(text: String) {
        context.startActivity(
            Intent(Intent.ACTION_SEND)
                .setType("text/plain")
                .putExtra(Intent.EXTRA_TEXT, text)
                .putExtra(Intent.EXTRA_SUBJECT, "A page of the test site")
                .setClass(context, SharedTextActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        )
    }

    @Test
    fun aPageSharedFromAnotherAppOpensInANewTabOfTheWindowThereIs() {
        awaitPage("Home")
        compose.onAllNodesWithTag("tab").assertCountEquals(1)
        val asked = site.requests.size
        // A headline, the address with a stop after it, and a line the other app adds.
        val text = "A page worth reading:\n${site.url("/landed")}.\nShared from another app"

        sharedElsewhere(text)

        // The window that is there has the page, in a new tab after the one that was in front,
        // in front: its page loads, and the field says where it is.
        awaitPage("Landed")
        compose.onAllNodesWithTag("tab").assertCountEquals(2)
        compose.onAllNodesWithTag("tab")[1].assertIsSelected()
        assertEquals(site.url("/landed"), field())

        // The same shared again is a new request, and opens again.
        sharedElsewhere(text)
        compose.waitUntil(15_000) { compose.onAllNodesWithTag("tab").fetchSemanticsNodes().size == 3 }
        compose.onAllNodesWithTag("tab")[2].assertIsSelected()
        awaitPage("Landed")
        // The site was asked for the page twice (it keeps the path of what it is asked for),
        // and for nothing else but what a page shows.
        assertEquals(listOf("/landed", "/landed"), site.requests.drop(asked).filter { it != "/favicon.ico" && it != "/pixel" })
    }
}
