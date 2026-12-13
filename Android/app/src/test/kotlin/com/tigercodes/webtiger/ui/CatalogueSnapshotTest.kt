// The design catalogue as pictures (004 §4): the token sections and each state of the window,
// in the light and the dark theme, drawn on the JVM and compared with the pictures checked in.
package com.tigercodes.webtiger.ui

import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.unit.dp
import com.tigercodes.webtiger.design.TokenColor
import com.tigercodes.webtiger.design.Tokens
import com.tigercodes.webtiger.design.WebTigerTheme
import java.io.File
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val LIGHT = "w411dp-h320dp-notnight-xhdpi"
private const val DARK = "w411dp-h320dp-night-xhdpi"

// Tall enough for the Downloads list's five downloads, each in a different state, and what follows them.
private const val LIST_LIGHT = "w411dp-h560dp-notnight-xhdpi"
private const val LIST_DARK = "w411dp-h560dp-night-xhdpi"

/** Tall enough for every tab of what is awake (056), and the counts under them. */
private const val AWAKE_LIGHT = "w411dp-h760dp-notnight-xhdpi"
private const val AWAKE_DARK = "w411dp-h760dp-night-xhdpi"
/** Tall enough for Guard's panel with every switch shown, the way to a person's rules and its "Done" under them (078, 079). */
private const val PANEL_LIGHT = "w411dp-h900dp-notnight-xhdpi"
private const val PANEL_DARK = "w411dp-h900dp-night-xhdpi"

/** Taller than Guard's panel: the page of link rules, with three rules under what adds one (087). */
private const val LINKS_LIGHT = "w411dp-h1100dp-notnight-xhdpi"
private const val LINKS_DARK = "w411dp-h1100dp-night-xhdpi"
// Tall enough for every token: the colours a Space can have are nine of them (025).
private const val TALL_LIGHT = "w411dp-h1300dp-notnight-xhdpi"
private const val TALL_DARK = "w411dp-h1300dp-night-xhdpi"

/** The states of the window whose bar is taller than the window's usual picture: drawn at a list's height, so that all of it is seen. */
private val TALL_STATES =
    setOf(
        CatalogueState.PROMPT_SIGN_IN_AGAIN,
        CatalogueState.SEARCH_QUESTION,
        CatalogueState.SEARCH_CHANGE,
        // A menu's choices, all of them: more than a window's picture has room for.
        CatalogueState.LINK_MENU,
        CatalogueState.PICTURE_MENU,
        CatalogueState.PICTURE_LINK_MENU,
    )

/**
 * The states of the window that are a page of words: a failed page with the way to go on past a
 * certificate under it, and with the warning (026); and one that offers its address in the clear
 * (075). Drawn as tall as a page, so that the button under the warning is in the picture.
 */
private val PAGE_STATES = setOf(CatalogueState.FAILED_CERTIFICATE, CatalogueState.FAILED_CERTIFICATE_WARNING, CatalogueState.FAILED_IN_THE_CLEAR)

/** How tall a state's picture is. */
private enum class Height { USUAL, TALL, PAGE }

