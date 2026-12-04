// Several Spaces (024) in the app itself on a device, in fake mode: the real core, the real
// WebView, the window on a real screen. A Space is made from the chip in the strip of tabs, the
// window shows it, and its tabs and its logins are its own.
package com.tigercodes.webtiger

import android.content.Intent
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.accessibility.disableAccessibilityChecks
import androidx.compose.ui.test.junit4.accessibility.enableAccessibilityChecks
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.tryPerformAccessibilityChecks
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
internal class AppSpacesTest {
    @get:Rule val compose = createEmptyComposeRule()

    private lateinit var scenario: ActivityScenario<MainActivity>

    /** The process's one site: the app's core starts once, and every window opens on it. */
    private val site get() = AppWindowTest.site

    @Before
    fun launch() {
        InstrumentationRegistry.getInstrumentation().setInTouchMode(true)
        val intent =
            Intent(ApplicationProvider.getApplicationContext(), MainActivity::class.java)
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

    private fun type(address: String) {
        compose.onNodeWithTag("address-field").performClick()
        compose.onNodeWithTag("address-field").performTextReplacement(address)
        compose.onNodeWithTag("address-field").performImeAction()
    }

    /** What the chip says to a screen reader: "Space: " and the name of the Space the window shows. */
    private fun chip(): String =
        compose
            .onNodeWithTag("space-chip")
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsProperties.ContentDescription)
            .orEmpty()
            .joinToString()

    private fun awaitSpace(name: String) {
        try {
            compose.waitUntil(15_000) { chip() == "Space: $name" }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("the window never showed the Space <$name>; its chip says <${chip()}>")
        }
    }

