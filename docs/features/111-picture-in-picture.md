# 111 — Picture in picture (W7)

| | |
|---|---|
| **Status** | **Designed; nothing built.** The engines' part is not known well enough to build on: §3.1's trials come first, and the design is changed by what they find. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "picture-in-picture and media controls". 000 §3 has, for automatic picture in picture and media controls, "The engines' own picture-in-picture, with controls in the sidebar": [110](110-what-is-playing.md) is the controls, and this is the picture in picture |
| **Builds on** | [052](052-what-keeps-a-tab-awake.md): the adapter's script in every page and every frame, and what keeps a tab awake. [110](110-what-is-playing.md): what is playing among a window's tabs, and the row at the sidebar's foot. [024](024-several-spaces.md): a window's Spaces. [048](048-the-command-bar.md): the command bar |
| **Last updated** | 2026-12-12 |

## 1. User story

I am watching a talk in a tab. I go to another tab to write something down: the talk goes on in a small window of the system's, over everything, and I go on watching it while I write. When I come back to its tab, the talk is back in its page. I can send it there myself too, from the command bar, and bring it back the same way. On a phone, when I leave the app with a film playing full screen, it goes on in the corner of the screen.

## 2. What is in it, and what is not

In it:

- **A page's video in the system's picture-in-picture window**, by the engine's own way to it: WebKit's on Apple's systems; on Android, the activity's own, with the page's video full screen.
- **By itself, on Apple's systems:** leaving a tab whose video plays, for another tab or another Space of the window, puts its video in picture in picture; coming back to the tab brings it back to its page (D1, D2).
- **When the app is left:** on Android, a video the page plays full screen goes on in picture in picture, as in Chrome (D3); on an iPhone and an iPad, what WebKit does by itself (§3.1).
- **The command bar's Picture in Picture and Leave Picture in Picture**, for the tab in front (D4).
- **A tab whose video is in picture in picture is kept awake**, as one that plays sound is (052).

Not in it:

- **A whole page in a window of its own** (the Document Picture-in-Picture interface): neither WebKit nor the System WebView offers it. Chromium's, on the desktop, is W6's to weigh.
- **A video the page draws itself** (a canvas, or frames with no `<video>` element): the script finds no video.
- **The controls of the system's window** (play, pause, close, back to the page): the system's, as they are.
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What the engines allow, and what is to be tried first

What is known, from the engines' documents and what others report, and not yet tried here:

- **WebKit** has the standard interface for it: a video's `requestPictureInPicture()`, the document's `exitPictureInPicture()`, and the events `enterpictureinpicture` and `leavepictureinpicture`. A page may ask only in answer to a person's gesture; what the app runs in a page counts as one while it runs (WebKit's bug 258037: "For historical momentum reasons, these APIs act as if operating with a user gesture"; since 2023 it is not left behind once the script ends). So the adapter's script, in its own world, may ask for a page's video, within the script that asks.
- **On a Mac** the system draws the window, in a process of its own. A sandboxed app's window is reported not to appear without a temporary exception of the sandbox's for that process; WebTiger's debug builds are not sandboxed, and the sandbox and the entitlements are settled with distribution (001 §9, F9).
- **On an iPhone and an iPad** WebKit allows it by default (`allowsPictureInPictureMediaPlayback`). For a video to go on when the app is left, the app needs the background mode for audio, AirPlay and picture in picture, and an audio session for playback; a video full screen is reported to go into picture in picture by itself then, and one in the page not.
- **On Android** picture in picture is an activity's, the whole window's (`enterPictureInPictureMode`, or by itself from Android 12, `setAutoEnterEnabled`): a view inside the window, as the System WebView is, has none of its own, and whether the WebView offers the standard interface at all is to be tried. What the window would show is the WebView's own view of a video full screen (`onShowCustomView`), which is then the whole window.

Tried first, before anything is built, and this document changed by what they find:

1. **The iPhone simulator:** the adapter's script asks a page's video, in a frame of the page and in the page; the events are heard; the video comes back to its page when asked; what happens when the app is left, with the video in the page and full screen.
2. **Android's emulator:** whether the WebView offers the interface at all (`document.pictureInPictureEnabled`); the activity's picture in picture with a video full screen, when the app is left.
3. **A Mac, by hand, with the owner's word:** the same as the iPhone's, with the system's window on the screen. No test or trial puts it there without that word.
4. **A video of the test site's own** for the suites: made in the page (a canvas's stream) or a small file the site makes, whichever the engines play and put in picture in picture.

### 3.2 What the core knows

