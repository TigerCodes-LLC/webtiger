// The app's one activity: a window over the process's session. Almost nothing is in it.
package com.tigercodes.webtiger

import android.app.PictureInPictureParams
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.print.PrintJob
import android.print.PrintManager
import android.util.Rational
import android.view.KeyEvent
import android.view.ViewGroup
import android.webkit.MimeTypeMap
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.ComposeView
import androidx.lifecycle.ViewModel
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.ViewModelProvider
import com.tigercodes.webtiger.design.WebTigerTheme
import com.tigercodes.webtiger.ui.AppDefaultBrowser
import com.tigercodes.webtiger.ui.AppSharer
import com.tigercodes.webtiger.ui.BrowserModel
import com.tigercodes.webtiger.ui.BrowserSession
import com.tigercodes.webtiger.ui.BrowserWindow
import com.tigercodes.webtiger.ui.CatalogueScreen
import com.tigercodes.webtiger.ui.FillableWindow
import com.tigercodes.webtiger.ui.ImportSource
import com.tigercodes.webtiger.ui.LaunchOptions
import com.tigercodes.webtiger.ui.LocalWindowKeys
import com.tigercodes.webtiger.ui.MemoryWatch
import com.tigercodes.webtiger.ui.PrivateWindows
import com.tigercodes.webtiger.ui.StandInBrowser
import com.tigercodes.webtiger.ui.StartFailed
import com.tigercodes.webtiger.ui.WindowKeys
import com.tigercodes.webtiger.ui.standInSays
import com.tigercodes.webtiger.webview.AppPermissions
import com.tigercodes.webtiger.webview.AppPrinter
import com.tigercodes.webtiger.webview.pickerTypes
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    /** The app's own permissions, while this window is their way to ask the system (014). */
    private var permissions: AppPermissions? = null

    /** The window's answer to a keyboard's keys (036), asked before anything in the window has a key. */
    private val keys = WindowKeys()

    /**
     * What passes the system's word on its memory to the core (055), told when this window
     * comes in front and when it leaves. Null in fake mode, whose session listens to nothing.
     */
    private var memory: MemoryWatch? = null

    /** The app's printer (105), while this window gives the way to start the system's printing: not in fake mode. */
    private var printer: AppPrinter? = null
    private var sharer: AppSharer? = null

    /** The system's browser role (109), while this window gives the ways to ask for it: not in fake mode. */
    private var browserRole: AppDefaultBrowser? = null

    /** Says to the core what the system says of the default browser (109 §3.6). Null where the core did not start. */
    private var saysDefaultBrowser: (() -> Unit)? = null

    /**
     * Picture in picture as the app is left (111 §3.5): what the system is told, and when it is
     * asked. Null for the catalogue, and on a device that has no picture in picture.
     */
    private var picture: PictureOnLeave? = null

    /** Pauses the sound of the tab whose page the system's small window showed, as the person closes it (111 D10). Null where the core did not start. */
    private var closesPicture: ((Long) -> Unit)? = null

    /** The system's own question for its browser role, which Android starts for a result only. */
    private val asksForTheRole =
        registerForActivityResult(ActivityResultContracts.StartActivityForResult()) {
            // Whatever the person said: what the system says now is what counts.
            saysDefaultBrowser?.invoke()
        }

    /** What is told when the system's dialog has been answered: one question is up at a time. */
    private var answered: (() -> Unit)? = null

    /** Asks the system for permissions by name, with the system's own dialog. */
    private val asksTheSystem =
        registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {
            // Whatever the person said: what the app now holds is what counts.
            answered.also { answered = null }?.invoke()
        }

    /** The launcher's shortcuts (103), given while the app is in front. */
    private val shortcuts by lazy { LauncherShortcuts(applicationContext) }

    /** What is given what the system's file picker picked (019): one picker is open at a time. */
    private var picked: ((List<String>) -> Unit)? = null

    /** The system's picker of documents, for one file and for several. */
    private val picksOne =
        registerForActivityResult(ActivityResultContracts.OpenDocument()) { file ->
            picked.also { picked = null }?.invoke(listOfNotNull(file?.toString()))
        }
    private val picksSeveral =
        registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { files ->
            picked.also { picked = null }?.invoke(files.map { it.toString() })
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val debuggable = applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0
        val launch = launchOptions(intent, debuggable)
        if (launch.catalogue) {
            // The design catalogue needs no core: none is started.
            setContent { WebTigerTheme { CatalogueScreen() } }
            return
        }
        val session = (application as WebTigerApp).session(launch)
        memory = session.getOrNull()?.memory
        // Picture in picture as the app is left (111 §3.5), where the device has it at all: a
        // phone short of memory may have none, and the system is then told and asked nothing.
        if (packageManager.hasSystemFeature(PackageManager.FEATURE_PICTURE_IN_PICTURE)) {
            picture = PictureOnLeave(PictureOnLeave.byItself(Build.VERSION.SDK_INT, launch.pictureAsked))
        }
        // A page the core lets use the camera, the microphone or the location gets it when the
        // system lets the app: this window is how the system is asked. Not in fake mode, whose
        // session has nothing to ask with.
        permissions =
            session.getOrNull()?.systemPermissions?.also { own ->
                own.asker = { names, done ->
                    answered = done
                    ownStart { asksTheSystem.launch(names) }
                }
            }
        // A page's file input opens the system's picker of documents: this window is how it
        // is started. Not in fake mode, whose session has no chooser to start it with.
        session.getOrNull()?.files?.picker = { asked, done ->
            picked = done
            val types = pickerTypes(asked.kinds, MimeTypeMap.getSingleton()::getMimeTypeFromExtension).toTypedArray()
            ownStart { if (asked.several) picksSeveral.launch(types) else picksOne.launch(types) }
        }
        // The system's printing (105): this window is how it is started, as Android prints from
        // an activity only, and the print is said closed when the window is in front again. Not
        // in fake mode, whose session has no printer to start it with.
        printer =
            session.getOrNull()?.printer?.also { own ->
                own.starter = { document, name ->
                    val job: PrintJob? = ownStart { getSystemService(PrintManager::class.java)?.print(name, document, null) }
                    job?.let { made -> { AppPrinter.printed(made) } }
                }
            }
        // The system's share sheet (106): this window is how it is started. Not in fake mode,
        // whose session has no sharer: a page shared there goes to the session's own clipboard.
        sharer = session.getOrNull()?.sharer?.also { own -> own.starter = { chooser -> ownStart { startActivity(chooser) } } }
        // The system's browser role (109 §3.6): this window is how it is asked for, by the
        // system's own question or its settings of default apps. Not in fake mode, whose stand-in
        // answers by itself, and says what this launch asked it to: each window a suite starts
        // says for itself, whatever one before it said.
        browserRole =
            (session.getOrNull()?.systemBrowser as? AppDefaultBrowser)?.also { own ->
                own.questioner = { question -> ownStart { asksForTheRole.launch(question) } }
                own.starter = { screen -> ownStart { startActivity(screen) } }
            }
        if (savedInstanceState == null) (session.getOrNull()?.systemBrowser as? StandInBrowser)?.says = standInSays(launch)
        saysDefaultBrowser = session.getOrNull()?.let { running -> running::sayDefaultBrowser }
        val window = ViewModelProvider(this)[WindowHolder::class.java]
        // The system's small window closed by the person (111 D10): the window shown asks the
        // core to pause the sound of the tab whose page it showed there.
        closesPicture = session.getOrNull()?.let { running -> { tab -> window.shown(running).pictureClosed(tab) } }
        // Started with what another app handed over, words to search for (028), an address
        // to open (031) or text it shared (107), or by a shortcut of the launcher (103): the
        // core is asked once the window is open. Not when the window is being made again from what it was: it was
        // asked then.
        if (savedInstanceState == null) {
            session.getOrNull()?.let { running ->
                handedOver(intent, window.model(running))
                if (Shortcuts.asked(intent) == ShortcutAsk.NewPrivateWindow) {
                    // The first window opens behind the private one, as it is there when a
                    // private window is opened from it: its way back names its Space.
                    val first = window.model(running)
                    running.scope.launch { first.open() }
                    window.showPrivate(running)
                }
            }
        }
        // The window is drawn by Compose, inside a view of the app's own that lets the system's
        // Autofill reach the page it shows (032, ui/FillableWindow.kt).
        val drawn =
            ComposeView(this).apply {
                setContent {
                    WebTigerTheme {
                        CompositionLocalProvider(LocalWindowKeys provides keys) {
                            session.fold(
                                onSuccess = { running ->
                                    // The launcher's shortcuts follow the Spaces the first
                                    // window knows, while the app is in front (103).
                                    ShortcutsFollowSpaces(window.model(running), running, shortcuts)
                                    // One window at a time (037 §5.3): the private window while
                                    // it is shown, otherwise the first. Each is a window of its
                                    // own, with its own state: neither is drawn as the other.
                                    val shown = window.shown(running)
                                    // Picture in picture as the app is left (111 §3.5): as the
                                    // core says of the window shown, with every change; and the
                                    // tab whose page is full screen, whose sound the system's
                                    // window closed pauses (D10).
                                    val onLeave = shown.pictureOnLeave
                                    val fullScreenTab = shown.fullScreen?.tab_id
                                    LaunchedEffect(onLeave, fullScreenTab) { pictureOnLeave(onLeave, fullScreenTab) }
                                    key(shown) {
                                        BrowserWindow(
                                            running,
                                            shown,
                                            importSource = importSource(launch),
                                            private =
                                                PrivateWindows(
                                                    isOpen = window.hasPrivate,
                                                    other = window.model(running).spaceName,
                                                    show = { window.showPrivate(running) },
                                                    leave = window::leavePrivate,
                                                    close = window::closePrivate,
                                                ),
                                        )
                                    }
                                },
                                onFailure = { failure -> StartFailed(WebTigerApp.startCode(failure)) },
                            )
                        }
                    }
                }
            }
        setContentView(FillableWindow(this).apply { addView(drawn, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)) })
    }

    /** A keyboard's keys (036): the window is asked first, and what it answers nothing else has. */
    override fun dispatchKeyEvent(event: KeyEvent): Boolean = keys.handle(event) || super.dispatchKeyEvent(event)

    /**
     * What another app handed over while the window is there, words (028), an address (031) or
     * text it shared (107), or what a shortcut of the launcher asks (103): the window comes forward, and the core is
     * asked. It goes to the app's first window, and never to a private one (037): when a
     * private window is what is shown, the first window is shown again, with what was handed
     * over; the private one stays open behind. A shortcut for a private window shows one.
     */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val launch = launchOptions(this.intent, applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0)
        if (launch.catalogue) return
        (application as WebTigerApp).session(launch).getOrNull()?.let { running ->
            val window = ViewModelProvider(this)[WindowHolder::class.java]
            if (Shortcuts.asked(intent) == ShortcutAsk.NewPrivateWindow) {
                window.showPrivate(running)
            } else if (handedOver(intent, window.model(running))) {
                window.leavePrivate()
            }
        }
    }

    override fun onStart() {
        super.onStart()
        memory?.inFront(true)
    }

    override fun onStop() {
        memory?.inFront(false)
        // Stopped after it was told it is out of the system's small window, before it was in
        // front: the person closed it (111 D10).
        picture?.stopped()?.let { tab -> closesPicture?.invoke(tab) }
        super.onStop()
    }

    override fun onResume() {
        super.onResume()
        // The system's printing is shown over the window: the window is in front again once it
        // has gone (105 §3.6).
        printer?.printingClosed()
        // What the system says of the default browser (109 §3.6): it may have changed while the
        // window was behind, in the system's settings, by its question, or by another browser's.
        saysDefaultBrowser?.invoke()
        // In front again: a start of the window's own is over, and the system is told the core's
        // word again (111 §3.5); and out of the system's small window, nothing was closed.
        picture?.ownStart = false
        picture?.resumed()
        tellTheSystem()
    }

    /**
     * In the system's small window, or out of it (111 §3.5): out of it while it is stopped, the
     * person closed it, and the sound of the tab whose page it showed is paused (D10).
     */
    override fun onPictureInPictureModeChanged(
        isInPictureInPictureMode: Boolean,
        newConfig: Configuration,
    ) {
        super.onPictureInPictureModeChanged(isInPictureInPictureMode, newConfig)
        val leaving = picture ?: return
        if (isInPictureInPictureMode) {
            leaving.entered()
        } else {
            leaving.left(stopped = !lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED))?.let { tab -> closesPicture?.invoke(tab) }
        }
    }

    /**
     * The person leaves the window (Home, the list of recent apps, another app): on Android 10
     * and 11, which cannot be told beforehand, it asks the system for picture in picture where
     * the core said so (111 §3.5). Not for a start of its own, for which the system says this too.
     */
    override fun onUserLeaveHint() {
        super.onUserLeaveHint()
        if (picture?.asksAsItIsLeft == true) enterPictureInPictureMode(PictureInPictureParams.Builder().setAspectRatio(Rational(16, 9)).build())
    }

    /** The core's word for the window shown (111 §3.5), handed to the system its way, and the tab whose page is full screen (D10). */
    private fun pictureOnLeave(
        said: Boolean,
        fullScreenTab: Long?,
    ) {
        picture?.said = said
        picture?.fullScreenTab = fullScreenTab
        tellTheSystem()
    }

    /**
     * Tells the system whether to put the window in its small window if the person leaves it
     * now (111 §3.5), in a window of a film's usual shape: from Android 12, which can be told
     * beforehand. Before, the window asks as it is left ([onUserLeaveHint]).
     */
    private fun tellTheSystem() {
        val leaving = picture ?: return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && leaving.byItself) {
            setPictureInPictureParams(PictureInPictureParams.Builder().setAspectRatio(Rational(16, 9)).setAutoEnterEnabled(leaving.toldBeforehand).build())
        }
    }

    /**
     * One of the window's own starts of something of the system's over it (111 §3.5): the
     * system's question for a permission, its picker, its printing, its share sheet, the browser
     * role's screens. The person is not leaving the app: picture in picture does not follow it,
     * until the window is in front again.
     */
    internal fun <T> ownStart(start: () -> T): T {
        picture?.ownStart = true
        tellTheSystem()
        try {
            return start()
        } catch (failure: RuntimeException) {
            // Nothing was started: the window is in front still.
            picture?.ownStart = false
            tellTheSystem()
            throw failure
        }
    }

    override fun onDestroy() {
        // The window goes, and the system's dialog with it: nobody can be asked from here, and
        // a question that was up is answered by what the app holds.
        permissions?.asker = null
        permissions = null
        answered.also { answered = null }?.invoke()
        // And its printing: nothing can be printed from here, and a print that was open is closed.
        printer?.starter = null
        printer?.printingClosed()
        printer = null
        // And its sharing: nothing can be shared from here.
        sharer?.starter = null
        sharer = null
        // And its ways to the system's browser role: nothing can be asked from here.
        browserRole?.questioner = null
        browserRole?.starter = null
        browserRole = null
        saysDefaultBrowser = null
        super.onDestroy()
    }

    companion object {
        /** `--ez webtiger.fake true`: fake mode (003 §7). Debuggable builds only. */
        const val EXTRA_FAKE = "webtiger.fake"

        /** `--es webtiger.fake.start <address>`: what every new window opens in fake mode. */
        const val EXTRA_FAKE_START = "webtiger.fake.start"

        /** `--ez webtiger.fake.first_run true`: in fake mode, nobody has chosen where searches go yet (020). */
        const val EXTRA_FAKE_FIRST_RUN = "webtiger.fake.first_run"

        /**
         * `--ei webtiger.fake.clock_step 86400`: in fake mode, how far the core's clock moves
         * each time it is read, in seconds, to see a day pass (049).
         */
        const val EXTRA_FAKE_CLOCK_STEP = "webtiger.fake.clock_step"

        /**
         * `--ei webtiger.fake.sleep_after 5`: in fake mode, how long a tab is out of sight
         * before the core puts it to sleep, in seconds, to see one sleep (053).
         */
        const val EXTRA_FAKE_SLEEP_AFTER = "webtiger.fake.sleep_after"

        /**
         * `--ei webtiger.fake.live_tabs 2`: in fake mode, the most tabs that are alive at once,
         * to see the limit met (054). Without it fake mode has none.
         */
        const val EXTRA_FAKE_LIVE_TABS = "webtiger.fake.live_tabs"

        /**
         * `--ei webtiger.fake.memory_short_every 3`: in fake mode, how often the core acts as
         * though the system had said it is short of memory, in seconds, to see what follows
         * (055). Without it: never.
         */
        const val EXTRA_FAKE_MEMORY_SHORT_EVERY = "webtiger.fake.memory_short_every"

        /**
         * `--ez webtiger.fake.standard true`: in fake mode, the core starts on the standard
         * session of the plan's budgets (060), with its tab in front at the start address:
         * for an app that is to be measured on it.
         */
        const val EXTRA_FAKE_STANDARD = "webtiger.fake.standard"

        /**
         * `--es webtiger.fake.open "<address> <address> …"`: in fake mode, addresses the core
         * opens by itself, each as a link from another app is opened, for a run that is to be
         * measured with a list of sites open (063). With spaces or lines between them.
         */
        const val EXTRA_FAKE_OPEN = "webtiger.fake.open"

        /** `--ei webtiger.fake.open_every 20`: the seconds between them. Without it: none is opened. */
        const val EXTRA_FAKE_OPEN_EVERY = "webtiger.fake.open_every"

        /**
         * `--ez webtiger.fake.device_limits true`: in fake mode, the limit of live tabs is this
         * device's own, as it is outside fake mode, for a run that is to be of the app as it is
         * (063). Without it fake mode has none.
         */
        const val EXTRA_FAKE_DEVICE_LIMITS = "webtiger.fake.device_limits"

        /**
         * `--es webtiger.fake.guard "<rule>\n<rule>"`: in fake mode, rules for Guard, in the
         * syntax the public lists are written in, a rule to a line: for a run that must see a
         * request refused before there are lists (064). Without it Guard allows everything.
         */
        const val EXTRA_FAKE_GUARD = "webtiger.fake.guard"

        /**
         * `--es webtiger.fake.import "<a portable file's text>"`: the file the import page is
         * given when "Choose File…" is pressed, in fake mode, in the place of the system's
         * picker, which is the system's own screen and no test's to put up (085). Without it
         * fake mode has no file to choose, and shows no picker either. It is this window's
         * alone: the core is told nothing of it.
         */
        const val EXTRA_FAKE_IMPORT = "webtiger.fake.import"

        /**
         * `--es webtiger.fake.default_browser no`: fake mode's stand-in for the system says that
         * WebTiger is not the default browser, and may ask to be (109 §3.8). Without it, or with
         * any other value, it says that WebTiger is the default. It is this window's launch's:
         * the core is told only what the stand-in says.
         */
        const val EXTRA_FAKE_DEFAULT_BROWSER = "webtiger.fake.default_browser"

        /**
         * `--ez webtiger.fake.picture_asked true`: in fake mode, the window asks the system for
         * picture in picture as the person leaves it, the way of Android 10 and 11, whatever
         * Android runs it (111 §3.5): for a suite that must see that way on a newer device. It
         * is this window's launch's: the core is told nothing of it.
         */
        const val EXTRA_FAKE_PICTURE_ASKED = "webtiger.fake.picture_asked"

        /**
         * Where a window's import page has its file from: the system's picker in the app
         * started for real; in fake mode what the launch gave, or nothing.
         */
        fun importSource(launch: LaunchOptions): ImportSource =
            if (launch.fake) ImportSource.Given(launch.importFile?.toByteArray(Charsets.UTF_8)) else ImportSource.Picker

        /** The words of [ACTION_SEARCH_WORDS]. */
        const val EXTRA_WORDS = "webtiger.search.words"

        /**
         * Search for [EXTRA_WORDS] in a new tab (028): what [SearchWordsActivity] starts the
         * window with. The words are handed to the core as words to search for, and are never
         * anything else.
         */
        const val ACTION_SEARCH_WORDS = "com.tigercodes.webtiger.action.SEARCH_WORDS"

        /** Hands the words an intent carries to a window's model. An intent that carries none does nothing. */
        fun searchWords(intent: Intent?, model: BrowserModel) {
            if (intent?.action != ACTION_SEARCH_WORDS) return
            intent.getStringExtra(EXTRA_WORDS)?.takeIf { it.isNotBlank() }?.let(model::searchFor)
        }

        /** The text of [ACTION_OPEN_SHARED]. */
        const val EXTRA_SHARED = "webtiger.shared.text"

        /**
         * Open what another app shared (107): what [SharedTextActivity] starts the window with.
         * The text is handed to the core as it was shared: whether there is an address in it to
         * open, or words to search for, is the core's to say.
         */
        const val ACTION_OPEN_SHARED = "com.tigercodes.webtiger.action.OPEN_SHARED"

        /** The text another app shared that an intent carries. Null for any other intent, and for one that carries none. */
        fun shared(intent: Intent?): String? {
            if (intent?.action != ACTION_OPEN_SHARED) return null
            return intent.getStringExtra(EXTRA_SHARED)?.takeIf { it.isNotBlank() }
        }

        /** Hands the text another app shared to a window's model. An intent that carries none does nothing. */
        fun openShared(intent: Intent?, model: BrowserModel) {
            shared(intent)?.let(model::openShared)
        }

        /**
         * How long an address from another app may be to be handed on (031). One that is longer
         * is not handed on at all: a part of an address is another address.
         */
        const val LONGEST_ADDRESS = 8_000

        /**
         * The address the system asks the window to show (031): a link pressed in another app.
         * As it was given. Null for an intent that is not the system's "view", or that names no
         * address, or one too long. Nothing else of the intent is read: not what else the other
         * app put in it, and not who sent it.
         */
        fun address(from: Intent?): String? {
            if (from?.action != Intent.ACTION_VIEW) return null
            return from.dataString?.takeIf { it.isNotBlank() && it.length <= LONGEST_ADDRESS }
        }

        /**
         * Hands the address an intent asks to be shown to a window's model, which asks the core:
         * whether it is one to open is the core's to say, and nothing is made of it here.
         */
        fun openAddress(intent: Intent?, model: BrowserModel) {
            address(intent)?.let(model::openFromOutside)
        }

        /**
         * Hands a window's model what an intent carries from another app: words, an address, or
         * text it shared; or what a shortcut of the launcher asks of it (103). Not when the system is making the
         * window again from the list of recent apps: the intent it brings then is the one the
         * window was first started with, and what that carried was handed over the first time.
         */
        fun handedOver(intent: Intent?, model: BrowserModel): Boolean {
            if (intent != null && intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) return false
            searchWords(intent, model)
            openAddress(intent, model)
            openShared(intent, model)
            // What a shortcut of the launcher asks of the first window (103). A private
            // window is the activity's to show.
            val asked = Shortcuts.asked(intent)
            when (asked) {
                ShortcutAsk.NewTab -> model.openTabFromOutside()
                is ShortcutAsk.ShowSpace -> model.showSpaceFromOutside(asked.id)
                ShortcutAsk.NewPrivateWindow, null -> Unit
            }
            // Whether there was anything for the first window: words, an address, shared text,
            // or a shortcut's ask.
            return (intent?.action == ACTION_SEARCH_WORDS && !intent.getStringExtra(EXTRA_WORDS).isNullOrBlank()) ||
                address(intent) != null ||
                shared(intent) != null ||
                asked == ShortcutAsk.NewTab ||
                asked is ShortcutAsk.ShowSpace
        }

        /** `--ez webtiger.catalogue true`: the design catalogue instead of a browser (004). Debuggable builds only. */
        const val EXTRA_CATALOGUE = "webtiger.catalogue"

        /**
         * What a launch asked for. Fake mode and the catalogue are honoured in a debuggable build
         * only: an intent from another app must not be able to start a shipped WebTiger without
         * its data, or as something other than a browser.
         */
        fun launchOptions(intent: Intent?, debuggable: Boolean): LaunchOptions {
            if (!debuggable || intent == null) return LaunchOptions()
            val catalogue = intent.getBooleanExtra(EXTRA_CATALOGUE, false)
            if (!intent.getBooleanExtra(EXTRA_FAKE, false)) return LaunchOptions(catalogue = catalogue)
            return LaunchOptions(
                fake = true,
                fakeStart = intent.getStringExtra(EXTRA_FAKE_START).orEmpty(),
                catalogue = catalogue,
                firstRun = intent.getBooleanExtra(EXTRA_FAKE_FIRST_RUN, false),
                clockStep = intent.getIntExtra(EXTRA_FAKE_CLOCK_STEP, 0).coerceAtLeast(0),
                sleepAfter = intent.getIntExtra(EXTRA_FAKE_SLEEP_AFTER, 0).coerceAtLeast(0),
                liveTabs = intent.getIntExtra(EXTRA_FAKE_LIVE_TABS, 0).coerceAtLeast(0),
                memoryShortEvery = intent.getIntExtra(EXTRA_FAKE_MEMORY_SHORT_EVERY, 0).coerceAtLeast(0),
                standardSession = intent.getBooleanExtra(EXTRA_FAKE_STANDARD, false),
                open =
                    intent
                        .getStringExtra(EXTRA_FAKE_OPEN)
                        .orEmpty()
                        .split(Regex("\\s+"))
                        .filter { it.isNotEmpty() },
                openEvery = intent.getIntExtra(EXTRA_FAKE_OPEN_EVERY, 0).coerceAtLeast(0),
                deviceLimits = intent.getBooleanExtra(EXTRA_FAKE_DEVICE_LIMITS, false),
                guardRules = intent.getStringExtra(EXTRA_FAKE_GUARD).orEmpty(),
                importFile = intent.getStringExtra(EXTRA_FAKE_IMPORT),
                notDefaultBrowser = intent.getStringExtra(EXTRA_FAKE_DEFAULT_BROWSER) == "no",
                pictureAsked = intent.getBooleanExtra(EXTRA_FAKE_PICTURE_ASKED, false),
            )
        }
    }
}

