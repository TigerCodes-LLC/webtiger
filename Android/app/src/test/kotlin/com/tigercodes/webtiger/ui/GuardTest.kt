// Guard's mark and its panel (078), drawn against a scripted core: when there is a mark and
// what it says; what the panel says and offers for each way the switches can stand; the request
// each press sends; and that nothing is drawn or asked where the page in front has no site.
package com.tigercodes.webtiger.ui

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.unit.dp
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.GuardLevel
import com.tigercodes.webtiger.core.v1.GuardSwitch
import com.tigercodes.webtiger.core.v1.GuardView
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

private val ON = GuardSwitch.GUARD_SWITCH_ON
private val OFF = GuardSwitch.GUARD_SWITCH_OFF
private val NOTHING = GuardSwitch.GUARD_SWITCH_UNSPECIFIED
private val SECURE = AddressView.Security.SECURITY_SECURE
private val UNSAID = AddressView.Security.SECURITY_UNSPECIFIED

@RunWith(RobolectricTestRunner::class)
class GuardTest {
    @get:Rule val compose = createComposeRule()

    private val core = ScriptedCore(::windowScript)
    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val session = BrowserSession(core, SystemWebViewEngine(FakePages()), scope)
    private var model = BrowserModel(session)

    @After
    fun end() {
        scope.cancel()
    }

    private fun show(private: Boolean = false) {
        if (private) model = BrowserModel(session, asPrivate = true)
        compose.setContent { WebTigerTheme { BrowserWindow(session, model) } }
        compose.waitForIdle()
    }

    /**
     * The core says of the tab in front what Guard is for its page: on or off, which switch
     * says so, what each says, and the site's name ("" for a tab with no page of a site); how
     * the page came, as the mark beside the address says it (nothing for an address on its way
     * and for a load that failed); and the window's Space (0 and no name in a private window).
     */
    private fun says(
        site: String = "example.com",
        on: Boolean = true,
        by: GuardLevel = GuardLevel.GUARD_LEVEL_EVERYWHERE,
        siteSays: GuardSwitch = NOTHING,
        spaceSays: GuardSwitch = NOTHING,
        everywhereOn: Boolean = true,
        security: AddressView.Security = SECURE,
        state: LoadState = LoadState.LOAD_STATE_IDLE,
        tab: Long = 2,
        space: Long = 5,
        spaceName: String = "Work",
    ) {
        compose.runOnIdle {
            val url = if (site.isEmpty()) "" else "https://www.$site/"
            val told =
                snapshot(url = url, display = url.removePrefix("https://").removeSuffix("/"), state = state, webView = if (site.isEmpty()) 0 else 4) {
                    it.copy(
                        tab_id = tab,
                        address = it.address?.copy(security = security),
                        guard = GuardView(on = on, said_by = by, site = siteSays, space = spaceSays, everywhere_on = everywhereOn, site_name = site),
                    )
                }
            core.emit(told.copy(space_id = space, space_name = spaceName, private_window = space == 0L), subscription = 3)
        }
        compose.waitForIdle()
    }

    /** What the core was asked to set, in order: which switch, and what it is to say. */
    private fun asked(): List<String> =
        core.requests.mapNotNull { it.set_guard }.map { set ->
            val says =
                when (set.switch) {
                    ON -> "on"
                    OFF -> "off"
                    else -> "nothing"
                }
            when {
                set.everywhere != null -> "everywhere $says"
                set.space_id != null -> "space ${set.space_id} $says"
                set.tab_id != null -> "tab ${set.tab_id} $says"
                else -> "nowhere $says"
            }
        }

    private fun exists(tag: String): Boolean = compose.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty()

    /** Presses what has `tag`: the mark where it stands in the row, and a thing of the panel's once it is scrolled to. */
    private fun press(tag: String) {
        val inTheRow = tag == "guard-on" || tag == "guard-off"
        if (!inTheRow) compose.onNodeWithTag(tag).performScrollTo()
        compose.onNodeWithTag(tag).performClick()
        compose.waitForIdle()
    }

