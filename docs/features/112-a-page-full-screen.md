# 112 — A page full screen

| | |
|---|---|
| **Status** | **Designed; nothing built.** What each engine does once it is let is to be tried first (§3.1), and the design changed by what that finds. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9, ahead of [111](111-picture-in-picture.md)'s part on Android, which needs it. 000 §5.5 has full screen among what a shell reports to the core; [003](003-android-shell.md) A11 left Android's for later |
| **Builds on** | [052](052-what-keeps-a-tab-awake.md): the adapter's script in every page and every frame, and what it says of a page (`PageActivityChanged`). [024](024-several-spaces.md): a window's Spaces. [043](043-the-sidebar.md): the sidebar and the window's parts |
| **Last updated** | 2026-12-12 |

## 1. User story

I press the full-screen button of a video on a page: the video fills the screen, and nothing of the window is in the way. Escape, the page's own button, or the system's way back brings the window back as it was. A game or a slideshow that asks for the whole screen has it the same way. Whatever is full screen, I am told for a moment which site it is and how to leave.

## 2. What is in it, and what is not

In it:

- **The Fullscreen interface for every page:** an element of the page fills the screen when the page asks in answer to a person's gesture (`requestFullscreen()`), and the window comes back when the page leaves it (`exitFullscreen()`), with the page's own events (`fullscreenchange`). Today no page in WebTiger can (§3.1).
- **A film's own full screen,** as each engine plays one: WebKit's player on Apple's systems, the WebView's view of the page full screen on Android.
- **Leaving:** Escape on a keyboard, the system's back on Android, the page's own button, and the core's ask when the tab is no longer shown (D3).
- **A notice** of the site that is full screen and of how to leave, for a few seconds (D2).
- **The core told** (000 §5.5): which tab of a window is full screen. It asks the engine to leave when that tab is no longer shown, and [111](111-picture-in-picture.md)'s part on Android needs to know a film is full screen.

Not in it:

- **The window's own full screen** (a Mac's green button): the system's, as it is.
- **Keeping the pointer or the keyboard to the page** (the Pointer Lock and Keyboard Lock interfaces): later, if at all.
- **Turning the screen to the film's orientation** (`screen.orientation.lock`): as the device is held (D5).
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What the engines offer, and what is to be tried first

Found on 2026-12-12, by a test that only read what a page is offered, and by [111](111-picture-in-picture.md)'s trials:

- **WebKit in WebTiger offers a page no full screen**, on a Mac and on the iPhone simulator alike: `WKPreferences.isElementFullscreenEnabled` is false by default, and the engine leaves it so. `requestFullscreen()` is not defined in a page, nor its older, prefixed form; only a film's own `webkitEnterFullscreen()` is. On an iPhone a film plays full screen in the system's player anyway (111 D7).
- **The System WebView offers a page no full screen in WebTiger** (Android's emulator): `document.fullscreenEnabled` is false, and `requestFullscreen()` is refused ("Fullscreen is not supported"), whether a finger on the page or a script asks. The shell does not take the WebView's view of a page full screen (`WebChromeClient.onShowCustomView`), and the WebView is reported to offer full screen only to an app that does.

What is known from the engines' documents, and not tried here:

- **WebKit, let** (`isElementFullscreenEnabled`), shows the element full screen itself, and says where it is in `WKWebView.fullscreenState` (not in full screen, entering, in it, leaving), which can be watched. On a Mac it is reported to use a window of its own that takes a Space of its own, as Safari's full screen does. `closeAllMediaPresentations` leaves full screen, and picture in picture with it.
- **The System WebView,** once the app takes `onShowCustomView`, hands the app a view of the page full screen, which the app puts over its window; the page goes back into the WebView when the app calls the callback it was given (`onCustomViewHidden`), or when the page leaves full screen itself (`onHideCustomView`).

Tried first, before anything is built, and this document changed by what they find:

1. **Apple's simulators,** the iPhone's and the iPad's: with element full screen let, in the adapter suite's process (its web view in a window, as 111 found a film needs) and in the app; a page's element and a film; what the page and `fullscreenState` say; leaving by Escape on a keyboard, by the page, by `closeAllMediaPresentations`, and by a script in the adapter's world; whether WebKit draws anything of its own that says which site is full screen.
2. **A Mac:** the same, the app's own window full screen, in a UI test of the trial's own, which serves the test site. It is the app's window, as the UI suite puts on the screen, and the Mac is left alone while it is tried.
3. **Android's emulator:** the shell taking `onShowCustomView` in a trial's build; whether `document.fullscreenEnabled` is then true; the view over the window; back; the page leaving by itself.
4. **A page of the test site's** that asks full screen for an element, on a person's press, and says what happened, beside 111's `/film`.

### 3.2 What the core knows

The adapter says one thing more of a page (052's `PageActivityChanged`): that an element of it, or a film of its own, is full screen. The core keeps it for the tab, and forgets it when the page commits another, its renderer goes, or the tab sleeps or closes. A window's snapshot says which of its tabs is full screen, if one is; the shell draws its notice from that tab's site, which the snapshot already has.

### 3.3 What the core decides

- **A tab that is no longer shown leaves full screen** (D3): when another tab is brought in front, another Space shown, the tab closed or its window closed, by whatever asked for it (a shortcut, a link from another app, a command), the core asks the tab's engine to leave (`WebViewLeaveFullScreen`). The page's own full screen is otherwise the page's and the engine's: the core does not decide when a page may go full screen.
- **111 on Android:** that the tab in front shows a film full screen that plays is what 111's `picture_on_leave` is made of.
- **A private window's tab, and a Quick window's,** as any other's (D1).

### 3.4 The adapters

- **Apple's** lets WebKit's element full screen (`isElementFullscreenEnabled`). Its script, already in every frame (052), hears the page's `fullscreenchange` and a film's `webkitbeginfullscreen` and `webkitendfullscreen`, and says full screen as it says sound. Leaving is asked of the page by the adapter's script (`document.exitFullscreen()`), or by `closeAllMediaPresentations` where the trial finds the script is not enough.
- **Android's** takes the WebView's view of a page full screen: the window shows it over everything else, the system's bars hidden (D4), and the system's back gives it back. The adapter says full screen when the view is handed over and when it is taken back, and leaves when the core asks by calling the callback it was given.

### 3.5 Where it is drawn

- **The notice** (D2): "*site* is full screen", and how to leave ("Press Esc to leave" with a keyboard; "Go back to leave" on Android's phones and tablets), for three seconds, at the top of the screen, where the shell can draw over what is full screen: on Android's window; on Apple's systems where the trial finds WebKit's full screen leaves the app room for it, or says the site itself.
- **The window** is as it was when the page leaves: the same tab in front, the sidebar or the strip as they were.

## 4. The contract

The next minor version of the contract would add:

- **`PageActivityChanged.full_screen`:** an element of the page, or a film of its own, is full screen.
- **`WindowSnapshot.full_screen_tab_id`:** the window's tab that is full screen; 0 for none.
- **The host request `WebViewLeaveFullScreen { web_view_id }`:** answered with Ack, or `webview.unknown`.

## 5. In what order

Built before 111's steps: every system lacks it, and 111's part on Android needs it.

0. **The trials of §3.1,** and this document changed by them.
1. **The core and the contract:** §3.2, §3.3, tested headless through `FakeShell`.
2. **Apple's systems:** element full screen let; the script's word; leaving; the notice; the suites.
3. **Android:** the view over the window; the system's bars; back; the notice; the suites.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | Which pages may go full screen | Every page that asks in answer to a gesture, as the engines let it, in every window | Only in a normal window's tabs |
| D2 | The notice | The site's name and how to leave, for three seconds, where the shell can draw it | None; until the pointer or a finger moves |
| D3 | A tab that is no longer shown | Leaves full screen: the core asks its engine | Left as the engine leaves it |
| D4 | Android's system bars while a page is full screen | Hidden (a swipe from the edge shows them for a moment) | Shown |
| D5 | The screen's orientation while a film is full screen | As the device is held | Turned to the film's, as Chrome turns it |

## 7. Tests

- **The core** (through `FakeShell`): a page that says it is full screen is the window's full-screen tab, and is not once it says it has left; another tab in front, another Space shown, the tab or its window closed, each ask its engine to leave; what the engine does not do changes nothing the page did not say; a commit, a renderer gone, a tab asleep or closed forget it; a private window's tab and a Quick window's as any other's.
- **The adapters,** against the test site's page of §3.1: a press on its button puts its element full screen and the adapter says so, in the page and in a frame; leaving by the page, by the core's ask, and on Android by the system's back; a film's own full screen.
- **Pictures:** the notice, in both themes, on each system that draws it.
- **The UI suites, in fake mode:** the test site's page full screen and back, by a press and by Escape where there is a keyboard; the notice; the window as it was.

## 8. What is not verified

To be filled as it is built. Known now: a Mac's full screen takes a Space of its own, which only the Mac's UI suite and a trial by hand may put on the screen.

## 9. Done checklist

- [ ] The trials (step 0), and this document changed by them.
- [ ] The core and the contract (step 1).
- [ ] Apple's systems (step 2).
- [ ] Android (step 3).
- [ ] The words, in `Localization/strings.json`: the notice.
- [x] 000 §11.1: §6's choices.
- [ ] The gate over each step.
- [ ] 000's W7 paragraph and 001, as each step is built.
