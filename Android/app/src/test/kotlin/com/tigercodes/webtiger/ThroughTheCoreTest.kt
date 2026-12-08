// The whole Android shell above the WebView, over the real Rust core: the window's model, the
// session, the engine adapter and the page tracker, with the core deciding and the shell
// drawing. The one thing that is not real is the WebView: its callbacks are made by the test,
// in the order a WebView makes them. (On a device, AppWindowTest does this with a real WebView:
// 003 §8.)
package com.tigercodes.webtiger

import com.tigercodes.webtiger.core.NativeCore
import com.tigercodes.webtiger.core.v1.AddressView
import com.tigercodes.webtiger.core.v1.CoreConfig
import com.tigercodes.webtiger.core.v1.DeviceKind
import com.tigercodes.webtiger.core.v1.EngineInfo
import com.tigercodes.webtiger.core.v1.EngineKind
import com.tigercodes.webtiger.core.v1.FakeOptions
import com.tigercodes.webtiger.core.v1.LoadState
import com.tigercodes.webtiger.core.v1.MemoryLevel
import com.tigercodes.webtiger.core.v1.NavigationCommand
import com.tigercodes.webtiger.core.v1.Platform
import com.tigercodes.webtiger.core.v1.QueryPictures
import com.tigercodes.webtiger.core.v1.QuerySpaces
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.RowStep
import com.tigercodes.webtiger.design.Tokens
import com.tigercodes.webtiger.core.v1.TestMode
import com.tigercodes.webtiger.ui.ArchiveModel
import com.tigercodes.webtiger.ui.AwakeModel
import com.tigercodes.webtiger.ui.BrowserModel
import com.tigercodes.webtiger.ui.BrowserSession
import com.tigercodes.webtiger.ui.Device
import com.tigercodes.webtiger.ui.ImportModel
import com.tigercodes.webtiger.ui.LaunchOptions
import com.tigercodes.webtiger.ui.LinkRulesModel
import com.tigercodes.webtiger.ui.SpaceMoveAsk
import com.tigercodes.webtiger.ui.SpacePlace
import com.tigercodes.webtiger.ui.spaceMoveChoices
import com.tigercodes.webtiger.ui.spacePlace
import com.tigercodes.webtiger.webview.DownloadPlace
import com.tigercodes.webtiger.webview.FakePage
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.Pictured
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import java.util.concurrent.Executors
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ThroughTheCoreTest {
    /** Stands in for the main thread: host requests are answered and the window is drawn on it. */
    private val main = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
    private val scope = CoroutineScope(main)
    private val pages = FakePages()
    private val engine = SystemWebViewEngine(pages)
    private var core: NativeCore? = null

    @After
    fun stop() {
        core?.stop()
        scope.cancel()
        main.close()
    }

    private fun config(launch: LaunchOptions, device: Device = Device(DeviceKind.DEVICE_KIND_PHONE, megabytes = 6_144)): CoreConfig =
        BrowserSession.coreConfig(
            launch = launch,
            locale = "en-GB",
            appVersion = "0.0.0-test",
            engine = EngineInfo(kind = EngineKind.ENGINE_KIND_CHROMIUM, version = "test"),
            dataDir = "/nowhere",
            device = device,
        )

    private fun session(launch: LaunchOptions = LaunchOptions(fake = true)): BrowserSession {
        val started = NativeCore.start(config(launch), engine, main).also { core = it }
        return BrowserSession(started, engine, scope)
    }

    private suspend fun <T> onMain(block: suspend () -> T): T = withContext(main) { block() }

    private suspend fun await(what: String, done: () -> Boolean) {
        try {
            withTimeout(10_000) { while (!onMain { done() }) delay(5) }
        } catch (_: kotlinx.coroutines.TimeoutCancellationException) {
            throw AssertionError("never happened: $what")
        }
    }

    /** The callbacks a current WebView makes for a page that loads. */
    private suspend fun arrive(page: FakePage, url: String, title: String, canGoBack: Boolean = false) =
        onMain {
            page.tracker.progress(10)
            page.tracker.pageStarted(url)
            page.tracker.committed(url, canGoBack, canGoForward = false)
            page.tracker.title(title)
            page.tracker.progress(100)
            page.tracker.pageFinished(url)
        }

    @Test
    fun fakeModeIsWhatTheLaunchAskedFor() {
        val fake = config(LaunchOptions(fake = true, fakeStart = "http://127.0.0.1:8080/start"))
        assertEquals(TestMode.TEST_MODE_FAKE, fake.test_mode)
        assertEquals(FakeOptions(start_address = "http://127.0.0.1:8080/start"), fake.fake)
        assertEquals("fake mode names no folder: nothing on the device is read or written", "", fake.data_dir)
        assertEquals(Platform.PLATFORM_ANDROID, fake.platform)
        assertEquals(listOf(EngineKind.ENGINE_KIND_CHROMIUM), fake.engines.map { it.kind })

        val live = config(LaunchOptions())
        assertEquals(TestMode.TEST_MODE_LIVE, live.test_mode)
        assertNull(live.fake)
        assertEquals("/nowhere", live.data_dir)
    }

    @Test
    fun onlyTheAppStartedForRealMayHaveTheSystemAskThePerson() {
        assertEquals(true, BrowserSession.mayAskTheSystem(LaunchOptions()))
        assertEquals("fake mode brings no dialog of the system's up", false, BrowserSession.mayAskTheSystem(LaunchOptions(fake = true)))
        // And a session nobody gave the app's permissions has no way to ask.
        assertNull(session().systemPermissions)
    }

    @Test
    fun onlyTheAppStartedForRealSavesWhereThePersonsFilesAre() {
        assertEquals(DownloadPlace.DEVICE, BrowserSession.downloadPlace(LaunchOptions()))
        assertEquals("fake mode saves in the app's own folder", DownloadPlace.APP, BrowserSession.downloadPlace(LaunchOptions(fake = true)))
    }

    /**
     * A Space's icon (050), through the real core: the window's model gives the Space the first
     * icon the core lists, and the window says it; one the core did not list is refused by its
     * code, and the Space keeps the one it has. The shell has no list of its own to check by.
     */
    @Test
    fun aSpaceIsGivenAnIconTheCoreListsAndNoOther() =
        runBlocking {
            val session = session()
            val model = BrowserModel(session)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L && model.spaceId != 0L }
            val listed = session.core.request(Request(query_spaces = QuerySpaces())).spaces_page!!
            assertEquals(24, listed.icons.size)
            assertEquals("each once", 24, listed.icons.toSet().size)
            assertEquals("a Space is made with none", "", listed.spaces.first().icon)
            assertEquals("", onMain { model.spaceIcon })

            onMain { model.editSpace(null, null, null, listed.icons.first()) }
            await("the window saying its Space's icon") { model.spaceIcon == listed.icons.first() }

            onMain { model.openSpaces() }
            await("the list") { model.spaces != null && model.spaceIcons == listed.icons }
            onMain { model.editSpace(null, null, null, "\uD83D\uDE00") }
            await("the refusal") { model.spaceRefusal == "space.icon_unknown" }
            assertEquals("the Space keeps the icon it has", listed.icons.first(), onMain { model.spaceIcon })
        }

    /**
     * The colours the real core lists (025) are the ones this shell has a paint for, by the same
     * names and in the same order. (Their words are the strings': `SpacesTest`.)
     */
    @Test
    fun theShellHasAPaintForEveryColourTheCoreLists() =
        runBlocking {
            val listed = session().core.request(Request(query_spaces = QuerySpaces())).spaces_page
            assertEquals(Tokens.SpaceColour.named.map { it.first }, listed?.colours)
            assertTrue(listed!!.colours.isNotEmpty())
        }

    @Test
    fun aPageLoadsThroughTheCoreInTheSpacesLoginSet() =
        runBlocking {
            val model = BrowserModel(session())
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            assertFalse("a new tab has no page", onMain { model.hasPage })

            onMain {
                model.isEditingAddress = true
                model.addressText = "example.com"
                model.submit()
            }
            // The core decided what was typed, asked for a web view, then for the load.
            await("the load reaching the web view") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            val page = pages.made[0]
            assertEquals(listOf("https://example.com/"), page.loaded)
            assertTrue("a login set is a UUID: ${page.loginSet.length} characters", SystemWebViewEngine.isUuid(page.loginSet))
            await("the tab loading, showing where the user sent it") {
                model.isLoading && model.hasPage && model.addressText == "example.com" && model.tab.web_view_id == page.id
            }

            arrive(page, "https://example.com/", "Example Domain")
            await("the page shown as the core says it is") { model.tab.load_state == LoadState.LOAD_STATE_IDLE && model.tab.title == "Example Domain" }
            onMain {
                assertEquals("example.com", model.addressText)
                assertEquals("https://example.com/", model.address.url)
                assertEquals(AddressView.Security.SECURITY_SECURE, model.address.security)
                assertEquals(1.0, model.tab.progress, 0.0)
                assertFalse(model.tab.can_go_back)
            }
        }

    /**
     * Words another app handed over (028), through the real core: the window's model hands
     * them on, and the core opens a new tab in front and asks its web view for the chosen
     * engine's search for them. Words that look like an address are searched for all the same.
     * Nothing is fetched: the web view here is the test's.
     */
    @Test
    fun wordsFromAnotherAppAreSearchedForInANewTabAndNeverTakenForAnAddress() =
        runBlocking {
            val model = BrowserModel(session())
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val first = onMain { model.tab.tab_id }

            onMain { model.searchFor("  tigers in\nthe wild ") }

            await("the search reaching a web view") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            assertEquals(listOf("https://duckduckgo.com/?q=tigers+in+the+wild"), pages.made[0].loaded)
            await("the new tab in front, saying where the search went") {
                model.tabs.size == 2 && model.tab.tab_id != first && model.address.url == "https://duckduckgo.com/?q=tigers+in+the+wild"
            }
            assertEquals("after the tab that was in front", first, onMain { model.tabs.first().tab_id })

            onMain { model.searchFor("example.com") }

            await("the second search reaching its web view") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            assertEquals("searched for, not gone to", listOf("https://duckduckgo.com/?q=example.com"), pages.made[1].loaded)
            assertEquals(3, onMain { model.tabs.size })
        }

    /**
     * Text another app shared (107), through the real core: the window's model hands it on as
     * it was shared, and the core opens the first address of the web in it in a new tab in
     * front, as a link from another app, and nothing else of the text; with none, it searches
     * for the text. Nothing is fetched: the web view here is the test's.
     */
    @Test
    fun sharedTextOpensTheFirstAddressOfTheWebInItOrIsSearchedFor() =
        runBlocking {
            val model = BrowserModel(session())
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val first = onMain { model.tab.tab_id }

            onMain { model.openShared("A story worth reading: javascript:alert(1) example.org (https://example.com/story?id=7).") }

            await("the address reaching a web view") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            assertEquals(listOf("https://example.com/story?id=7"), pages.made[0].loaded)
            await("the new tab in front, saying where it was sent") {
                model.tabs.size == 2 && model.tab.tab_id != first && model.address.url == "https://example.com/story?id=7"
            }
            assertEquals("after the tab that was in front", first, onMain { model.tabs.first().tab_id })

            onMain { model.openShared("  tigers in\nthe wild ") }

            await("the search reaching its web view") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            assertEquals("no address of the web: searched for", listOf("https://duckduckgo.com/?q=tigers+in+the+wild"), pages.made[1].loaded)
            assertEquals(3, onMain { model.tabs.size })
        }

    /**
     * A link pressed in another app (031), through the real core: the window's model hands the
     * address on, and the core opens a new tab in front and asks its web view for that
     * address, as it was given. What is no address of the web opens nothing: it is not mended,
     * and not searched for. Nothing is fetched: the web view here is the test's.
     */
    @Test
    fun anAddressFromAnotherAppOpensInANewTabAndWhatIsNoAddressOfTheWebOpensNothing() =
        runBlocking {
            val model = BrowserModel(session())
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val first = onMain { model.tab.tab_id }

            onMain { model.openFromOutside("https://example.com/story?id=7") }

            await("the address reaching a web view") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            assertEquals(listOf("https://example.com/story?id=7"), pages.made[0].loaded)
            await("the new tab in front, saying where it was sent") {
                model.tabs.size == 2 && model.tab.tab_id != first && model.address.url == "https://example.com/story?id=7"
            }
            assertEquals("after the tab that was in front", first, onMain { model.tabs.first().tab_id })

            // What typed in the address field would be mended, or searched for, or run if
            // anything ran typed text: refused, each of them.
            for (other in listOf("example.org", "tigers in the wild", "javascript:alert(1)", "file:///sdcard/page.html", "intent://example.org/#Intent;scheme=https;end")) {
                onMain { model.openFromOutside(other) }
            }
            // A second address of the web is asked after them, and is answered after them.
            onMain { model.openFromOutside("http://example.org:8080/") }

            await("the second address reaching its web view") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            assertEquals("as it was given: nothing of it mended", listOf("http://example.org:8080/"), pages.made[1].loaded)
            assertEquals("the others opened nothing", 3, onMain { model.tabs.size })
            assertEquals(2, pages.made.size)

            // One in the clear at a name of the public web, with no port written, is tried at
            // its secure address first (075): that is what its web view is asked to load.
            onMain { model.openFromOutside("http://example.org/") }

            await("the third address reaching its web view") { pages.made.size == 3 && pages.made[2].loaded.isNotEmpty() }
            assertEquals(listOf("https://example.org/"), pages.made[2].loaded)
            assertEquals(4, onMain { model.tabs.size })
        }

    /**
     * Tidying (049), through the real core, with its clock at a day a read: the window's model
     * gives the Space twelve hours; at the core's next look (a window that opens is one) the
     * tab that was not in front is tidied, and its web view destroyed; the Archive's model
     * lists it by its name and its address as the address field shows one; brought back, it is
     * a tab again, in front, loading its address. The shell timed nothing.
     */
    @Test
    fun aTabOutOfSightIsTidiedByTheCoreAndBroughtBackFromItsArchive() =
        runBlocking {
            val session = session(LaunchOptions(fake = true, clockStep = 86_400))
            val model = BrowserModel(session)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L && model.spaceId != 0L }
            // The times there are, as the real core lists them, never first; and a Space is
            // made with none. (Their words are the strings': `SpaceTidyingTest`.)
            val listed = session.core.request(Request(query_spaces = QuerySpaces())).spaces_page!!
            assertEquals(listOf(0, 43_200, 86_400, 604_800, 2_592_000), listed.tidy_times)
            assertEquals(0, listed.spaces.first().tidy_after_seconds)

            // Two tabs with pages: the first, and one a link from another app opened, in front.
            onMain {
                model.isEditingAddress = true
                model.addressText = "example.com"
                model.submit()
            }
            await("the first load") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            arrive(pages.made[0], "https://example.com/", "Example Domain")
            await("the first page named") { model.tab.title == "Example Domain" }
            onMain { model.openFromOutside("https://example.org/story") }
            await("the second load") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            arrive(pages.made[1], "https://example.org/story", "A Story")
            await("two tabs, the second in front") { model.tabs.size == 2 && model.tab.title == "A Story" }

            // Twelve hours, for the Space the window shows: nothing goes when it is given.
            onMain { model.editSpace(null, null, 43_200) }
            withTimeout(10_000) {
                while (session.core.request(Request(query_spaces = QuerySpaces())).spaces_page?.spaces?.first()?.tidy_after_seconds != 43_200) delay(5)
            }
            assertEquals(2, onMain { model.tabs.size })

            // A look: the core looks when a window opens (and once a minute, which this test
            // does not wait for). By its clock days have gone.
            val other = BrowserModel(session)
            onMain { other.open() }
            await("the tab out of sight tidied") { model.tabs.size == 1 }
            assertEquals("the one in front stays", "A Story", onMain { model.tab.title })
            await("its web view destroyed") { pages.made[0].closed }
            assertFalse(pages.made[1].closed)

            val archive = ArchiveModel(session, onMain { model.windowId!! })
            onMain { archive.reload() }
            await("the Archive listed") { archive.loaded }
            onMain {
                assertEquals(listOf("Example Domain"), archive.entries.map { it.title })
                assertEquals(listOf("https://example.com/"), archive.entries.map { it.url })
                assertEquals("as the address field shows it", listOf("example.com"), archive.entries.map { it.display })
            }

            var back = 0
            onMain { archive.bringBack(archive.entries.first()) { back += 1 } }
            await("a tab again, the last of the row, in front") {
                back == 1 && model.tabs.size == 2 && model.tab.tab_id == model.tabs.last().tab_id && model.address.url == "https://example.com/"
            }
            await("its address asked of a new web view") { pages.made.size == 3 && pages.made[2].loaded == listOf("https://example.com/") }
            assertEquals("and the Archive has it no longer", 0, onMain { archive.entries.size })
            onMain { archive.reload() }
            await("asked again") { archive.loaded && archive.entries.isEmpty() }
        }

    /** A launch that says nothing of the clock leaves it as fake mode has it; one that does is handed on. */
    @Test
    fun fakeModesClockMovesAsTheLaunchAskedFor() {
        assertEquals(0, config(LaunchOptions(fake = true)).fake?.seconds_a_read)
        assertEquals(86_400, config(LaunchOptions(fake = true, clockStep = 86_400)).fake?.seconds_a_read)
        assertNull("and outside fake mode there is no such thing", config(LaunchOptions(clockStep = 86_400)).fake)
    }

    /** A launch that says nothing of the sleep time leaves it the usual one; one that does is handed on. */
    @Test
    fun fakeModesSleepTimeIsWhatTheLaunchAskedFor() {
        assertEquals(0, config(LaunchOptions(fake = true)).fake?.sleep_after_seconds)
        assertEquals(5, config(LaunchOptions(fake = true, sleepAfter = 5)).fake?.sleep_after_seconds)
        assertNull("and outside fake mode there is no such thing", config(LaunchOptions(sleepAfter = 5)).fake)
    }

    /**
     * A tab sleeps by itself (053), through the real core, with the app's own engine over pages
     * that have no WebView, and a sleep time of seconds: the tab that is left behind is asked
     * for its state and its web view let go, by the core, with nothing timed by the shell; the
     * window says it is asleep; brought in front, its web view is made from the state it gave.
     */
    @Test
    fun aTabLeftBehindIsPutToSleepByTheCoreAndWakesFromItsState() =
        runBlocking {
            val model = BrowserModel(session(LaunchOptions(fake = true, sleepAfter = 2)))
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val firstTab = onMain { model.tab.tab_id }
            onMain {
                model.isEditingAddress = true
                model.addressText = "example.com"
                model.submit()
            }
            await("the first load") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            arrive(pages.made[0], "https://example.com/", "Example Domain")
            await("the first page named") { model.tab.title == "Example Domain" }
            pages.made[0].hasState = "the first tab's state".toByteArray()

            // Another tab in front: the first is out of sight, and is asked for its state once.
            onMain { model.openFromOutside("https://example.org/story") }
            await("the second load") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            arrive(pages.made[1], "https://example.org/story", "A Story")
            await("two tabs, the second in front") { model.tabs.size == 2 && model.tab.title == "A Story" }
            await("asked as it left the front") { pages.made[0].statesAsked == 1 }
            assertFalse(onMain { pages.made[0].closed })

            // Two seconds on, by the core's own look: asked once more, and let go; asleep.
            await("the tab behind put to sleep") { pages.made[0].closed && model.tabs.first().asleep }
            assertEquals(2, onMain { pages.made[0].statesAsked })
            assertFalse("the tab in front is awake", onMain { pages.made[1].closed })
            assertEquals("Example Domain", onMain { model.tabs.first().title })

            // Brought in front, it has a web view made from the state it gave.
            onMain { model.activate(firstTab) }
            await("a web view for the tab that wakes") { pages.made.size == 3 && pages.made[2].restored.isNotEmpty() }
            onMain {
                assertEquals(listOf("the first tab's state" to "https://example.com/"), pages.made[2].restored)
                assertTrue("and not loaded beside it", pages.made[2].loaded.isEmpty())
            }
        }

    /**
     * A sleeping tab's picture (059), through the real core, with the app's own engine over
     * pages that have no WebView: the page is asked for no picture as its tab leaves the front,
     * and for one, as wide and as large as the core's most, as the tab is put to sleep; brought
     * in front, the tab names a picture while it is on its way, and the core hands back the
     * bytes the page gave, as an answer this shell can read; when the page comes, it names none.
     * (What the window then draws is PagePictureTest's, where there are pictures to draw.)
     */
    @Test
    fun aTabPutToSleepIsAskedForItsPictureAndNamesItWhileItWakes() =
        runBlocking {
            val model = BrowserModel(session(LaunchOptions(fake = true, sleepAfter = 2)))
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val firstTab = onMain { model.tab.tab_id }
            onMain {
                model.isEditingAddress = true
                model.addressText = "example.com"
                model.submit()
            }
            await("the first load") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            arrive(pages.made[0], "https://example.com/", "Example Domain")
            await("the first page named") { model.tab.title == "Example Domain" }
            pages.made[0].hasState = "the first tab's state".toByteArray()
            pages.made[0].hasPicture = Pictured("the first tab's page, as it was".toByteArray(), 400, 300)

            // Another tab in front: the first is asked for its state, and for no picture.
            onMain { model.openFromOutside("https://example.org/story") }
            await("the second load") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            arrive(pages.made[1], "https://example.org/story", "A Story")
            await("asked as it left the front") { pages.made[0].statesAsked == 1 }
            assertTrue("a tab that leaves the front is asked for no picture", onMain { pages.made[0].picturesAsked.isEmpty() })

            // Put to sleep by the core's own look: asked for a picture once, as the core's most.
            await("the tab behind put to sleep") { pages.made[0].closed && model.tabs.first().asleep }
            assertEquals(listOf(800 to 96 * 1024), onMain { pages.made[0].picturesAsked })
            assertEquals("the tab in front names no picture", 0L, onMain { model.tab.picture_id })

            // Brought in front, on its way: it names its picture, and the core has the bytes.
            onMain { model.activate(firstTab) }
            await("a web view for the tab that wakes") { pages.made.size == 3 && pages.made[2].restored.isNotEmpty() }
            await("the tab names its picture") { model.tab.tab_id == firstTab && model.tab.picture_id != 0L }
            val number = onMain { model.tab.picture_id }
            val answered = checkNotNull(core).request(Request(query_pictures = QueryPictures(picture_ids = listOf(number)))).pictures_page
            val picture = checkNotNull(answered) { "the answer is one this shell names" }.pictures.single()
            assertEquals(number, picture.picture_id)
            assertEquals("the first tab's page, as it was", picture.jpeg.utf8())
            assertEquals(400 to 300, picture.width to picture.height)

            // Its page comes: it names none, and the core has none to give. (There are no
            // pictures to draw here: what the page gave is no JPEG, and this JVM has nothing
            // to decode one with. The window shows none, and goes on: a picture that cannot
            // be drawn is no picture, and nothing worse.)
            arrive(pages.made[2], "https://example.com/", "Example Domain")
            await("the page has come") { model.tab.picture_id == 0L && model.tab.load_state == LoadState.LOAD_STATE_IDLE }
            assertNull(onMain { model.pagePicture })
            val after = checkNotNull(core).request(Request(query_pictures = QueryPictures(picture_ids = listOf(number)))).pictures_page
            assertTrue(checkNotNull(after).pictures.isEmpty())
        }

    /** What the app runs on is said to the core as the shell found it (054); a suite's limit is fake mode's alone. */
    @Test
    fun theDeviceIsSaidToTheCoreAndASuitesLimitIsHandedOn() {
        val tablet = Device(DeviceKind.DEVICE_KIND_TABLET, megabytes = 8_192)
        val live = config(LaunchOptions(), tablet)
        assertEquals(DeviceKind.DEVICE_KIND_TABLET, live.device_kind)
        assertEquals(8_192, live.memory_megabytes)
        assertNull(live.fake)
        val fake = config(LaunchOptions(fake = true, liveTabs = 2), tablet)
        assertEquals("fake mode is told the device too", DeviceKind.DEVICE_KIND_TABLET, fake.device_kind)
        assertEquals(2, fake.fake?.live_tabs)
        assertEquals("a launch that says no limit has none", 0, config(LaunchOptions(fake = true)).fake?.live_tabs)
        assertNull("and outside fake mode there is no such thing", config(LaunchOptions(liveTabs = 2)).fake)
    }

    /** Opens a tab in front at an address, as a link from another app does, and has its page arrive: the web view it is the [number]th to be made. */
    private suspend fun openInFront(model: BrowserModel, number: Int, url: String, title: String) {
        onMain { model.openFromOutside(url) }
        await("load $number reaching its web view") { pages.made.size == number && pages.made[number - 1].loaded.isNotEmpty() }
        arrive(pages.made[number - 1], url, title)
        await("page $number in front") { model.tab.title == title }
    }

    private suspend fun asleep(model: BrowserModel, tab: Long): Boolean = onMain { model.tabs.first { it.tab_id == tab }.asleep }

    /**
     * The limit of live tabs (054), through the real core, with the app's own engine over pages
     * that have no WebView, and a limit of two given by the suite: a third tab's arrival puts
     * the first to sleep, asked for its state once more and let go, by the core; the tab that
     * has just left the front stays; brought in front, the first has a web view made from the
     * state it gave, and the tab that is then the longest out of sight sleeps in its turn.
     */
    @Test
    fun aThirdTabPutsTheFirstToSleepWhereTwoAreHeld() =
        runBlocking {
            val model = BrowserModel(session(LaunchOptions(fake = true, liveTabs = 2)))
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val firstTab = onMain { model.tab.tab_id }
            onMain {
                model.isEditingAddress = true
                model.addressText = "example.com"
                model.submit()
            }
            await("the first load") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            arrive(pages.made[0], "https://example.com/", "Example Domain")
            await("the first page named") { model.tab.title == "Example Domain" }
            pages.made[0].hasState = "the first tab's state".toByteArray()

            // A second in front: two are held, and two are alive.
            openInFront(model, 2, "https://example.org/story", "A Story")
            val secondTab = onMain { model.tab.tab_id }
            await("asked as it left the front") { pages.made[0].statesAsked == 1 }
            assertFalse(onMain { pages.made[0].closed })

            // A third: the first, the longest out of sight, is asked once more and let go.
            openInFront(model, 3, "https://example.net/third", "Third")
            await("the first put to sleep") { pages.made[0].closed && model.tabs.first { it.tab_id == firstTab }.asleep }
            assertEquals(2, onMain { pages.made[0].statesAsked })
            assertEquals("Example Domain", onMain { model.tabs.first { it.tab_id == firstTab }.title })
            assertFalse("the tab that has just left the front is awake", onMain { pages.made[1].closed })
            assertFalse(asleep(model, secondTab))
            assertFalse("and the tab in front", onMain { pages.made[2].closed })

            // Brought in front, it wakes from the state it gave: a tab come alive, and the
            // second, now the longest out of sight, sleeps in its turn.
            onMain { model.activate(firstTab) }
            await("a web view for the tab that wakes") { pages.made.size == 4 && pages.made[3].restored.isNotEmpty() }
            await("the second put to sleep in its turn") { pages.made[1].closed && model.tabs.first { it.tab_id == secondTab }.asleep }
            onMain {
                assertEquals(listOf("the first tab's state" to "https://example.com/"), pages.made[3].restored)
                assertTrue("and not loaded beside it", pages.made[3].loaded.isEmpty())
                assertFalse("the tab that has just left the front is awake", pages.made[2].closed)
            }
        }

    /**
     * Nobody says a limit: the shell says it runs on a phone (054), and the real core, started
     * for real over a store in a folder of the test's, holds three live tabs. A fourth puts the
     * first to sleep. Nothing is fetched: the pages are the test's, and their addresses are the
     * device's own, where nothing listens.
     */
    @Test
    fun aPhoneHoldsThreeLiveTabsAndATabletMore() =
        runBlocking {
            val folder = java.nio.file.Files.createTempDirectory("webtiger-live-tabs").toFile()
            try {
                val phone = config(LaunchOptions(), Device(DeviceKind.DEVICE_KIND_PHONE, megabytes = 12_288)).copy(data_dir = folder.path)
                val started = NativeCore.start(phone, engine, main).also { core = it }
                val model = BrowserModel(BrowserSession(started, engine, scope))
                onMain { model.open() }
                await("the window's first snapshot") { model.tab.tab_id != 0L }
                val firstTab = onMain { model.tab.tab_id }
                onMain {
                    model.isEditingAddress = true
                    model.addressText = "127.0.0.1:9/one"
                    model.submit()
                }
                await("the first load") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
                arrive(pages.made[0], "http://127.0.0.1:9/one", "One")
                await("the first page") { model.tab.title == "One" }
                openInFront(model, 2, "http://127.0.0.1:9/two", "Two")
                openInFront(model, 3, "http://127.0.0.1:9/three", "Three")
                // The core has answered since: three are alive, as many as a phone holds.
                started.request(Request(query_spaces = QuerySpaces()))
                assertEquals(listOf(false, false, false), onMain { pages.made.map { it.closed } })
                assertFalse(asleep(model, firstTab))

                // A fourth: the first sleeps, and the rest are awake.
                openInFront(model, 4, "http://127.0.0.1:9/four", "Four")
                await("the first put to sleep") { pages.made[0].closed && model.tabs.first { it.tab_id == firstTab }.asleep }
                assertEquals(listOf(true, false, false, false), onMain { pages.made.map { it.closed } })
            } finally {
                core?.stop()
                core = null
                folder.deleteRecursively()
            }
        }

    /** A suite's seconds between the core's being told are fake mode's alone (055); and fake mode listens to no system. */
    @Test
    fun aSuitesSecondsOfMemoryAreHandedOnAndFakeModeDoesNotListenToTheSystem() {
        assertEquals(3, config(LaunchOptions(fake = true, memoryShortEvery = 3)).fake?.memory_short_every_seconds)
        assertEquals("a launch that says nothing is never told", 0, config(LaunchOptions(fake = true)).fake?.memory_short_every_seconds)
        assertEquals(true, config(LaunchOptions(fake = true, standardSession = true)).fake?.standard_session)
        assertEquals(false, config(LaunchOptions(fake = true)).fake?.standard_session)
        assertNull("and outside fake mode there is no such thing", config(LaunchOptions(memoryShortEvery = 3)).fake)
        assertFalse(BrowserSession.hearsTheSystemsMemory(LaunchOptions(fake = true)))
        assertTrue(BrowserSession.hearsTheSystemsMemory(LaunchOptions()))
        assertNull("a session a test makes has no watch", session().memory)
    }

    /** A window with a first tab at a page that has a state to give, and a second in front of it. The model and the first tab. */
    private suspend fun twoTabs(running: BrowserSession): Pair<BrowserModel, Long> {
        val model = BrowserModel(running)
        onMain { model.open() }
        await("the window's first snapshot") { model.tab.tab_id != 0L }
        val firstTab = onMain { model.tab.tab_id }
        onMain {
            model.isEditingAddress = true
            model.addressText = "example.com"
            model.submit()
        }
        await("the first load") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
        arrive(pages.made[0], "https://example.com/", "Example Domain")
        await("the first page named") { model.tab.title == "Example Domain" }
        pages.made[0].hasState = "the first tab's state".toByteArray()
        openInFront(model, 2, "https://example.org/story", "A Story")
        await("asked as it left the front") { pages.made[0].statesAsked == 1 }
        return model to firstTab
    }

    /**
     * The system short of memory (055), through the real core, with the app's own engine over
     * pages that have no WebView: the session says what the shell heard, and the core puts the
     * tab left behind to sleep at once, asked for its state once more and let go; the tab in
     * front stays; brought in front, the first has a web view made from the state it gave.
     */
    @Test
    fun toldTheSystemIsShortOfMemoryTheCorePutsTheTabLeftBehindToSleep() =
        runBlocking {
            val running = session()
            val (model, firstTab) = twoTabs(running)
            assertFalse(onMain { pages.made[0].closed })
            assertFalse(asleep(model, firstTab))

            val secondTab = onMain { model.tab.tab_id }

            onMain { running.memoryShort(MemoryLevel.MEMORY_LEVEL_SHORT) }
            await("the first put to sleep") { pages.made[0].closed && model.tabs.first { it.tab_id == firstTab }.asleep }
            assertEquals(2, onMain { pages.made[0].statesAsked })
            assertEquals("Example Domain", onMain { model.tabs.first { it.tab_id == firstTab }.title })
            assertFalse("the tab in front is awake", onMain { pages.made[1].closed })
            // Said again, very short this time: the tab in front stays still.
            onMain { running.memoryShort(MemoryLevel.MEMORY_LEVEL_VERY_SHORT) }
            running.core.request(Request(query_spaces = QuerySpaces()))
            assertFalse(onMain { pages.made[1].closed })
            assertEquals("A Story", onMain { model.tab.title })

            onMain { model.activate(firstTab) }
            await("a web view for the tab that wakes") { pages.made.size == 3 && pages.made[2].restored.isNotEmpty() }
            onMain {
                assertEquals(listOf("the first tab's state" to "https://example.com/"), pages.made[2].restored)
                assertTrue("and not loaded beside it", pages.made[2].loaded.isEmpty())
            }

            // The word the shell heard is the word the core is told. A third tab is sent on its
            // way and left behind before its page has come: with the second, two are behind.
            onMain { model.openFromOutside("https://example.net/slow") }
            await("the third's load reaching its web view") { pages.made.size == 4 && pages.made[3].loaded.isNotEmpty() }
            val thirdTab = onMain { model.tab.tab_id }
            onMain { model.activate(firstTab) }
            await("the first in front again") { model.tab.tab_id == firstTab }
            // Short: the second sleeps, and the one on its way stays.
            onMain { running.memoryShort(MemoryLevel.MEMORY_LEVEL_SHORT) }
            await("the second put to sleep") { pages.made[1].closed && model.tabs.first { it.tab_id == secondTab }.asleep }
            running.core.request(Request(query_spaces = QuerySpaces()))
            assertFalse("a tab on its way stays when the system is only short", onMain { pages.made[3].closed })
            assertFalse(asleep(model, thirdTab))
            // Very short: it sleeps too.
            onMain { running.memoryShort(MemoryLevel.MEMORY_LEVEL_VERY_SHORT) }
            await("the tab on its way put to sleep") { pages.made[3].closed && model.tabs.first { it.tab_id == thirdTab }.asleep }
            assertFalse("the tab in front is awake", onMain { pages.made[2].closed })
        }

    /**
     * A suite's knob (055): the core is told every second, by itself, and the tab left behind
     * is asleep without the shell having said anything. The shell timed nothing.
     */
    @Test
    fun aSuiteCanHaveTheCoreToldTheSystemIsShortOfMemory() =
        runBlocking {
            val (model, firstTab) = twoTabs(session(LaunchOptions(fake = true, memoryShortEvery = 1)))
            await("the first put to sleep") { pages.made[0].closed && model.tabs.first { it.tab_id == firstTab }.asleep }
            assertFalse("the tab in front is awake", onMain { pages.made[1].closed })
            assertEquals("A Story", onMain { model.tab.title })
        }

    /**
     * Fake mode's standard session (060), through the real core: a launch that asks for it
     * opens its window on a Space of forty-eight tabs, the last of them in front at the start
     * address and the only one with a page; every other tab of the five Spaces is asleep.
     */
    @Test
    fun aLaunchThatAsksForTheStandardSessionStartsOnIt() =
        runBlocking {
            val start = "http://127.0.0.1:8765/"
            val running = session(LaunchOptions(fake = true, fakeStart = start, standardSession = true))
            val model = BrowserModel(running)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            await("the one page asked for") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            onMain {
                assertEquals(48, model.tabs.size)
                assertEquals(1, model.tabs.count { !it.asleep })
                assertEquals("the last tab is in front", model.tabs.last().tab_id, model.tab.tab_id)
                assertEquals(listOf(start), pages.made[0].loaded)
            }
            val awake = AwakeModel(running, onMain { model.windowId!! })
            onMain { awake.reload() }
            await("the list of what is awake") { awake.loaded }
            onMain {
                assertEquals(1, awake.tabs.size)
                assertEquals("two hundred Sites and forty tabs, but for the one in front", 239, awake.asleep)
                assertEquals(1, pages.made.size)
            }
        }

    /**
     * Link rules (087), through the real core: a rule made by the page's model, for a Space the
     * window does not show, sends an address that comes from another app there. The window is
     * told it shows that Space, and the page is made with that Space's logins. The page says
     * the rule as the core keeps it; the same rule again is refused by the core's code; and
     * with the rule taken away the next address opens where the window is.
     */
    @Test
    fun aRuleMadeOnThePageSendsAnAddressFromAnotherAppToItsSpace() =
        runBlocking {
            val running = session()
            val model = BrowserModel(running)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val home = onMain { model.spaceId }
            // A Space, which the window shows as it is made; and the first Space again.
            onMain { model.makeSpace("Work", sharing = null) }
            await("the Space made, and shown") { model.spaceName == "Work" }
            val work = onMain { model.spaceId }
            onMain { model.showSpace(home) }
            await("the first Space again") { model.spaceId == home }

            // The page, opened in a window that shows the first Space: the rule is made for
            // Work, which is chosen.
            val page = LinkRulesModel(running, shown = home)
            onMain { page.reload() }
            await("the Spaces and the rules") { page.loaded }
            onMain {
                assertTrue(page.saysNone)
                assertEquals("a new rule names the Space the window shows", home, page.space)
                page.pattern = "  tracker.example.com "
                page.space = work
                page.add()
            }
            await("the rule added, and said") { page.rows.size == 1 }
            onMain {
                assertEquals("as the core keeps it: one line, with no space round it", "tracker.example.com", page.rows[0].pattern)
                assertEquals("Work", page.rows[0].space)
                assertNull(page.refusal)
                assertEquals("", page.pattern)
                // The same again is refused by the core's own code.
                page.pattern = "tracker.example.com"
                page.add()
            }
            await("the refusal") { page.refusal != null }
            onMain { assertEquals("link_rule.exists", page.refusal) }

            // A link to the tracker comes from another app: the window shows Work, and the
            // page is made there, with Work's logins.
            val made = pages.made.size
            onMain { model.openFromOutside("https://tracker.example.com/board/7") }
            await("the window shows the rule's Space") { model.spaceId == work }
            await("the link's page asked for") { pages.made.size == made + 1 && pages.made.last().loaded.isNotEmpty() }
            onMain {
                assertEquals("Work", model.spaceName)
                assertEquals(listOf("https://tracker.example.com/board/7"), pages.made.last().loaded)
                assertEquals("the empty tab Work had, and the link's", 2, model.tabs.size)
            }
            // One no rule means opens where the window is; and so does the tracker's, once
            // its rule is taken away.
            onMain { model.showSpace(home) }
            await("the first Space again") { model.spaceId == home }
            onMain { model.openFromOutside("https://example.org/story") }
            await("the other link's page asked for") { pages.made.size == made + 2 && pages.made.last().loaded.isNotEmpty() }
            onMain { assertEquals(home, model.spaceId) }
            onMain { page.remove(page.rows[0].id) }
            await("the rule gone, as the core says") { page.saysNone }
            onMain { model.openFromOutside("https://tracker.example.com/board/8") }
            await("the tracker's page asked for") { pages.made.size == made + 3 && pages.made.last().loaded.isNotEmpty() }
            onMain {
                assertEquals(home, model.spaceId)
                assertNotEquals("the two Spaces have logins of their own", pages.made[made].loginSet, pages.made.last().loginSet)
            }
        }

    /**
     * A Space deleted on its page (088), through the real core: the window shows the Space
     * before it, as that one was left; the list has the Space no more; its page is closed; and
     * the device is asked to delete its login set, which no other Space had, once its page
     * has gone. A Space made next has another number, and logins of its own.
     */
    @Test
    fun aSpaceDeletedOnItsPageIsGoneWithItsPageAndTheDeviceIsAskedToDeleteItsLogins() =
        runBlocking {
            val running = session()
            val model = BrowserModel(running)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val home = onMain { model.spaceId }
            onMain { model.makeSpace("Work", sharing = null) }
            await("the Space made, and shown") { model.spaceName == "Work" }
            val work = onMain { model.spaceId }
            // A page in Work, with Work's logins.
            val made = pages.made.size
            onMain {
                model.isEditingAddress = true
                model.addressText = "work.example.com"
                model.submit()
            }
            await("the page asked for") { pages.made.size == made + 1 && pages.made.last().loaded.isNotEmpty() }
            val page = pages.made.last()
            assertFalse(page.closed)

            // The person said yes.
            onMain { model.deleteSpace() }
            await("the window shows the Space before it") { model.spaceId == home }
            onMain {
                assertEquals("", model.spaceName)
                assertNull(model.spaceRefusal)
            }
            val listed = running.core.request(Request(query_spaces = QuerySpaces())).spaces_page!!
            assertEquals(listOf(home), listed.spaces.map { it.space_id })
            // Its page is closed; and then the device is asked to delete its login set.
            await("the device asked to delete its logins") { pages.did.contains("delete ${page.loginSet}") }
            assertTrue("its page was closed", page.closed)
            assertEquals("asked once", 1, pages.did.count { it == "delete ${page.loginSet}" })

            // The only Space there is now is not deleted: the core says why.
            onMain { model.deleteSpace() }
            await("the core's refusal") { model.spaceRefusal != null }
            onMain { assertEquals("space.only", model.spaceRefusal) }

            // A Space made next has a number no Space has had.
            onMain { model.makeSpace("Next", sharing = null) }
            await("the next Space made, and shown") { model.spaceName == "Next" }
            assertTrue("a Space's number is never another's", onMain { model.spaceId } > work)
        }

    /**
     * A Space's data cleared on its page (089), through the real core: the adapter is asked
     * to clear the Space's login set, and the Space's page is loaded again; another Space's
     * page is left as it is; and the Space itself is as it was. A device that cannot clear
     * has that said, by the core's code.
     */
    @Test
    fun aSpacesDataClearedOnItsPageHasItsLoginSetClearedAndItsPageLoadedAgain() =
        runBlocking {
            val running = session()
            val model = BrowserModel(running)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            // A page in the first Space, and one in Work, each with its Space's logins.
            onMain {
                model.isEditingAddress = true
                model.addressText = "example.com"
                model.submit()
            }
            await("the first Space's page asked for") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            val first = pages.made[0]
            onMain { model.makeSpace("Work", sharing = null) }
            await("the Space made, and shown") { model.spaceName == "Work" }
            val work = onMain { model.spaceId }
            onMain {
                model.isEditingAddress = true
                model.addressText = "work.example.com"
                model.submit()
            }
            await("Work's page asked for") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            val page = pages.made[1]
            assertNotEquals(first.loginSet, page.loginSet)

            // The person said yes.
            onMain { model.clearSpaceData() }
            await("the device asked to clear Work's logins") { pages.did.contains("clear all of ${page.loginSet}") }
            await("Work's page loaded again") { page.commands.contains(NavigationCommand.NAVIGATION_COMMAND_RELOAD) }
            onMain {
                assertNull(model.spaceRefusal)
                assertEquals("the Space is as it was", work, model.spaceId)
                assertEquals("Work", model.spaceName)
            }
            assertFalse("its page stays", page.closed)
            assertFalse("the first Space's logins are not cleared", pages.did.contains("clear all of ${first.loginSet}"))
            assertFalse("nor is its page loaded again", first.commands.contains(NavigationCommand.NAVIGATION_COMMAND_RELOAD))

            // A device that cannot clear: said, by the core's code.
            pages.clears = false
            onMain { model.clearSpaceData() }
            await("the core's refusal") { model.spaceRefusal != null }
            onMain { assertEquals("space.data_kept", model.spaceRefusal) }
        }

    /**
     * A tab moved to another Space (090), through the real core: the page's model asks, and the
     * core does. To a Space with the same logins the tab's page goes as it is; to one with other
     * logins the page is closed, and the tab is asleep there until it is looked at, when a page
     * is made for it with that Space's logins. What the core will not move is said by its code.
     */
    @Test
    fun aTabMovedToAnotherSpaceGoesWithItsPageOrLoadsAnewUnderTheOtherLogins() =
        runBlocking {
            val running = session()
            val model = BrowserModel(running)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            onMain {
                model.isEditingAddress = true
                model.addressText = "example.com"
                model.submit()
            }
            await("the first Space's page asked for") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            val first = pages.made[0]
            arrive(first, "https://example.com/", "Example Domain")
            await("the page shown") { model.tab.title == "Example Domain" }
            val home = onMain { model.spaceId }
            val tab = onMain { model.tab.tab_id }
            // Work has logins of its own; Project has the first Space's.
            onMain { model.makeSpace("Work", sharing = null) }
            await("Work made, and shown") { model.spaceName == "Work" }
            val work = onMain { model.spaceId }
            onMain { model.makeSpace("Project", sharing = home) }
            await("Project made, and shown") { model.spaceName == "Project" }
            val project = onMain { model.spaceId }
            onMain { model.showSpace(home) }
            await("the first Space shown again") { model.spaceId == home && model.tab.tab_id == tab }

            // The page lists the others, and knows whose logins are others.
            onMain { model.askToMoveToSpace(tab) }
            await("the Spaces listed") { model.spaces?.size == 3 }
            onMain {
                assertEquals(SpaceMoveAsk(tab), model.spaceMoveAsked)
                assertEquals(listOf(work to true, project to false), spaceMoveChoices(home, model.spaces.orEmpty()).map { it.space.space_id to it.hasOtherLogins })
            }

            // To Project: the tab leaves the row, the window stays, and the page is as it was.
            onMain { model.moveTabToSpace(project) }
            await("the page that asked closed") { model.spaceMoveAsked == null }
            await("the tab out of the first Space's row") { model.tabs.none { it.tab_id == tab } }
            onMain { assertEquals("the window stays on its Space", home, model.spaceId) }
            assertFalse("its page goes with it", first.closed)
            onMain { model.showSpace(project) }
            await("Project shown") { model.spaceId == project }
            onMain {
                assertEquals("the last of Project's row", tab, model.tabs.last().tab_id)
                assertFalse("awake, with its page", model.tabs.last().asleep)
            }
            assertEquals("no page was made for it", 1, pages.made.size)

            // On to Work, whose logins are others: its page is closed, and it sleeps there.
            onMain {
                model.askToMoveToSpace(tab)
                model.moveTabToSpace(work)
            }
            await("its page closed") { first.closed }
            onMain { model.showSpace(work) }
            await("Work shown") { model.spaceId == work }
            onMain {
                assertEquals("the last of Work's row", tab, model.tabs.last().tab_id)
                assertTrue("asleep, with no page", model.tabs.last().asleep)
            }
            assertEquals("nothing is loaded until it is looked at", 1, pages.made.size)
            onMain { model.activate(tab) }
            await("a page made for it in Work") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            assertEquals("where it was", listOf("https://example.com/"), pages.made[1].loaded)
            assertNotEquals("under Work's logins", first.loginSet, pages.made[1].loginSet)

            // A Space that is not there: the page stays, and says so by the core's code.
            onMain {
                model.askToMoveToSpace(tab)
                model.moveTabToSpace(4242)
            }
            await("the core's refusal") { model.spaceMoveAsked?.refusal != null }
            onMain { assertEquals(SpaceMoveAsk(tab, "space.unknown"), model.spaceMoveAsked) }
        }

    /**
     * The Spaces in another order (091), through the real core: the page's model moves the
     * Space the window shows a place, the list it then has is in the core's new order, and at an
     * end of the list a move changes nothing and is no refusal.
     */
    @Test
    fun aSpaceMovedOnItsPageIsWhereTheCoreThenListsIt() =
        runBlocking {
            val model = BrowserModel(session())
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            onMain { model.makeSpace("Work", sharing = null) }
            await("Work made, and shown") { model.spaceName == "Work" }
            onMain { model.makeSpace("Play", sharing = null) }
            await("Play made, and shown") { model.spaceName == "Play" }
            val play = onMain { model.spaceId }
            onMain { model.openSpaces() }
            await("the Spaces listed") { model.spaces?.size == 3 }

            fun names(): List<String> = model.spaces.orEmpty().map { it.name }
            onMain { assertEquals(listOf("", "Work", "Play"), names()) }

            onMain { model.moveSpace(RowStep.ROW_STEP_BACK) }
            await("Play before Work") { names() == listOf("", "Play", "Work") }
            onMain { model.moveSpace(RowStep.ROW_STEP_BACK) }
            await("Play the first") { names() == listOf("Play", "", "Work") }
            // The first has nowhere before it: nothing changes, and nothing is refused.
            onMain { model.moveSpace(RowStep.ROW_STEP_BACK) }
            onMain { model.moveSpace(RowStep.ROW_STEP_FORWARD) }
            await("Play the second again") { names() == listOf("", "Play", "Work") }
            onMain {
                assertNull(model.spaceRefusal)
                assertEquals("the window shows the Space it showed", play, model.spaceId)
                assertEquals(SpacePlace(2, 3), spacePlace(play, model.spaces.orEmpty()))
            }
        }

    /**
     * An imported file (085), through the real core: the page's model hands a portable file
     * over, the core says what it holds and what it would leave out, and makes its Spaces when
     * told. Shown, an imported Space opens on an empty tab, with its Favourite and its tab
     * asleep: no page is made for either; and its Archive lists the tab the file says was put
     * away from it (086). A file that is none is refused by the core's code.
     * (On a device the suite shares one core, in which a Space once made is there for every
     * test after: there the file is read and nothing is made, AppImportTest.)
     */
    @Test
    fun aPortableFileIsReadByTheRealCoreAndItsSpacesAreMadeAsleep() =
        runBlocking {
            val running = session()
            val model = BrowserModel(running)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val file =
                """
                {"format":"webtiger.portable","version":1,"source":{"app":"arc"},
                 "login_sets":[{"key":"a","name":"Personal"}],
                 "spaces":[
                  {"name":"Work","colour":"#0A84FF","login_set":"a",
                   "favourites":[{"kind":"site","title":"Landing","address":"https://example.com/landed"}],
                   "sites":[{"kind":"group","name":"Clients","children":[{"kind":"site","title":"Finding","address":"https://example.com/find"}]},
                            {"kind":"site","title":"Script","address":"javascript:alert(1)"}],
                   "tabs":[{"title":"Linking","address":"https://example.com/links"}]},
                  {"name":"Play","login_set":"a"}],
                 "link_rules":[{"match":"contains","pattern":"meet","target":"quick_window"},
                               {"match":"equals","pattern":"example.com/board","target":"space","space":0}],
                 "archive":[{"title":"Old page","address":"https://example.com/old","archived_at":1722643200000,"space":0}]}
                """.trimIndent()
            val page = ImportModel(running)
            onMain { page.read(file.toByteArray()) }
            await("what the file holds") { page.read != null }
            onMain {
                val said = page.read!!
                assertEquals("arc", said.source)
                assertEquals(listOf("Work", "Play"), said.space_names)
                assertEquals(listOf(1, 1, 1, 1), listOf(said.groups, said.sites, said.favourites, said.tabs))
                assertEquals("the tab that was put away would be kept", 1, said.archived)
                assertEquals("and the rule for the first Space", 1, said.link_rules)
                assertEquals(listOf("import.addresses_refused" to 1L, "import.link_rules" to 1L), said.left_out.map { it.code to it.count })
                assertTrue(page.canImport)
            }
            val before = running.core.request(Request(query_spaces = QuerySpaces())).spaces_page!!.spaces
            assertEquals("nothing is made by reading", 1, before.size)

            onMain { page.apply() }
            await("the Spaces made") { page.step is ImportModel.Step.Made }
            onMain { assertEquals(ImportModel.Step.Made(2), page.step) }
            val spaces = running.core.request(Request(query_spaces = QuerySpaces())).spaces_page!!.spaces
            assertEquals(listOf("Work", "Play"), spaces.drop(1).map { it.name })
            assertEquals("the file's Spaces share their logins with each other, and not with the one there was", 2, spaces.map { it.logins }.toSet().size)
            assertEquals(spaces[1].logins, spaces[2].logins)

            // Shown, the first opens on an empty tab: its Favourite and its tab are asleep,
            // and no page is made for anything of it.
            val made = pages.made.size
            onMain { model.showSpace(spaces[1].space_id) }
            await("the imported Space shown") { model.spaceName == "Work" }
            onMain {
                assertEquals(listOf(true, true, false), model.tabs.map { it.asleep })
                assertTrue(model.tabs[0].favourite)
                assertEquals("the tab in front is an empty one", 0L, model.tab.web_view_id)
                assertEquals(made, pages.made.size)
            }
            // Its Archive lists what the file says was put away from it, with the file's time.
            val archive = ArchiveModel(running, onMain { model.windowId!! })
            onMain { archive.reload() }
            await("the imported Space's Archive listed") { archive.loaded }
            onMain {
                assertEquals(listOf("Old page"), archive.entries.map { it.title })
                assertEquals(listOf("https://example.com/old"), archive.entries.map { it.url })
                assertEquals(listOf(1_722_643_200_000L), archive.entries.map { it.tidied_at })
                assertEquals(made, pages.made.size)
            }
            // And the file's rule for it is a link rule for the Space made of it (087).
            val rules = LinkRulesModel(running, shown = spaces[1].space_id)
            onMain { rules.reload() }
            await("the rules, and the Spaces they name") { rules.loaded }
            onMain {
                assertEquals(1, rules.rows.size)
                assertEquals("example.com/board", rules.rows[0].pattern)
                assertEquals("Work", rules.rows[0].space)
            }

            // A file that is none is refused by the core's own code, and the page is where
            // another can be chosen.
            val other = ImportModel(running)
            onMain { other.read("a list of links, and no file that an importer wrote".toByteArray()) }
            await("the refusal") { other.refusal != null }
            onMain {
                assertEquals("portable.malformed", other.refusal)
                assertEquals(ImportModel.Step.Choosing, other.step)
            }
        }

    /**
     * A file of bookmarks another browser exported (099), through the real core: the core knows
     * it by its first line and says what it holds, one Space named by the file, the bookmarks of
     * its bar the Space's Sites and every folder a Group; and makes that Space when told, with
     * logins of its own. Shown, it opens on an empty tab, its bar's bookmark asleep.
     */
    @Test
    fun aFileOfBookmarksIsReadByTheRealCoreAndMadeOneSpace() =
        runBlocking {
            val running = session()
            val model = BrowserModel(running)
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            val file =
                """
                <!DOCTYPE NETSCAPE-Bookmark-file-1>
                <META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
                <TITLE>Bookmarks</TITLE>
                <H1>Bookmarks</H1>
                <DL><p>
                    <DT><H3 PERSONAL_TOOLBAR_FOLDER="true">Bookmarks bar</H3>
                    <DL><p>
                        <DT><A HREF="https://example.com/landed">Landing</A>
                        <DT><H3>Clients</H3>
                        <DL><p>
                            <DT><A HREF="https://example.com/find">Finding</A>
                        </DL><p>
                    </DL><p>
                    <DT><A HREF="https://example.com/links">Linking</A>
                    <DT><A HREF="javascript:alert(1)">Script</A>
                </DL><p>
                """.trimIndent()
            val page = ImportModel(running)
            onMain { page.read(file.toByteArray()) }
            await("what the file holds") { page.read != null }
            onMain {
                val said = page.read!!
                assertEquals("bookmarks", said.source)
                assertEquals(listOf("Bookmarks"), said.space_names)
                assertEquals(listOf(2, 3, 0, 0), listOf(said.groups, said.sites, said.favourites, said.tabs))
                assertEquals(listOf("import.addresses_refused" to 1L), said.left_out.map { it.code to it.count })
                assertTrue(page.canImport)
            }

            onMain { page.apply() }
            await("the Space made") { page.step is ImportModel.Step.Made }
            onMain { assertEquals(ImportModel.Step.Made(1), page.step) }
            val spaces = running.core.request(Request(query_spaces = QuerySpaces())).spaces_page!!.spaces
            assertEquals(listOf("Bookmarks"), spaces.drop(1).map { it.name })
            assertNotEquals("with logins of its own", spaces[0].logins, spaces[1].logins)

            // Shown, it opens on an empty tab: the bar's bookmark is asleep, the Groups are
            // shut, and no page is made for anything of it.
            val made = pages.made.size
            onMain { model.showSpace(spaces[1].space_id) }
            await("the imported Space shown") { model.spaceName == "Bookmarks" }
            onMain {
                assertEquals(listOf(true, false), model.tabs.map { it.asleep })
                assertEquals("the tab in front is an empty one", 0L, model.tab.web_view_id)
                assertEquals(made, pages.made.size)
            }
        }

    /**
     * Fake mode's list (063), through the real core: a launch that has one has the core open
     * each address by itself, in its turn, in a new tab in front, as a link from another app
     * is opened. The shell asked for none of them.
     */
    @Test
    fun aLaunchWithAListHasTheCoreOpenEachAddressByItself() =
        runBlocking {
            val list = listOf("https://example.com/", "https://example.org/story")
            assertEquals(list, config(LaunchOptions(fake = true, open = list, openEvery = 1)).fake?.open_addresses)
            assertEquals(1, config(LaunchOptions(fake = true, open = list, openEvery = 1)).fake?.open_every_seconds)
            assertNull("outside fake mode there is no such thing", config(LaunchOptions(open = list, openEvery = 1)).fake)
            assertEquals(true, config(LaunchOptions(fake = true, deviceLimits = true)).fake?.device_limits)
            assertEquals(false, config(LaunchOptions(fake = true)).fake?.device_limits)
            assertEquals("||ads.example.net^", config(LaunchOptions(fake = true, guardRules = "||ads.example.net^")).fake?.guard_rules)
            assertEquals("", config(LaunchOptions(fake = true)).fake?.guard_rules)

            val model = BrowserModel(session(LaunchOptions(fake = true, open = list, openEvery = 1)))
            onMain { model.open() }
            await("the window's first snapshot") { model.tab.tab_id != 0L }
            await("the first of the list asked for") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
            arrive(pages.made[0], list[0], "Example Domain")
            await("the second of the list asked for") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
            arrive(pages.made[1], list[1], "A Story")
            await("the second in front") { model.tab.title == "A Story" }
            onMain {
                assertEquals(listOf(list[0]), pages.made[0].loaded)
                assertEquals(listOf(list[1]), pages.made[1].loaded)
                assertEquals("the window's own empty tab, and the two", 3, model.tabs.size)
                assertEquals(listOf("", "Example Domain", "A Story"), model.tabs.map { it.title })
            }
        }

    /**
     * What is awake (056), through the real core: the list names both tabs, in their row's
     * order, the one in front on screen; "sleep all others" has the core put the one behind to
     * sleep, and the list is then of the one that is left, with one counted asleep.
     */
    @Test
    fun theRealCoreSaysWhatIsAwakeAndSleepsTheOthersWhenAsked() =
        runBlocking {
            val running = session()
            val (model, firstTab) = twoTabs(running)
            val awake = AwakeModel(running, onMain { model.windowId!! })
            onMain { awake.reload() }
            await("the list of what is awake") { awake.loaded }
            onMain {
                assertEquals(listOf("Example Domain", "A Story"), awake.tabs.map { it.title })
                assertEquals(listOf(false, true), awake.tabs.map { it.in_sight })
                assertEquals(firstTab, awake.tabs[0].tab_id)
                assertEquals("example.com", awake.tabs[0].host)
                assertEquals(0, awake.asleep)
                assertTrue(awake.othersCouldSleep)
            }

            onMain { awake.sleepOthers() }
            await("the first put to sleep, and the list asked for again") { pages.made[0].closed && awake.tabs.size == 1 }
            onMain {
                assertEquals(listOf("A Story"), awake.tabs.map { it.title })
                assertEquals(1, awake.asleep)
                assertFalse(awake.othersCouldSleep)
                assertTrue(model.tabs.first { it.tab_id == firstTab }.asleep)
            }
        }

    @Test
    fun aPageCannotPutAnAddressInTheFieldItHasNotBecome() =
        runBlocking {
            val model = BrowserModel(session())
            onMain {
                model.open()
                model.addressText = "example.com"
                model.submit()
            }
            await("the load") { pages.made.isNotEmpty() && pages.made[0].loaded.isNotEmpty() }
            val page = pages.made[0]
            arrive(page, "https://example.com/", "Example Domain")
            await("the page") { model.tab.title == "Example Domain" }

            // The page starts a load of its own: the policy allows it, and it is on its way.
            onMain {
                page.tracker.navigationAllowed("https://bank.example.com/login")
                page.tracker.progress(10)
            }
            await("the tab loading again") { model.isLoading }
            assertEquals("the field still shows the page on screen", "example.com", onMain { model.addressText })

            // Only when it commits is it the page's address.
            onMain {
                page.tracker.pageStarted("https://bank.example.com/login")
                page.tracker.committed("https://bank.example.com/login", canGoBack = true, canGoForward = false)
                page.tracker.pageFinished("https://bank.example.com/login")
            }
            await("the new page's address") { model.addressText == "bank.example.com/login" && !model.isLoading }
            assertTrue(onMain { model.tab.can_go_back })
        }

    @Test
    fun aFailedLoadIsShownByItsCodeAndTriedAgain() =
        runBlocking {
            val model = BrowserModel(session())
            onMain {
                model.open()
                model.addressText = "nowhere.example.com"
                model.submit()
            }
            await("the load") { pages.made.isNotEmpty() && pages.made[0].loaded.isNotEmpty() }
            val page = pages.made[0]
            val url = "https://nowhere.example.com/"
            // What a WebView reports for a host that cannot be found, its own error page included.
            onMain {
                page.tracker.progress(10)
                page.tracker.pageStarted(url)
                page.tracker.failed("net.dns", url)
                page.tracker.pageFinished(url)
                page.tracker.committed(url, canGoBack = false, canGoForward = false)
                page.tracker.title("Web page not available")
                page.tracker.progress(100)
            }
            await("the failure") { model.hasFailed }
            onMain {
                assertEquals("net.dns", model.tab.error_code)
                assertEquals("nowhere.example.com", model.addressText)
                assertEquals("the engine's own error page lends the tab no title", "", model.tab.title)
            }
            // Nothing the engine said afterwards turned the failure into a finished page.
            delay(50)
            assertTrue(onMain { model.hasFailed })

            onMain { model.perform(NavigationCommand.NAVIGATION_COMMAND_RELOAD) }
            await("the reload reaching the web view") { page.commands == listOf(NavigationCommand.NAVIGATION_COMMAND_RELOAD) }
        }

    @Test
    fun fakeModeOpensItsStartAddressAndClosingTheWindowDestroysItsWebView() =
        runBlocking {
            val model = BrowserModel(session(LaunchOptions(fake = true, fakeStart = "http://127.0.0.1:8080/start")))
            onMain { model.open() }
            await("the start address loading") { pages.made.size == 1 && pages.made[0].loaded == listOf("http://127.0.0.1:8080/start") }
            await("the window showing it") { model.hasPage && model.addressText == "http://127.0.0.1:8080/start" }
            assertEquals(1, onMain { engine.webViewCount })

            onMain { model.close() }
            await("the web view destroyed") { pages.made[0].closed && engine.webViewCount == 0 }
        }

    @Test
    fun withoutProfilesTheTabFailsRatherThanShareItsData() =
        runBlocking {
            pages.keepsLoginSetsApart = false
            val model = BrowserModel(session())
            onMain {
                model.open()
                model.addressText = "example.com"
                model.submit()
            }
            await("the refusal shown") { model.hasFailed }
            onMain {
                assertEquals("engine.no_profiles", model.tab.error_code)
                assertFalse("the tab has no web view after all", model.hasPage)
                assertTrue(pages.made.isEmpty())
            }
        }

    /**
     * A tab's kept state (051), through the real core and a store on disk, with the app's own
     * engine over pages that have no WebView: a tab that leaves the front is asked for its
     * state; the core keeps it; and when the app starts again and the tab is brought in front,
     * its web view is made from that state, with the address it was at to fall back on. The
     * tab that was in front at the end was never asked, and is loaded. Nothing is fetched: the
     * pages are the test's, and their addresses are the device's own, where nothing listens.
     */
    @Test
    fun aTabThatLeftTheFrontIsMadeFromItsStateWhenTheAppStartsAgain() =
        runBlocking {
            val folder = java.nio.file.Files.createTempDirectory("webtiger-state").toFile()
            try {
                val live = config(LaunchOptions()).copy(data_dir = folder.path)
                val first = NativeCore.start(live, engine, main).also { core = it }
                val model = BrowserModel(BrowserSession(first, engine, scope))
                onMain { model.open() }
                await("the window's first snapshot") { model.tab.tab_id != 0L }
                val firstTab = onMain { model.tab.tab_id }
                onMain {
                    model.isEditingAddress = true
                    model.addressText = "127.0.0.1:9/one"
                    model.submit()
                }
                await("the load reaching the web view") { pages.made.size == 1 && pages.made[0].loaded.isNotEmpty() }
                arrive(pages.made[0], "http://127.0.0.1:9/one", "One")
                await("the first page") { model.tab.title == "One" }
                pages.made[0].hasState = "the first tab's state".toByteArray()
                assertEquals("in front, a tab is asked nothing", 0, onMain { pages.made[0].statesAsked })

                // Another tab comes in front: the first has left it, and is asked, once.
                onMain { model.openTab() }
                await("the new tab in front") { model.tab.tab_id != 0L && model.tab.tab_id != firstTab }
                await("the first tab asked for its state") { pages.made[0].statesAsked == 1 }
                onMain {
                    model.isEditingAddress = true
                    model.addressText = "127.0.0.1:9/two"
                    model.submit()
                }
                await("the second load reaching its web view") { pages.made.size == 2 && pages.made[1].loaded.isNotEmpty() }
                arrive(pages.made[1], "http://127.0.0.1:9/two", "Two")
                await("the second page") { model.tab.title == "Two" }
                // The core has answered since the state was handed over: it is kept by now.
                first.request(Request(query_spaces = QuerySpaces()))
                assertEquals(1, onMain { pages.made[0].statesAsked })
                first.stop()

                // The app starts again, over the same store, with web views of its own.
                val pagesAgain = FakePages()
                val engineAgain = SystemWebViewEngine(pagesAgain)
                val second = NativeCore.start(live, engineAgain, main).also { core = it }
                val again = BrowserModel(BrowserSession(second, engineAgain, scope))
                onMain { again.open() }
                await("both tabs back, the second in front and loaded") {
                    again.tabs.size == 2 && pagesAgain.made.size == 1 && pagesAgain.made[0].loaded == listOf("http://127.0.0.1:9/two")
                }
                assertTrue("the tab in front was never asked: nothing to make it from", onMain { pagesAgain.made[0].restored.isEmpty() })

                // The first is brought in front: its web view is made from its state.
                val asleep = onMain { again.tabs.first().tab_id }
                onMain { again.activate(asleep) }
                await("the first tab's web view") { pagesAgain.made.size == 2 }
                await("it is made from its state") { pagesAgain.made[1].restored.isNotEmpty() }
                onMain {
                    assertEquals(listOf("the first tab's state" to "http://127.0.0.1:9/one"), pagesAgain.made[1].restored)
                    assertTrue("and not loaded beside it", pagesAgain.made[1].loaded.isEmpty())
                }
            } finally {
                core?.stop()
                folder.deleteRecursively()
            }
        }
}