The adapter says two things more of a page (052's `PageActivityChanged`): that a video of it with a picture plays, and that a video of it is in picture in picture, whoever put it there (the page, its own controls, the adapter). The core keeps them as it keeps sound, and forgets them when the page commits another, its renderer goes, or the tab sleeps or closes. A tab whose video is in picture in picture is kept awake (`KEEP_AWAKE_PICTURE`), and its row in the strip and the sidebar has a mark for it, as for sound (058).

### 3.3 What the core decides

- **Leaving a tab** (Apple's systems; D1): when a tab the window showed is shown no more (another tab in front, another Space shown; a tab beside it in a split is still shown, 084), and it has a video that plays and is not in picture in picture, the core asks its engine to put it there (`WebViewPictureInPicture`, enter). Not for a tab the person took out of picture in picture themselves while it was in front (D5), until it is left again.
- **Coming back** (D2): when a tab whose video the core put in picture in picture is shown again, the core asks for it to come back. One the page or the person put there is left there.
- **The person's ask** (D4): `PictureInPicture { tab_id, enter }` for the tab in front: refused where it has no video that plays (`video.none`) or where none is in picture in picture to leave.
- **Leaving the app, on Android** (D3): the window says, with every change, whether its tab in front shows a video full screen that plays; the shell has the system put the activity in picture in picture as it is left only where the window says so. The shell decides nothing: it is told before it is asked.
- **A private window's tab** may go into picture in picture as any other: nothing of it is kept (D6). A Quick window's none: it is for one link.

### 3.4 The adapters

The adapter's script finds, in its frame, the video that plays with the largest picture in sight, and asks it; the adapter asks the first frame that said it has one, the page's own first. Leaving is asked of the document whose video is in picture in picture. Each answers at once with Ack, and the page's events then say what became of it, as for 110's pause. An engine that cannot says `host.unsupported`; the core then takes nothing as done.

On Android, unless the second trial finds otherwise, the adapter answers `WebViewPictureInPicture` with `host.unsupported` (a view inside the window has no window of its own), and says that a page shows a video full screen from the WebView's own word.

### 3.5 Where it is drawn

- **The command bar:** Picture in Picture while the tab in front has a video that plays; Leave Picture in Picture while its video is in picture in picture.
- **The strip and the sidebar:** a mark on a tab whose video is in picture in picture, said in words beside its name (058's marks).
- **110's row** is as it was: its name brings the tab in front, which brings its video back (D2).

## 4. The contract

Contract 1.95 would add:

- **`PageActivityChanged.plays_video`** and **`PageActivityChanged.in_picture`**: a video of the page with a picture plays; a video of the page is in picture in picture.
- **`KEEP_AWAKE_PICTURE`**: its page's video is in picture in picture.
- **`PictureInPicture { tab_id, enter }`**: answered with Ack, `tab.unknown`, or `video.none`.
- **The host request `WebViewPictureInPicture { web_view_id, enter }`:** answered with Ack, `webview.unknown`, or `host.unsupported`.
- **`WindowSnapshot.picture_on_leave`** (Android): the tab in front shows a video full screen that plays.

## 5. In what order

0. **The trials of §3.1,** and this document changed by them.
1. **The core and the contract:** §3.2, §3.3, tested headless through `FakeShell`.
2. **Apple's systems:** the script's ask and the events, in every frame; the commands; the marks; the adapter suite with fake mode's stand-in for the system's window (§7); the UI suites.
3. **Android:** the activity's picture in picture with a video full screen; the commands; the marks.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | By itself on leaving a tab | Yes, on Apple's systems, for a video that plays | Only when asked; a setting, on or off |
| D2 | Coming back to the tab | Brings back a video the core put in picture in picture | Leaves it there until the person closes it |
| D3 | Android | Only a video full screen, when the app is left | Nothing on Android |
| D4 | The person's own ask | The command bar's two commands, for the tab in front | A button in 110's row; a menu item on a Mac |
| D5 | A video the person brought back while its tab is in front | Not sent again until the tab is left again | Sent again at the next leaving whatever happened |
| D6 | A private window's tab | As any other | Never in picture in picture |

## 7. Tests

- **The core** (through `FakeShell`): leaving a tab whose video plays asks its engine, and coming back asks for it back; a tab whose video plays nothing, or is in picture in picture already, is asked nothing; the person's ask and its refusals; D5; what an engine does not do is taken back; a tab in picture in picture is kept awake and marked; a commit, a renderer gone, a tab asleep or closed forget it; a private window as any other; a Quick window none; Android's `picture_on_leave`.
- **The adapters:** the script finds the video, in the page and in a frame, and the page's events are said. No suite puts the system's window on a Mac's screen: in fake mode and in the adapter suite a stand-in of the adapter's answers for the system as the events would, and the real window is tried by hand (§8).
- **Pictures:** the marks in the strip and the sidebar.
- **The UI suites, in fake mode:** a page of the test site plays a video; another tab is opened and the stand-in says the video is in picture in picture; coming back brings it back; the commands.

## 8. What is not verified

To be filled as it is built. Known now: the system's window on a Mac can be seen only by hand, with the owner's word; an iPhone's and an iPad's leaving the app can be tried in the simulator only, not on a device, and Android's in the emulator.

## 9. Done checklist

- [ ] The trials (step 0), and this document changed by them.
- [ ] The core and the contract (step 1).
- [ ] Apple's systems (step 2).
- [ ] Android (step 3).
- [ ] The words, in `Localization/strings.json`.
- [x] 000 §11.1: §6's choices.
- [ ] The gate over each step.
- [ ] 000's W7 paragraph and 001, as each step is built.