    @Test
    fun theMarkSaysWhatGuardIsForAPageThatHasArrivedAndIsNotThereOtherwise() {
        show()
        // An empty tab; and a page that is no site's, however it came: no mark.
        says(site = "", security = UNSAID)
        assertFalse(exists("guard-on") || exists("guard-off"))
        says(site = "", security = AddressView.Security.SECURITY_LOCAL)
        assertFalse(exists("guard-on") || exists("guard-off"))

        // A page that has arrived: on, or off, whoever says so; however the page came.
        says()
        compose.onNodeWithTag("guard-on").assertContentDescriptionEquals("Guard is on for this site")
        assertFalse(exists("guard-off"))
        says(on = false, by = GuardLevel.GUARD_LEVEL_SITE, siteSays = OFF)
        compose.onNodeWithTag("guard-off").assertContentDescriptionEquals("Guard is off for this site")
        assertFalse(exists("guard-on"))
        says(on = false, by = GuardLevel.GUARD_LEVEL_SPACE, spaceSays = OFF)
        assertTrue(exists("guard-off"))
        says(on = false, everywhereOn = false)
        assertTrue(exists("guard-off"))
        says(security = AddressView.Security.SECURITY_INSECURE)
        assertTrue(exists("guard-on"))

        // An address on its way from a page, and a load that failed over one: the core still
        // names the site of the page that is there, and the mark waits, as the one beside the
        // address does (029).
        says(security = UNSAID, state = LoadState.LOAD_STATE_LOADING)
        assertFalse(exists("guard-on") || exists("guard-off"))
        assertNotNull("the page that is there still has a site", model.guardPanel)
        says(security = UNSAID, state = LoadState.LOAD_STATE_FAILED)
        assertFalse(exists("guard-on") || exists("guard-off"))

        // What a person typed is no page's: no mark while the field holds it.
        says()
        assertTrue(exists("guard-on"))
        compose.onNodeWithTag("address-field").performTextReplacement("another")
        compose.waitForIdle()
        assertFalse(exists("guard-on") || exists("guard-off"))
    }

    @Test
    fun theMarkTakesAGlyphsRoomAndCanBePressedAsAnyControlCan() {
        show()
        says()
        val mark = compose.onNodeWithTag("guard-on").fetchSemanticsNode()
        val density = mark.layoutInfo.density
        with(density) {
            // What can be pressed: as wide and as tall as any control.
            assertTrue("pressed in ${mark.size.width.toDp()}", mark.size.width.toDp() >= 48.dp)
            assertTrue("pressed in ${mark.size.height.toDp()}", mark.size.height.toDp() >= 48.dp)
        }
        // And the room it takes from the address: a glyph's. The address begins well within
        // what can be pressed, and not after it.
        val field = compose.onNodeWithTag("address-field").fetchSemanticsNode()
        val taken = with(density) { (field.positionInRoot.x - mark.positionInRoot.x - mark.size.width / 2f).toDp() }
        assertTrue("the address begins $taken after the mark's middle", taken < 20.dp)
    }

    @Test
    fun onePressAsksTheCoreToTurnGuardOffForTheSiteAndThePanelSaysWhatTheCoreSaysNext() {
        show()
        says()
        assertFalse(exists("guard-page"))

        press("guard-on")
        // On, with nothing turned: the sentence, the one press, and no way back to offer.
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is on for example.com.")
        compose.onNodeWithTag("guard-site").assertTextEquals("Turn Off for This Site")
        assertFalse(exists("guard-site-follow"))
        assertEquals(emptyList<String>(), asked())

        press("guard-site")
        // The core is asked, for the site of the tab in front; nothing is changed here.
        assertEquals(listOf("tab 2 off"), asked())
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is on for example.com.")

        // The core says so: the panel, still open, says off and why, and offers the way back.
        says(on = false, by = GuardLevel.GUARD_LEVEL_SITE, siteSays = OFF)
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is off for example.com because you turned it off for this site.")
        compose.onNodeWithTag("guard-site").assertTextEquals("Turn On for This Site")
        compose.onNodeWithTag("guard-site-follow").assertTextEquals("Use This Space’s Setting")

        press("guard-site-follow")
        assertEquals(listOf("tab 2 off", "tab 2 nothing"), asked())
        press("guard-site")
        assertEquals(listOf("tab 2 off", "tab 2 nothing", "tab 2 on"), asked())

        // Put away: the window again, and its mark says what the core said last.
        press("guard-done")
        assertFalse(exists("guard-page"))
        assertTrue(exists("guard-off"))
    }

    @Test
    fun theSentenceSaysWhichSwitchTurnedGuardOffAndWhenTheSiteTurnedItOn() {
        show()
        says()
        press("guard-on")
        says(on = false, by = GuardLevel.GUARD_LEVEL_SPACE, spaceSays = OFF)
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is off for example.com because it is off in this Space.")
        compose.onNodeWithTag("guard-site").assertTextEquals("Turn On for This Site")
        assertFalse("the site says nothing: no way back", exists("guard-site-follow"))
        says(on = false, everywhereOn = false)
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is off for example.com because it is off everywhere.")
        // On because the site says so, over a Space that is off: says why, and offers the way back.
        says(on = true, by = GuardLevel.GUARD_LEVEL_SITE, siteSays = ON, spaceSays = OFF)
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is on for example.com because you turned it on for this site.")
        compose.onNodeWithTag("guard-site").assertTextEquals("Turn Off for This Site")
        assertTrue(exists("guard-site-follow"))
        // On by the Space is plain "on".
        says(on = true, by = GuardLevel.GUARD_LEVEL_SPACE, spaceSays = ON, everywhereOn = false)
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is on for example.com.")
        // Another site in front: the panel is about that one.
        says(site = "example.org", tab = 9)
        compose.onNodeWithTag("guard-says").assertTextEquals("Guard is on for example.org.")
        press("guard-site")
        assertEquals(listOf("tab 9 off"), asked())
    }