    private fun awaitTag(tag: String) {
        try {
            compose.waitUntil(15_000) { compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            // The names of the window's own controls, never what is in them.
            throw AssertionError("<$tag> never showed; the window has ${tags()}")
        }
    }

    /** Waits for the thing of this tag to say these words. */
    private fun awaitText(tag: String, words: String) {
        val says = androidx.compose.ui.test.hasTestTag(tag) and androidx.compose.ui.test.hasText(words)
        try {
            compose.waitUntil(15_000) { compose.onAllNodes(says).fetchSemanticsNodes().isNotEmpty() }
        } catch (_: androidx.compose.ui.test.ComposeTimeoutException) {
            throw AssertionError("<$tag> never said <$words>")
        }
    }

    /** The test tags of everything the window shows. */
    private fun tags(): List<String> {
        val found = mutableListOf<String>()

        fun walk(node: androidx.compose.ui.semantics.SemanticsNode) {
            node.config.getOrNull(SemanticsProperties.TestTag)?.let(found::add)
            node.children.forEach(::walk)
        }
        compose.onAllNodes(androidx.compose.ui.test.isRoot(), useUnmergedTree = true).fetchSemanticsNodes().forEach(::walk)
        return found
    }

    /** Opens the list of Spaces, and waits for the core's answer to be in it: the app's own Space is always there. */
    private fun openSpaces() {
        compose.onNodeWithTag("space-chip").performClick()
        awaitTag("spaces-new")
        awaitTag("space-1")
    }

    /**
     * A Space is made with logins of its own: the window shows it, with one empty tab, and a
     * site that knows who is signed in in the first Space does not know them here. Back in the
     * first Space its tab is as it was left. A Space made to share the first one's logins is
     * signed in as the first is. Android's accessibility checks pass over the list and the page
     * that makes a Space.
     *
     * The cookie is one for the session only. The Spaces are this process's: the fake core's
     * store is in memory, and no other test makes one, so they are the second and the third.
     * With them made, a tab is moved from one to another (090): see below.
     */
    @Test
    fun aSpaceIsMadeAndKeepsItsTabsAndItsLoginsApart() {
        compose.enableAccessibilityChecks()
        try {
            awaitPage("Home")
            type(site.url("/session?v=ada"))
            awaitPage("Session")
            awaitSpace("Home")

            // The list: the one Space there is, which the window shows.
            openSpaces()
            compose.onNodeWithTag("space-1").assertTextEquals("Home", "Shown")
            compose.onRoot().tryPerformAccessibilityChecks()

            // The page that makes one: nothing is made of no name.
            compose.onNodeWithTag("spaces-new").performClick()
            awaitTag("space-name")
            compose.onNodeWithTag("space-make").assertIsNotEnabled()
            compose.onNodeWithTag("space-name").performTextInput("Work")
            compose.onNodeWithTag("space-make").assertIsEnabled()
            compose.onRoot().tryPerformAccessibilityChecks()
            // (The page is longer than a phone's screen has room for above the keyboard since
            // it has the icons too, 050: the button is moved to before it is pressed.)
            compose.onNodeWithTag("space-make").performScrollTo().performClick()

            // The window shows it: one empty tab, and logins of its own.
            awaitSpace("Work")
            awaitTag("empty-tab")
            compose.onAllNodesWithTag("tab").assertCountEquals(1)
            compose.onAllNodesWithTag("spaces").assertCountEquals(0)
            type(site.url("/whoami"))
            awaitPage("who=none")

            // Back in the first Space, its tab is as it was left, signed in as it was.
            openSpaces()
            compose.onNodeWithTag("space-2").assertTextEquals("Work", "Shown")
            compose.onNodeWithTag("space-1").performClick()
            awaitSpace("Home")
            awaitPage("Session")
            compose.onAllNodesWithTag("tab").assertCountEquals(1)
            type(site.url("/whoami"))
            awaitPage("who=ada")

            // A Space that shares the first one's logins is signed in where the first is.
            openSpaces()
            compose.onNodeWithTag("spaces-new").performClick()
            awaitTag("space-name")
            compose.onNodeWithTag("space-name").performTextInput("Project")
            compose.onNodeWithTag("space-logins-shared").performClick()
            compose.onNodeWithTag("space-make").performScrollTo().performClick()
            awaitSpace("Project")
            awaitTag("empty-tab")
            type(site.url("/whoami"))
            awaitPage("who=ada")

            // The list says who shares; and Work is as it was left, signed in as nobody.
            openSpaces()
            compose.onNodeWithTag("space-1").assertTextEquals("Home", "Shares logins with Project")
            compose.onNodeWithTag("space-2").assertTextEquals("Work")
            compose.onNodeWithTag("space-3").assertTextEquals("Project", "Shares logins with Home", "Shown")
            compose.onNodeWithTag("space-2").performClick()
            awaitSpace("Work")
            awaitPage("who=none")

            // The Space the window shows is named: the field holds the name it has, and the
            // chip and the list say the new one.
            openSpaces()
            compose.onNodeWithTag("spaces-rename").performClick()
            awaitTag("space-save")
            compose.onNodeWithTag("space-name").assert(androidx.compose.ui.test.hasText("Work"))
            // It was given a colour nobody had when it was made (025): the first there is.
            compose.onNodeWithTag("space-colour").assertTextEquals("Colour: Red")
            compose.onRoot().tryPerformAccessibilityChecks()
            compose.onNodeWithTag("space-name").performTextReplacement("Office")
            compose.onNodeWithTag("space-colour-green").performScrollTo().performClick()
            compose.onNodeWithTag("space-colour").assertTextEquals("Colour: Green")
            compose.onNodeWithTag("space-save").performScrollTo().performClick()
            awaitSpace("Office")
            compose.onAllNodesWithTag("spaces").assertCountEquals(0)
            awaitPage("who=none")
            openSpaces()
            compose.onNodeWithTag("space-2").assertTextEquals("Office", "Shown")
            // And the colour it was given is the one it has.
            compose.onNodeWithTag("spaces-rename").performClick()
            awaitTag("space-save")
            compose.onNodeWithTag("space-colour").assertTextEquals("Colour: Green")
            compose.onNodeWithTag("space-colour-green").assertIsSelected()
            // Its place in the list (091): the second of three. Moved down it is the last,
            // which has nowhere down to go; moved up again it is where it was, which is where
            // every other test of this process finds it.
            compose.onNodeWithTag("space-order-place").performScrollTo().assertTextEquals("Place in the list: 2 of 3")
            compose.onNodeWithTag("space-order-down").performScrollTo().performClick()
            awaitText("space-order-place", "Place in the list: 3 of 3")
            compose.onNodeWithTag("space-order-down").assertIsNotEnabled()
            compose.onNodeWithTag("space-order-up").performScrollTo().performClick()
            awaitText("space-order-place", "Place in the list: 2 of 3")
            compose.onNodeWithTag("space-order-down").assertIsEnabled()
            // Back to the window, by the page's own buttons.
            compose.onNodeWithTag("space-back").performScrollTo().performClick()
            awaitTag("spaces-done")
            compose.onNodeWithTag("spaces-done").performClick()
            aTabIsMovedToAnotherSpace()
        } finally {
            compose.disableAccessibilityChecks()
        }
    }

    /** How often the site was asked who is signed in. */
    private fun askedWho(): Int = site.requests.count { it == "/whoami" }

    /** Opens the page that asks which Space the tab that is `place`th in the strip is moved to, from the tab's menu. */
    private fun askToMove(place: Int) {
        compose.onAllNodesWithTag("tab")[place].performScrollTo().performTouchInput { longClick() }
        awaitTag("move-to-space")
        compose.onNodeWithTag("move-to-space").performClick()
        awaitTag("space-move")
    }

    /**
     * A tab moved to another Space (090), among the Spaces this test made: Office has logins
     * of its own, and Project has Home's. Office's tab, which says nobody is signed in, is
     * moved to Project: the page says Project's logins are others; Office is left with an empty
     * tab and the window stays on it; nothing is loaded behind; and in Project the tab loads
     * when it is pressed, once, and says who is signed in there. It is then moved on to Home,
     * whose logins are Project's: the page says nothing of other logins, and the tab's page
     * goes with it, which the site is not asked for again.
     */
    private fun aTabIsMovedToAnotherSpace() {
        awaitSpace("Office")
        awaitPage("who=none")
        askToMove(0)
        awaitTag("space-move-3")
        compose.onNodeWithTag("space-move-1").assertTextEquals("Home", "Other logins: its page loads again there.")
        compose.onNodeWithTag("space-move-3").assertTextEquals("Project", "Other logins: its page loads again there.")
        compose.onAllNodesWithTag("space-move-2").assertCountEquals(0)
        compose.onRoot().tryPerformAccessibilityChecks()
        // The checks end here. What follows scrolls the strip to a tab that is not its first,
        // and the tab left half out of sight at the strip's edge is then narrower than a
        // finger: that is a row that scrolls, and no fault of anything's.
        compose.disableAccessibilityChecks()
        val before = askedWho()
        compose.onNodeWithTag("space-move-3").performClick()
        awaitTag("empty-tab")
        compose.onAllNodesWithTag("space-move").assertCountEquals(0)
        awaitSpace("Office")

        // In Project it is the last, asleep, saying what it said; pressed, it loads anew.
        openSpaces()
        compose.onNodeWithTag("space-3").performClick()
        awaitSpace("Project")
        compose.onAllNodesWithTag("tab").assertCountEquals(2)
        compose.onAllNodesWithText("who=none", useUnmergedTree = true).assertCountEquals(1)
        assertEquals("its page is not loaded until it is looked at", before, askedWho())
        compose.onAllNodesWithTag("tab")[1].performScrollTo().performClick()
        compose.waitUntil(15_000) { compose.onAllNodesWithText("who=none", useUnmergedTree = true).fetchSemanticsNodes().isEmpty() }
        awaitPage("who=ada")
        assertEquals("loaded anew, once, under Project's logins", before + 1, askedWho())

        // On to Home, with the same logins: its page goes with it.
        askToMove(1)
        awaitTag("space-move-1")
        compose.onNodeWithTag("space-move-1").assertTextEquals("Home")
        compose.onNodeWithTag("space-move-2").assertTextEquals("Office", "Other logins: its page loads again there.")
        compose.onNodeWithTag("space-move-1").performClick()
        compose.waitUntil(15_000) { compose.onAllNodesWithTag("tab").fetchSemanticsNodes().size == 1 }
        openSpaces()
        compose.onNodeWithTag("space-1").performClick()
        awaitSpace("Home")
        compose.onAllNodesWithTag("tab").assertCountEquals(2)
        compose.onAllNodesWithTag("tab")[1].performScrollTo().performClick()
        awaitPage("who=ada")
        assertEquals("the page came with the tab: the site is not asked again", before + 1, askedWho())
    }
}