private fun heightOf(state: CatalogueState): Height =
    when (state) {
        in PAGE_STATES -> Height.PAGE
        in TALL_STATES -> Height.TALL
        else -> Height.USUAL
    }

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class CatalogueSnapshotTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    /** Draws what the activity shows, once nothing is left to do. */
    private fun verify(name: String) {
        compose.waitForIdle()
        Snapshots.verify(Snapshots.picture(compose.activity.window.decorView), name)
    }

    private fun show(content: @Composable () -> Unit) {
        compose.setContent { WebTigerTheme { Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background, content = content) } }
    }

    private fun tokens(theme: String) {
        show { CatalogueTokens(Modifier.padding(Tokens.Space.l)) }
        verify("tokens-$theme")
    }

    private fun windows(theme: String, height: Height = Height.USUAL) {
        var state by mutableStateOf(CatalogueState.EMPTY)
        show { key(state) { CatalogueWindow(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueState.entries.filter { heightOf(it) == height }) {
            state = next
            verify("window-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun historyLists(theme: String) {
        var state by mutableStateOf(CatalogueHistory.LIST)
        show { key(state) { CatalogueHistoryList(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueHistory.entries) {
            state = next
            verify("history-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun downloadsLists(theme: String) {
        var state by mutableStateOf(CatalogueDownloads.LIST)
        show { key(state) { CatalogueDownloadsList(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueDownloads.entries) {
            state = next
            verify("downloads-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun permissionsLists(theme: String) {
        var state by mutableStateOf(CataloguePermissions.LIST)
        show { key(state) { CataloguePermissionsList(state, Modifier.fillMaxSize()) } }
        for (next in CataloguePermissions.entries) {
            state = next
            verify("permissions-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun archiveLists(theme: String) {
        var state by mutableStateOf(CatalogueArchive.LIST)
        show { key(state) { CatalogueArchiveList(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueArchive.entries) {
            state = next
            verify("archive-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun guardPages(theme: String) {
        var state by mutableStateOf(CatalogueGuard.ON)
        show { key(state) { CatalogueGuardPage(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueGuard.entries) {
            state = next
            verify("guard-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun rulesPages(theme: String) {
        var state by mutableStateOf(CatalogueRules.NONE)
        show { key(state) { CatalogueRulesPage(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueRules.entries) {
            state = next
            verify("rules-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun listsPages(theme: String) {
        var state by mutableStateOf(CatalogueLists.NONE)
        show { key(state) { CatalogueListsPage(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueLists.entries) {
            state = next
            verify("lists-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun linksPages(theme: String) {
        var state by mutableStateOf(CatalogueLinks.NONE)
        show { key(state) { CatalogueLinksPage(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueLinks.entries) {
            state = next
            verify("links-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun importPages(theme: String) {
        var state by mutableStateOf(CatalogueImport.REFUSED)
        show { key(state) { CatalogueImportPage(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueImport.entries) {
            state = next
            verify("import-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun awakeLists(theme: String) {
        var state by mutableStateOf(CatalogueAwake.LIST)
        show { key(state) { CatalogueAwakeList(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueAwake.entries) {
            state = next
            verify("awake-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun spacesLists(theme: String) {
        var state by mutableStateOf(CatalogueSpaces.LIST)
        show { key(state) { CatalogueSpacesList(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueSpaces.entries) {
            state = next
            verify("spaces-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun groupPages(theme: String) {
        var state by mutableStateOf(CatalogueGroups.NEW)
        show { key(state) { CatalogueGroupPage(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueGroups.entries) {
            state = next
            verify("group-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun spaceMovePages(theme: String) {
        var state by mutableStateOf(CatalogueSpaceMove.CHOOSING)
        show { key(state) { CatalogueSpaceMovePage(state, Modifier.fillMaxSize()) } }
        for (next in CatalogueSpaceMove.entries) {
            state = next
            verify("space-move-${next.name.lowercase().replace('_', '-')}-$theme")
        }
    }

    private fun startFailed(theme: String) {
        show { StartFailed("store.open") }
        verify("start-failed-$theme")
    }

    @Test @Config(qualifiers = TALL_LIGHT)
    fun theTokenSectionsInTheLightTheme() = tokens("light")

    @Test @Config(qualifiers = TALL_DARK)
    fun theTokenSectionsInTheDarkTheme() = tokens("dark")

    @Test @Config(qualifiers = LIGHT)
    fun everyStateOfTheWindowInTheLightTheme() = windows("light")

    @Test @Config(qualifiers = DARK)
    fun everyStateOfTheWindowInTheDarkTheme() = windows("dark")

    @Test @Config(qualifiers = LIST_LIGHT)
    fun theWindowsTallStatesInTheLightTheme() = windows("light", Height.TALL)

    @Test @Config(qualifiers = LIST_DARK)
    fun theWindowsTallStatesInTheDarkTheme() = windows("dark", Height.TALL)

    @Test @Config(qualifiers = "w411dp-h820dp-notnight-xhdpi")
    fun theWindowsPagesOfWordsInTheLightTheme() = windows("light", Height.PAGE)

    @Test @Config(qualifiers = "w411dp-h820dp-night-xhdpi")
    fun theWindowsPagesOfWordsInTheDarkTheme() = windows("dark", Height.PAGE)

    @Test @Config(qualifiers = LIGHT)
    fun everyStateOfTheHistoryListInTheLightTheme() = historyLists("light")

    @Test @Config(qualifiers = DARK)
    fun everyStateOfTheHistoryListInTheDarkTheme() = historyLists("dark")

    @Test @Config(qualifiers = LIST_LIGHT)
    fun everyStateOfTheDownloadsListInTheLightTheme() = downloadsLists("light")

    @Test @Config(qualifiers = LIST_DARK)
    fun everyStateOfTheDownloadsListInTheDarkTheme() = downloadsLists("dark")

    @Test @Config(qualifiers = LIGHT)
    fun everyStateOfThePermissionsListInTheLightTheme() = permissionsLists("light")

    @Test @Config(qualifiers = DARK)
    fun everyStateOfThePermissionsListInTheDarkTheme() = permissionsLists("dark")

    /**
     * A window as wide as a tablet's: the chip has room for the Space's name (024), and the
     * strip for a row with Groups (041), of which a phone's shows the beginning.
     */
    private fun wideWindow(theme: String) {
        var state by mutableStateOf(CatalogueState.TABS)
        show { key(state) { CatalogueWindow(state, Modifier.fillMaxSize()) } }
        for (next in listOf(CatalogueState.TABS, CatalogueState.GROUPS)) {
            state = next
            verify("window-${next.name.lowercase()}-wide-$theme")
        }
    }

    @Test @Config(qualifiers = "w720dp-h320dp-notnight-xhdpi")
    fun aWideWindowInTheLightTheme() = wideWindow("light")

    @Test @Config(qualifiers = "w720dp-h320dp-night-xhdpi")
    fun aWideWindowInTheDarkTheme() = wideWindow("dark")

    /** A window wide enough for each of two pages to have its share (092), the line between them moved. */
    private fun twoPagesShared(theme: String) {
        show { CatalogueWindow(CatalogueState.SPLIT_SHARED, Modifier.fillMaxSize()) }
        verify("window-split-shared-wide-$theme")
    }

    @Test @Config(qualifiers = "w1000dp-h560dp-notnight-xhdpi")
    fun twoPagesSharingTheWidthInTheLightTheme() = twoPagesShared("light")

    @Test @Config(qualifiers = "w1000dp-h560dp-night-xhdpi")
    fun twoPagesSharingTheWidthInTheDarkTheme() = twoPagesShared("dark")

    /**
     * The state of three pages (093) is what a core would say of three. The pictures' own check
     * lets a frame and a line move over pages with nothing on them: a state of two pages passed
     * for it. So what the window is told is checked here.
     */
    @Test
    fun theStateOfThreePagesIsThreePagesWithTheirShares() {
        val said = CatalogueState.SPLIT_THREE.snapshot
        assertEquals(listOf(450, 300, 250), said.panes.map { it.share })
        assertEquals("three tabs", 3, said.panes.map { it.tab_id }.toSet().size)
        assertEquals("the page in use first", said.tab?.tab_id, said.panes.first().tab_id)
        assertEquals("each of the three of the split, in the row", said.panes.map { it.tab_id }, said.tabs.filter { it.split_id == 1L }.map { it.tab_id })
    }

    /** A window as wide as the widest tablet, near enough, for three pages side by side (093), each with a share of its own. */
    private fun threePages(theme: String) {
        show { CatalogueWindow(CatalogueState.SPLIT_THREE, Modifier.fillMaxSize()) }
        verify("window-split-three-wide-$theme")
    }

    @Test @Config(qualifiers = "w1400dp-h560dp-notnight-xhdpi")
    fun threePagesInTheLightTheme() = threePages("light")

    @Test @Config(qualifiers = "w1400dp-h560dp-night-xhdpi")
    fun threePagesInTheDarkTheme() = threePages("dark")

    /** A window wide enough for two pages side by side (084), and tall enough to be no short one. */
    private fun twoPages(theme: String) {
        var state by mutableStateOf(CatalogueState.SPLIT)
        show { key(state) { CatalogueWindow(state, Modifier.fillMaxSize()) } }
        for (next in listOf(CatalogueState.SPLIT, CatalogueState.SPLIT_NEW)) {
            state = next
            verify("window-${next.name.lowercase().replace('_', '-')}-wide-$theme")
        }
    }

    @Test @Config(qualifiers = "w720dp-h560dp-notnight-xhdpi")
    fun aWindowWithTwoPagesInTheLightTheme() = twoPages("light")

    @Test @Config(qualifiers = "w720dp-h560dp-night-xhdpi")
    fun aWindowWithTwoPagesInTheDarkTheme() = twoPages("dark")

    /** A window wide enough for a sidebar, with its tabs down the side (043): tall enough for every row. */
    private fun sidebar(theme: String) {
        show { CatalogueWindow(CatalogueState.SIDEBAR, Modifier.fillMaxSize()) }
        verify("window-sidebar-wide-$theme")
    }

    @Test @Config(qualifiers = "w720dp-h560dp-notnight-xhdpi")
    fun aWindowWithItsTabsAtTheSideInTheLightTheme() = sidebar("light")

    @Test @Config(qualifiers = "w720dp-h560dp-night-xhdpi")
    fun aWindowWithItsTabsAtTheSideInTheDarkTheme() = sidebar("dark")

    /** What is playing among the window's tabs (110): the row at the sidebar's foot, playing and paused. */
    private fun playing(theme: String) {
        var state by mutableStateOf(CatalogueState.PLAYING)
        show { key(state) { CatalogueWindow(state, Modifier.fillMaxSize()) } }
        for (next in listOf(CatalogueState.PLAYING, CatalogueState.PLAYING_PAUSED)) {
            state = next
            verify("window-${next.name.lowercase().replace('_', '-')}-wide-$theme")
        }
    }

    @Test @Config(qualifiers = "w720dp-h560dp-notnight-xhdpi")
    fun whatIsPlayingAtTheFootOfTheSidebarInTheLightTheme() = playing("light")

    @Test @Config(qualifiers = "w720dp-h560dp-night-xhdpi")
    fun whatIsPlayingAtTheFootOfTheSidebarInTheDarkTheme() = playing("dark")

    /**
     * A Preview over a Site (100) in a window wide enough for a sidebar: a panel over the place
     * for pages. (In the phone's pictures of every state, the same state is a sheet over the
     * window.)
     */
    private fun previewPanel(theme: String) {
        show { CatalogueWindow(CatalogueState.PREVIEW, Modifier.fillMaxSize()) }
        verify("window-preview-wide-$theme")
    }

    @Test @Config(qualifiers = "w720dp-h560dp-notnight-xhdpi")
    fun aPreviewInAWideWindowInTheLightTheme() = previewPanel("light")

    @Test @Config(qualifiers = "w720dp-h560dp-night-xhdpi")
    fun aPreviewInAWideWindowInTheDarkTheme() = previewPanel("dark")

    // The Archive (049), under the Library's switch (057): five names, the row moved to show its own.
    @Test @Config(qualifiers = LIST_LIGHT)
    fun everyStateOfTheArchiveInTheLightTheme() = archiveLists("light")

    @Test @Config(qualifiers = LIST_DARK)
    fun everyStateOfTheArchiveInTheDarkTheme() = archiveLists("dark")

    // Guard's panel (078): tall enough for every switch behind "More", and what is under them.
    @Test @Config(qualifiers = PANEL_LIGHT)
    fun everyStateOfGuardsPanelInTheLightTheme() = guardPages("light")

    @Test @Config(qualifiers = PANEL_DARK)
    fun everyStateOfGuardsPanelInTheDarkTheme() = guardPages("dark")

    // The page of a person's rules (079).
    @Test @Config(qualifiers = AWAKE_LIGHT)
    fun everyStateOfThePageOfYourRulesInTheLightTheme() = rulesPages("light")

    @Test @Config(qualifiers = AWAKE_DARK)
    fun everyStateOfThePageOfYourRulesInTheDarkTheme() = rulesPages("dark")

    // The page of lists (081): as tall as Guard's panel, for four lists.
    @Test @Config(qualifiers = PANEL_LIGHT)
    fun everyStateOfThePageOfListsInTheLightTheme() = listsPages("light")

    @Test @Config(qualifiers = PANEL_DARK)
    fun everyStateOfThePageOfListsInTheDarkTheme() = listsPages("dark")

    // The page of link rules (087): as tall, for a rule to add and three rules.
    @Test @Config(qualifiers = LINKS_LIGHT)
    fun everyStateOfThePageOfLinkRulesInTheLightTheme() = linksPages("light")

    @Test @Config(qualifiers = LINKS_DARK)
    fun everyStateOfThePageOfLinkRulesInTheDarkTheme() = linksPages("dark")

    // The import page (085): as tall, for what a file holds and everything left out of it.
    @Test @Config(qualifiers = PANEL_LIGHT)
    fun everyStateOfTheImportPageInTheLightTheme() = importPages("light")

    @Test @Config(qualifiers = PANEL_DARK)
    fun everyStateOfTheImportPageInTheDarkTheme() = importPages("dark")

    // What is awake (056): the last of the switch's names.
    @Test @Config(qualifiers = AWAKE_LIGHT)
    fun everyStateOfWhatIsAwakeInTheLightTheme() = awakeLists("light")

    @Test @Config(qualifiers = AWAKE_DARK)
    fun everyStateOfWhatIsAwakeInTheDarkTheme() = awakeLists("dark")

    // Taller than a list's picture: the page that makes a Space has its name, its logins, the
    // Spaces to share them with, its colour, its icon and what was refused; and the page that
    // edits one has the times its tabs are tidied after, under its icon (049, 050).
    @Test @Config(qualifiers = "w411dp-h1100dp-notnight-xhdpi")
    fun everyStateOfTheSpacesInTheLightTheme() = spacesLists("light")

    @Test @Config(qualifiers = "w411dp-h1100dp-night-xhdpi")
    fun everyStateOfTheSpacesInTheDarkTheme() = spacesLists("dark")

    // As tall as the Spaces' pages: the colours take two rows, and the buttons are under what
    // was refused.
    @Test @Config(qualifiers = "w411dp-h820dp-notnight-xhdpi")
    fun everyStateOfTheGroupPageInTheLightTheme() = groupPages("light")

    @Test @Config(qualifiers = "w411dp-h820dp-night-xhdpi")
    fun everyStateOfTheGroupPageInTheDarkTheme() = groupPages("dark")

    // The page that asks which Space a tab is moved to (090): as tall as a Group's page.
    @Test @Config(qualifiers = "w411dp-h820dp-notnight-xhdpi")
    fun everyStateOfThePageThatMovesATabToAnotherSpaceInTheLightTheme() = spaceMovePages("light")

    @Test @Config(qualifiers = "w411dp-h820dp-night-xhdpi")
    fun everyStateOfThePageThatMovesATabToAnotherSpaceInTheDarkTheme() = spaceMovePages("dark")

    /** The phone's switcher (047) over a phone's window: as tall as a page, for every row. */
    private fun switcher(theme: String) {
        show { CatalogueSwitcher(Modifier.fillMaxSize()) }
        verify("switcher-$theme")
    }

    @Test @Config(qualifiers = "w411dp-h820dp-notnight-xhdpi")
    fun thePhonesSwitcherInTheLightTheme() = switcher("light")

    @Test @Config(qualifiers = "w411dp-h820dp-night-xhdpi")
    fun thePhonesSwitcherInTheDarkTheme() = switcher("dark")

    @Test @Config(qualifiers = LIGHT)
    fun startFailedInTheLightTheme() = startFailed("light")

    @Test @Config(qualifiers = DARK)
    fun startFailedInTheDarkTheme() = startFailed("dark")

    /** A page full screen (112): the notice at the top of the screen, over the page. */
    private fun fullScreen(theme: String) {
        show { CatalogueFullScreen(Modifier.fillMaxSize()) }
        verify("window-full-screen-$theme")
    }

    @Test @Config(qualifiers = LIGHT)
    fun aPageFullScreenInTheLightTheme() = fullScreen("light")

    @Test @Config(qualifiers = DARK)
    fun aPageFullScreenInTheDarkTheme() = fullScreen("dark")

    /**
     * The words of a failure at twice the text size, on a screen as narrow as any: they wrap and
     * scroll, and none runs off the screen. (Apple's audit found the same page's words cut short
     * on the iPhone Duo's simulator; here they ran off both ends of the space they had.)
     */
    @Test @Config(qualifiers = "w320dp-h480dp-notnight-xhdpi", fontScale = 2f)
    fun aFailedPageAtTwiceTheTextSize() {
        show { FailedPage(code = "net.dns", onRetry = {}) }
        verify("failed-largest-text-light")
    }

    // The catalogue's lists, and the comparison itself

    @Test
    fun everyTokenIsInTheCatalogue() {
        // Design/tokens.json, found from where the pictures are kept: Android/app/src/test/snapshots.
        var root = File(checkNotNull(System.getProperty("webtiger.snapshots")))
        repeat(5) { root = checkNotNull(root.parentFile) }
        val file = JSONObject(File(root, "Design/tokens.json").readText())
        assertEquals("every colour, by its name", file.getJSONObject("color").keys().asSequence().toSet(), Tokens.Catalogue.colors.map { it.first }.toSet())
        for ((group, listed) in listOf("space" to Tokens.Catalogue.space, "radius" to Tokens.Catalogue.radius, "size" to Tokens.Catalogue.size)) {
            val written = file.getJSONObject(group)
            assertEquals(group, written.keys().asSequence().associateWith { written.getDouble(it) }, listed.associate { it.first to it.second.value.toDouble() })
        }
    }

    @Test @Config(qualifiers = "w200dp-h100dp-notnight-mdpi")
    fun theComparisonSeesAChange() {
        var colour by mutableStateOf(Tokens.Palette.accent)
        compose.setContent { Box(Modifier.fillMaxSize().background(Color.White)) { Swatch(colour) } }
        compose.waitForIdle()
        val view = compose.activity.window.decorView
        val accent = Snapshots.picture(view)
        assertEquals("the same view is the same picture", 0.0, Snapshots.difference(accent, Snapshots.picture(view)).first, 0.0)

        // Another colour in the same place.
        colour = Tokens.Palette.secure
        compose.waitForIdle()
        val changed = Snapshots.difference(Snapshots.picture(view), accent).first
        val swatch = 60.0 * 60.0 / (view.width * view.height)
        assertEquals("every pixel of the swatch differs, and no other", swatch, changed, 0.01)
        assertTrue("a recoloured swatch is a failure", changed > Snapshots.SHARE_TOLERANCE)
    }

    @Composable
    private fun Swatch(colour: TokenColor) {
        Box(Modifier.size(60.dp).background(colour.light))
    }
}