    @Test
    fun theSpacesSwitchAndEverywheresAreBehindMoreAndEachAsksTheCore() {
        show()
        says(spaceSays = ON, by = GuardLevel.GUARD_LEVEL_SPACE, everywhereOn = false)
        press("guard-on")
        assertFalse("a step further in", exists("guard-space-on") || exists("guard-everywhere-on"))

        press("guard-more")
        // Each switch as it stands, whatever Guard is for the page.
        compose.onNodeWithTag("guard-space-on").assertIsSelected()
        compose.onNodeWithTag("guard-space-off").assertIsNotSelected()
        compose.onNodeWithTag("guard-space-follow").assertIsNotSelected()
        compose.onNodeWithTag("guard-everywhere-off").assertIsSelected()
        compose.onNodeWithTag("guard-everywhere-on").assertIsNotSelected()

        press("guard-space-off")
        press("guard-space-follow")
        press("guard-space-on")
        press("guard-everywhere-on")
        press("guard-everywhere-off")
        assertEquals(listOf("space 5 off", "space 5 nothing", "space 5 on", "everywhere on", "everywhere off"), asked())

        // What the core says next is what is marked: nothing was changed here.
        compose.onNodeWithTag("guard-space-on").assertIsSelected()
        says(spaceSays = NOTHING, by = GuardLevel.GUARD_LEVEL_EVERYWHERE, everywhereOn = true)
        compose.onNodeWithTag("guard-space-follow").assertIsSelected()
        compose.onNodeWithTag("guard-space-on").assertIsNotSelected()
        compose.onNodeWithTag("guard-everywhere-on").assertIsSelected()

        // "More" again puts them away.
        press("guard-more")
        assertFalse(exists("guard-space-on") || exists("guard-everywhere-on"))
    }

    @Test
    fun aPrivateWindowHasNoSpacesSwitchAndItsWayBackSaysEverywhere() {
        show(private = true)
        says(on = false, by = GuardLevel.GUARD_LEVEL_SITE, siteSays = OFF, space = 0, spaceName = "")
        press("guard-off")
        compose.onNodeWithTag("guard-site-follow").assertTextEquals("Use the Setting for Everywhere")
        press("guard-more")
        assertFalse("a private window has no Space", exists("guard-space-on") || exists("guard-space-off") || exists("guard-space-follow"))
        compose.onNodeWithTag("guard-everywhere-on").assertIsSelected()

        press("guard-site-follow")
        press("guard-everywhere-off")
        // And whoever asks the model for a Space's switch there asks the core nothing.
        compose.runOnIdle { model.setGuardForSpace(OFF) }
        assertEquals(listOf("tab 2 nothing", "everywhere off"), asked())
    }

    @Test
    fun withNoPageOfASiteNothingIsAskedForASiteAndThePanelDoesNotOpen() {
        show()
        says(site = "", security = UNSAID)
        compose.runOnIdle {
            model.openGuard()
            model.setGuardForSite(OFF)
        }
        compose.waitForIdle()
        assertFalse(exists("guard-page"))
        assertNull(model.guardPanel)
        assertEquals(emptyList<String>(), asked())

        // What was asked for with no site is not remembered: a page arriving opens nothing.
        says()
        assertFalse(exists("guard-page"))
        // With a page it opens; and when the page in front has no site any more (another tab
        // came in front, an empty one), it is not shown.
        press("guard-on")
        assertTrue(exists("guard-page"))
        says(site = "", security = UNSAID, tab = 4)
        assertFalse(exists("guard-page"))
        assertFalse("the model says so too, whoever draws from it", model.showsGuard)
        // Put away, it stays away when a page is there again.
        compose.runOnIdle { model.closeGuard() }
        says()
        assertFalse(exists("guard-page"))
    }

    @Test
    fun moreSaysWhetherItIsOpenToAScreenReader() {
        show()
        says()
        press("guard-on")
        fun state() = compose.onNodeWithTag("guard-more").fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription)
        assertEquals("Off", state())
        press("guard-more")
        assertEquals("On", state())
    }
}