/**
 * Keeps the window's model while the activity is made again, and closes the window in the core
 * when the activity is gone for good.
 */
class WindowHolder : ViewModel() {
    private var model: BrowserModel? = null

    /**
     * The private window (037), when there is one: a second window of the core's, which the
     * app shows in place of the first while `showingPrivate`.
     */
    private var private by mutableStateOf<BrowserModel?>(null)
    private var showingPrivate by mutableStateOf(false)

    /** The window the app opened with: where links from other apps go, whatever is shown. */
    fun model(session: BrowserSession): BrowserModel = model ?: BrowserModel(session).also { model = it }

    /** The window the app shows now: the private one while it is shown, otherwise the first. */
    fun shown(session: BrowserSession): BrowserModel = private?.takeIf { showingPrivate } ?: model(session)

    /** There is a private window, shown or behind. */
    val hasPrivate: Boolean get() = private != null

    /** Opens a private window, or shows the one there is. */
    fun showPrivate(session: BrowserSession) {
        if (private == null) private = BrowserModel(session, asPrivate = true)
        showingPrivate = true
    }

    /** Shows the first window again. The private one stays open behind it. */
    fun leavePrivate() {
        showingPrivate = false
    }

    /** Closes the private window in the core, with everything of it, and shows the first. */
    fun closePrivate() {
        showingPrivate = false
        private?.close()
        private = null
    }

    override fun onCleared() {
        private?.close()
        model?.close()
    }
}
