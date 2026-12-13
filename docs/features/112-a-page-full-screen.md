# 112 — A page full screen

| | |
|---|---|
| **Status** | **Steps 1 and 2 of three built** (§5): the core and the contract (1.95), and Apple's systems, each of which has passed its gate (§9). There WebKit puts an element of a page full screen, the adapter says when a page is and when it has left, and has it leave when the core asks; a Mac's window shows the site's name and how to leave over WebKit's full screen, for three seconds. Android's part is step 3; until then its adapter answers `WebViewLeaveFullScreen` with `host.unsupported`, and no page goes full screen there. Tried first on every system but Windows (§3.1): once the engine lets it, WebKit does a page's full screen itself, and the System WebView does it once the shell takes its view of it; on an iPhone and an iPad WebKit draws its own notice of the site, and the Mac and Android have none until the shell draws it. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9, ahead of [111](111-picture-in-picture.md)'s part on Android, which needs it. 000 §5.5 has full screen among what a shell reports to the core; [003](003-android-shell.md) A11 left Android's for later |
| **Builds on** | [052](052-what-keeps-a-tab-awake.md): the adapter's script in every page and every frame, and what it says of a page (`PageActivityChanged`). [024](024-several-spaces.md): a window's Spaces. [043](043-the-sidebar.md): the sidebar and the window's parts |
| **Last updated** | 2026-12-13, with Apple's systems' gate |

## 1. User story

I press the full-screen button of a video on a page: the video fills the screen, and nothing of the window is in the way. Escape, the page's own button, or the system's way back brings the window back as it was. A game or a slideshow that asks for the whole screen has it the same way. Whatever is full screen, I am told for a moment which site it is and how to leave.

## 2. What is in it, and what is not

In it:

- **The Fullscreen interface for every page:** an element of the page fills the screen when the page asks in answer to a person's gesture (`requestFullscreen()`), and the window comes back when the page leaves it (`exitFullscreen()`), with the page's own events (`fullscreenchange`). Today no page in WebTiger can (§3.1).
- **A film's own full screen,** as each engine plays one: WebKit's on Apple's systems, the WebView's view of the page full screen on Android.
- **Leaving:** the page's own button; Escape on a Mac; WebKit's close button and a swipe down on an iPhone and an iPad; the system's back on Android; and the core's ask when the tab is no longer shown (D3).
- **A notice** of the site that is full screen and of how to leave, for a few seconds, where the engine draws none: on a Mac and on Android. On an iPhone and an iPad, WebKit draws its own (D2).
- **The core told** (000 §5.5): which tab of a window is full screen. It asks the engine to leave when that tab is no longer shown, and [111](111-picture-in-picture.md)'s part on Android needs to know a film is full screen.

Not in it:

- **The window's own full screen** (a Mac's green button): the system's, as it is.
- **Keeping the pointer or the keyboard to the page** (the Pointer Lock and Keyboard Lock interfaces): later, if at all.
- **Turning the screen to the film's orientation** (`screen.orientation.lock`): as the device is held (D5).
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What the engines offer, as tried

The four trials asked for before anything was built, made on 2026-12-12:

1. **Apple's simulators,** the iPhone 17's and the iPad Pro 11-inch's (M5), on iOS and iPadOS 27.2: in the app, by a UI test of the trial's own, and in the adapter suite's process; the engine changed for the trial to let element full screen.
2. **A Mac:** the same, in a UI test of the trial's own. It is the app's window that went full screen, as the UI suite puts it on the screen, and the Mac was left alone while it was tried.
3. **Android's emulator,** with its System WebView as installed: in the adapter suite's process, with the shell changed for the trial to take the WebView's view of a page full screen and put it over the window.
4. **A page of the test site's:** `/full-screen`, an orange box with two buttons in its middle, one that asks the box full screen and one that asks back out of it, and lines that say what the engine offers and each thing that happens. Its buttons are in the middle of the box because WebKit's close button covers the screen's top left (below).

What they found:

- **WebKit in WebTiger offers a page no full screen today**, on a Mac and on the iPhone simulator alike: `WKPreferences.isElementFullscreenEnabled` is false by default, and the engine leaves it so. `requestFullscreen()` is not defined in a page, nor its older, prefixed form; only a film's own `webkitEnterFullscreen()` is.
- **Let, WebKit does it all itself, in the app.** With `isElementFullscreenEnabled` set, a page is offered full screen (`document.fullscreenEnabled`, and both ways to ask), and a press on the page's button put its element full screen in a window of WebKit's own: over the app on the iPhone and the iPad, in a Space of its own on a Mac. The page heard `fullscreenchange` as it went and as it came back, each time: four times in one run on each simulator, and three on a Mac.
- **On an iPhone and an iPad WebKit draws its own notice; on a Mac, none.** On the iPhone and the iPad, WebKit says "“*host*” is in full screen. Swipe down to exit." for a few seconds, and keeps a close button of its own at the screen's top left (named "Done"), over whatever of the page is there. On a Mac nothing was drawn over the page: pictures of the screen every 0.3 seconds, from the press to 3.3 seconds after it, show the page full screen from 0.7 seconds, and nothing over it.
- **Leaving, on Apple's systems:** the page's own button, everywhere; on the iPhone and the iPad, WebKit's close button and a swipe down; on a Mac, Escape. The Mac's ⌃⌘F, the system's way to leave a window's full screen, did not leave it; an Escape typed by the test did nothing on either simulator, which had no keyboard to type it on. A page that asks again while it is full screen is refused (`InvalidStateError`; a Mac, after its ⌃⌘F).
- **A script of the adapter's own world may ask WebKit, with no tap,** as for 111's picture in picture: in the adapter suite's process on the iPad simulator, with the web view in a window of the process's own, its ask put the page's element full screen and its `document.exitFullscreen()` brought it back, and the page heard both. But that process is no app: WebKit's own state (`WKWebView.fullscreenState`) stayed "entering" there, a second ask was refused (`InvalidStateError`), and `closeAllMediaPresentations` never returned in ten minutes. There, the adapter suite can see what the page says, and only the app's suites the rest.
- **The System WebView offers a page no full screen in WebTiger today:** `document.fullscreenEnabled` is false, and `requestFullscreen()` is refused ("Fullscreen is not supported"), whether a finger on the page or a script asks.
- **With the shell taking its view** (`WebChromeClient.onShowCustomView`), it does. `document.fullscreenEnabled` is true; a finger on the page's button had the WebView hand over a view of the page full screen, which the trial put over the window, and the page heard `fullscreenchange`. The WebView took its view back by itself (`onHideCustomView`), and the page heard it, each time: when the page left (by its own `exitFullscreen()`), when the app called the callback it was given (`onCustomViewHidden`), and when another page was loaded, which was not full screen. Twice in one run.
- **The WebView wants a person's gesture to go full screen:** an ask by the app's own script was refused ("Permissions check failed", and the page's `fullscreenerror`), for the box and for a film alike, where WebKit takes the adapter's script as a gesture. Leaving needs none: the app's script's `document.exitFullscreen()` was taken.

Not tried: a film full screen by a person's press, on any system (a film's own full screen on an iPhone is the system's player, 111 §3.1); a frame's element; whether the WebView draws anything over the view it hands over (nothing was looked at but the page's word); Escape on an iPad with a keyboard; a device.

### 3.2 What the core knows

The adapter says one thing more of a page (052's `PageActivityChanged`): that an element of it, or a film of its own, is full screen. The core keeps it for the tab, and forgets it when the page commits another, its renderer goes, or the tab sleeps or closes. A window's snapshot says which of its tabs in sight is full screen, if one is (where two are, beside each other or one over the other, the one that went full screen last), with the host of its page, which has committed, for the shell's notice: never the host of an address on its way, which a tab's summary shows while it loads.

### 3.3 What the core decides

- **A tab that is no longer shown leaves full screen** (D3): when another tab is brought in front, another Space shown, or the tab goes where it is not shown, by whatever asked for it (a shortcut, a link from another app, a command), the core asks the tab's engine to leave (`WebViewLeaveFullScreen`): at once, and once until the page next says what it does. A tab beside the one in front (084), a Preview over it (100) and a Quick window's tab (101) are in sight. A tab or a window that closes takes its page with its web view, and nothing is asked of it. What the engine does not do changes nothing the page has not said: a page asked to leave is full screen until it says otherwise. The page's own full screen is otherwise the page's and the engine's: the core does not decide when a page may go full screen.
- **111 on Android:** that the tab in front shows a film full screen that plays is what 111's `picture_on_leave` is made of.
- **A private window's tab, and a Quick window's,** as any other's (D1).

### 3.4 The adapters

- **Apple's** lets WebKit's element full screen (`isElementFullscreenEnabled`). Its script, already in every frame (052), hears the page's `fullscreenchange` and a film's `webkitbeginfullscreen` and `webkitendfullscreen`, and says full screen as it says sound: the page's word, read in the adapter's own world, where a page cannot change what `document.fullscreenElement` says. It is not WebKit's `fullscreenState`, which the adapter suite's process cannot see whole (§3.1). When the core asks, the script leaves (`document.exitFullscreen()`, in its own world, which WebKit takes). It never waits on `closeAllMediaPresentations`, which did not return in the trial.
- **Android's** takes the WebView's view of a page full screen (`onShowCustomView`): the window shows it over everything else, the system's bars hidden (D4), and the system's back gives it back. The adapter says full screen when the view is handed over and when the WebView takes it back (`onHideCustomView`), which it does however the page leaves (§3.1): the WebView's own word, which a page cannot fake. When the core asks, and on the system's back, it calls the callback it was given (`onCustomViewHidden`). It does not ask the page's `exitFullscreen()`, which the WebView would take, because there the adapter's script shares the page's world, and a page could change it.

### 3.5 Where it is drawn

- **The notice** (D2): "*site* is full screen", and how to leave ("Press Esc to leave" on a Mac; "Go back to leave" on Android), for three seconds, at the top of the screen, over what is full screen: on Android over the view in the window; on a Mac in a small window of the app's own over WebKit's. None on an iPhone or an iPad, where WebKit's says the same (§3.1).
- **The window** is as it was when the page leaves: the same tab in front, the sidebar or the strip as they were.

## 4. The contract

Contract 1.95 adds:

- **`PageActivityChanged.full_screen`:** an element of the page, or a film of its own, is full screen, as the engine's adapter says the engine says it, never from what the page's own script could change.
- **`WindowSnapshot.full_screen`** (`FullScreenView`): the tab, and the host of its page, which has committed. Of the window's tabs in sight, the one that went full screen last; absent where none is.
- **The host request `WebViewLeaveFullScreen { web_view_id }`:** has the page leave full screen as its own way out would, in a way the page cannot change. Answered with Ack, also where the page was not full screen; or `webview.unknown`.

## 5. In what order

Built before 111's steps: every system lacks it, and 111's part on Android needs it.

0. **The trials of §3.1,** and this document changed by them: made on 2026-12-12.
1. **The core and the contract:** §3.2, §3.3, tested headless through `FakeShell`.
2. **Apple's systems:** element full screen let; the script's word; leaving; the Mac's notice; the suites.
3. **Android:** the view over the window; the system's bars; back; the notice; the suites.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | Which pages may go full screen | Every page that asks in answer to a gesture, as the engines let it, in every window | Only in a normal window's tabs |
| D2 | The notice | The site's name and how to leave, for three seconds, where the engine draws none (a Mac, Android); an iPhone's and an iPad's are WebKit's own | None where the engine draws none; until the pointer or a finger moves |
| D3 | A tab that is no longer shown | Leaves full screen: the core asks its engine | Left as the engine leaves it |
| D4 | Android's system bars while a page is full screen | Hidden (a swipe from the edge shows them for a moment) | Shown |
| D5 | The screen's orientation while a film is full screen | As the device is held | Turned to the film's, as Chrome turns it |

## 7. Tests

- **The core** (through `FakeShell`, six tests in `wt-app/tests/full_screen.rs`): a page that says it is full screen is the window's, named by the host of the page that committed, never by that of an address on its way, and is not once it says it has left, by itself, with nothing asked; another tab in front, or another Space shown, has its engine asked to leave, at once and once, until the page says again; what the engine does not do changes nothing the page did not say; a tab beside the one in front, a Preview over it and a Quick window's tab are in sight, and asked nothing; a commit, a renderer gone, a tab asleep, closed or in a window that closes forget it, and nothing is asked; of two in sight, the last to go full screen is the window's; each window says its own, a private window's and a Quick window's as any other's.
- **Apple's adapter** (`WebKitFullScreenTests`, eight tests against real WebKit, three of them on the iPhone simulator alone, with the web view in a window): a script with a person's gesture presses the test site's button, which asks its box full screen, and the adapter says the page is; it says when the page leaves by itself, and when it leaves because the core asks; a film's own full screen, in the system's player, is said as the page's; what a page's own script makes up, that something of it went full screen, that a film did or that a film left, is not taken for the engine's word, though the adapter's script hears it; an ask for a web view that is not there is refused, and one for a page that is not full screen changes nothing. Two of its rules are tested without WebKit: a frame with something full screen makes the page full screen until none has, and a commit forgets them. A new web view went full screen and left each time, three times in one run of the iPhone simulator's suite: the trial's refusal (§3.1) was of the same web view. On a Mac the package's suite puts nothing full screen, which would take the screen during `unit`: it runs the five tests that need none, among them that the engine offers a page full screen.
- **Android's adapter,** on a device: a finger on the box's button hands its view over, and the adapter says so; it says when the WebView takes the view back, as the page leaves, as another page loads, and as the core asks; the page's word, with no finger, puts nothing full screen.
- **The window's model** (against a scripted core, `FullScreenNoticeTests`): it has the tab the core says is full screen, with the host of its page, and none once the page has left; and on a Mac the notice is shown as a page goes full screen, again for another tab's page, of the same site or another, and for the tab's next page, and put away as none is.
- **Pictures:** the notice, in both themes, on each system that draws it: a Mac's (`full-screen-notice`), and Android's with step 3.
- **The UI suites, in fake mode** (`FullScreenTests`): on a Mac, the test site's page full screen at a press of its button; the notice over WebKit's window, with the site's name and how to leave, gone by itself while the page is full screen still; Escape leaving, with the same tab in front; and a new tab from the app's menu while WebKit's window has the keyboard, which brings the window back with the new tab in front and no notice over it, the page having left, as its tab shows when it is in front again. On an iPhone, the page full screen and WebKit's own button leaving. Android's, by the system's back, with step 3.

## 8. What is not verified

**The core's mutants (step 1).** Fifteen changes to the core's new code, each run against the full-screen tests through the fake shell after a run unchanged: no ask at a flush, none sent, an ask at every flush, never taken as asked, a page's word that does not set the ask back, tabs in sight asked too, a Preview, a Quick window's tab or a tab beside taken as out of sight, the first to go full screen said and not the last, going full screen not counted, the host of the address on its way, the page's word not kept, and a commit or a renderer gone that keeps the page full screen. All fifteen were caught, each by the tests failing, not by a build that failed.

**Apple's adapter (step 2).** In the adapter suite's process, which is no app, WebKit takes a film out of its own full screen neither when the adapter asks nor when the page does: four seconds after each ask, in the page's world and in the adapter's, the film said it was full screen still. So the adapter suite sees a film's full screen said, and not its leaving: neither the script's word as a film leaves nor its call to `webkitExitFullscreen()` when the core asks. The app's suite on an iPhone is to see the first, by the system player's own button; nothing yet sees the second. The script's check that it is called in the frame that spoke, not in one that has since become another page, is not tested, as in 110. Mutants: twenty-two changes to the adapter's new code, each run against the full-screen tests after a run unchanged. Eight on the Mac, every one caught: its rules, the engine's setting and its answer, and the script's refusal of a film's made-up word. Fourteen on the iPhone simulator, every one caught but one: the script's word and what it listens for, how it leaves, the adapter's hearing of it, and the page's call into each frame. The one not caught took away the script's check of the frame it is called in, which only a frame that has become another page before its own word of leaving has arrived would meet.

**Apple's windows (step 2).** Tried first on a Mac, in a UI test of the trial's own: the notice was over WebKit's full-screen page, at the top of the screen's middle, and gone after three seconds, as a picture of that part of the screen showed; the suite found it there, though it lists none of the app's windows while WebKit's Space is shown; and ⌘T reached the app's menu while WebKit's window had the keyboard. Mutants: nine of the window's model, the notice's choice of when to show and of its words, and its drawing, against the package's tests, every one caught. Six against the Mac's UI tests, every one caught but one: no notice; a notice that does not go by itself; one not over WebKit's Space, which the suite did not find without its place on every Space and beside a window full screen; one with no site's name; and the adapter's leaving taken away, which failed the test of a tab out of sight, so that there the page leaves as the core asks, not by itself as its web view leaves the window. The one not caught kept the notice as the page left: its own three seconds put it away before the suite looked, and the choice to put it away is the model's test's. Not verified: the notice on a Mac with two screens, where it is to be on the window's (this Mac has one); a Quick window's page full screen, whose window has the notice too, by no test; the notice read by VoiceOver; an iPad, where WebKit's notice is as an iPhone's, by no run of the suite.

To be filled as the rest is built. Known now: a Mac's full screen takes a Space of its own, which only the Mac's UI suite and a trial may put on the screen; an iPad's Escape with a keyboard, and every device, are untried; a film full screen by a person's press was not tried on any system, nor a frame's element; whether the WebView draws anything of its own over the view it hands over was not looked at.

## 9. Done checklist

- [x] The trials (step 0), and this document changed by them: on the simulators, a Mac and the emulator, 2026-12-12.
- [x] The core and the contract (step 1), 2026-12-12: contract 1.95, the core's six tests and its fifteen mutants (§8); the adapters answer the new host request, Apple's with nothing to leave yet and Android's as one it does not know.
- [x] Apple's systems (step 2), 2026-12-12. The adapter: element full screen let; the script's word in every frame, in its own world, of an element full screen or a film's own; leaving when the core asks; eight tests against real WebKit, five of them on the Mac and all eight on the iPhone simulator, and twenty-two mutants, every one caught but one (§8). The window: the Mac's notice over WebKit's window, for three seconds, in a window's and a Quick window's; the model's two tests; the notice's pictures in both themes on the Mac; three UI tests, two on the Mac and one on the iPhone; fifteen mutants of the window's part, every one caught but one (§8).
- [ ] Android (step 3).
- [ ] The words, in `Localization/strings.json`: the notice, the Mac's way to leave and the catalogue's state with step 2; Android's way to leave with step 3.
- [x] 000 §11.1: §6's choices.
- [ ] The gate over each step. Step 1: gate 146, on 2026-12-12, every stage on its first run: `lint`, `core` (1358, 6 of them new, and the strings tool's 34), `unit` (747 on the Mac), `build`, the Mac's UI suite (122), `ios` (712 on the iPhone simulator), the iPhone's UI suite (90), `android` (834 and 45 on the JVM, run, as the contract they are built from had changed) and `android-device` (303 on the emulator). Step 2: gate 147, on 2026-12-12 and 13: `lint`, `core` (1358, and the strings tool's 34), `unit` (755 on the Mac, 8 of them new) and `build` on their first runs; then the Mac's UI suite failed one test of its 124, whose audit met a window of the system's AutoFill over a field of the app, not the app's; run alone three times it passed, and the gate was resumed from the Mac's UI suite on the same commit, every stage on its first run: the Mac's UI suite (124, 2 of them new), `ios` (721 on the iPhone simulator, 9 of them new), the iPhone's UI suite (91, 1 new), `android` (834 on the JVM, run, as the app's words had changed, and core-engine's 45, which Gradle answered from gate 146's run, as nothing they are built from had changed) and `android-device` (303 on the emulator).
- [ ] 000's W7 paragraph and 001, as each step is built.
