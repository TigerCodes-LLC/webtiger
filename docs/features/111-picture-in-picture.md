# 111 — Picture in picture (W7)

| | |
|---|---|
| **Status** | **Designed, and tried on the simulators and the emulator (§3.1); nothing built.** The trials changed §2, §3.1, §3.4 and §5 to §8: an iPad's WebKit puts a page's film in the system's window when the adapter's script asks; the iPhone simulator has no picture in picture; and Android's WebView has none, and in WebTiger no full screen either, which comes first ([112](112-a-page-full-screen.md)). The Mac's trial waits for the owner's word. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "picture-in-picture and media controls". 000 §3 has, for automatic picture in picture and media controls, "The engines' own picture-in-picture, with controls in the sidebar": [110](110-what-is-playing.md) is the controls, and this is the picture in picture |
| **Builds on** | [052](052-what-keeps-a-tab-awake.md): the adapter's script in every page and every frame, and what keeps a tab awake. [110](110-what-is-playing.md): what is playing among a window's tabs, and the row at the sidebar's foot. [024](024-several-spaces.md): a window's Spaces. [048](048-the-command-bar.md): the command bar |
| **Last updated** | 2026-12-12, after trials 1, 2 and 4 |

## 1. User story

I am watching a talk in a tab. I go to another tab to write something down: the talk goes on in a small window of the system's, over everything, and I go on watching it while I write. When I come back to its tab, the talk is back in its page. I can send it there myself too, from the command bar, and bring it back the same way. On a phone, when I leave the app with a film playing full screen, it goes on in the corner of the screen.

## 2. What is in it, and what is not

In it:

- **A page's video in the system's picture-in-picture window**, by the engine's own way to it: WebKit's on Apple's systems; on Android, the activity's own, with the page's video full screen.
- **By itself, on Apple's systems:** leaving a tab whose video plays, for another tab or another Space of the window, puts its video in picture in picture; coming back to the tab brings it back to its page (D1, D2).
- **When the app is left:** on Android, a video the page plays full screen goes on in picture in picture, as in Chrome (D3), once a page can go full screen there ([112](112-a-page-full-screen.md)); on an iPhone and an iPad, what WebKit does by itself: a film in picture in picture stays there, and one that plays in the page is paused until the app is back (§3.1).
- **On an iPhone, a film in the page** where the page asks for that (`playsinline`), as Safari plays it, and full screen where it does not (D7).
- **The command bar's Picture in Picture and Leave Picture in Picture**, for the tab in front (D4).
- **A tab whose video is in picture in picture is kept awake**, as one that plays sound is (052).

Not in it:

- **A whole page in a window of its own** (the Document Picture-in-Picture interface): neither WebKit nor the System WebView offers it. Chromium's, on the desktop, is W6's to weigh.
- **A video the page draws itself** (a canvas, or frames with no `<video>` element): the script finds no video.
- **The controls of the system's window** (play, pause, close, back to the page): the system's, as they are.
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What the engines allow, as tried

The four trials asked for before anything is built:

1. **The iPhone simulator,** with the iPad simulator beside it: made on 2026-12-12, in the app and in the adapter suite's own process (below).
2. **Android's emulator:** made on 2026-12-12, in the device suite's process (below).
3. **A Mac, by hand, with the owner's word:** not made. The system's window, asked by a tap on the page and by the adapter's world. No test or trial puts it on the screen without that word.
4. **A film of the test site's own:** made. `/film.mp4` is a second of H.264 with no sound, which every engine tried played from the test site, though the site answers no request for a range of bytes; `/film` is a page that plays it, asks it into picture in picture and back, and says each thing that happens to it.

What they found:

- **The iPhone simulator has no picture in picture.** AVKit says so (`AVPictureInPictureController.isPictureInPictureSupported()` is false; iOS 27.2), and WebKit offers none: `document.pictureInPictureEnabled` and `webkitSupportsPresentationMode('picture-in-picture')` are false, and `requestPictureInPicture()` is refused (`NotSupportedError`), asked by a tap on the page in the app (given the background mode for audio for the trial) and by a script in the adapter suite's process. Nothing of picture in picture can be tried there, and so not in the gate's iPhone.
- **An iPhone plays a page's film only full screen in WebTiger.** WebKit's `allowsInlineMediaPlayback` is false by default on an iPhone, and the engine leaves it so: a film that the page asks to play in the page (`playsinline`), as Safari plays it, is played full screen instead (`webkitbeginfullscreen`). With it allowed, as tried, the film played in the page (D7).
- **The iPad simulator has it** (iPadOS 27.2): AVKit says so, and WebKit offers it. A tap on the page's button that asks `requestPictureInPicture()` put the film in the system's window over the app (`webkitpresentationmodechanged`, then `enterpictureinpicture`); with the app left, the window stayed over the home screen and the film was not paused; the page's other button brought it back (`leavepictureinpicture`). The same with the background mode for audio, AirPlay and picture in picture and without it: none of this needs it.
- **The adapter's own world may ask, with no tap.** In the adapter suite's process on the iPad simulator, a script in the adapter's world (`callAsyncJavaScript`, in its content world) asked the page's film into picture in picture, and it went: what §3.3 has the engine asked for by itself (D1) and from the command bar (D4) can be done by the adapter's script. A web view in no window loaded no film, and the ask was refused as the film not being ready (`InvalidStateError`): the suite puts its web view in a window.
- **A film that plays in the page when the app is left** is paused, and plays again when the app is back; it does not go into picture in picture by itself (the iPad; the iPhone with inline playback allowed). One that is in picture in picture already stays there.
- **The System WebView has neither picture in picture nor, in WebTiger, full screen** (Android's emulator, with its WebView as installed): `document.pictureInPictureEnabled` is false, and `requestPictureInPicture()` is refused (`NotSupportedError`, "Picture-in-Picture is not available"); `document.fullscreenEnabled` is false, and `requestFullscreen()` is refused ("Fullscreen is not supported"), whether a finger on the page or a script asks. WebTiger's shell does not take the WebView's view of a page full screen (`onShowCustomView`), and the WebView is reported to offer full screen only to an app that does: without it no page can go full screen at all, a film included ([112](112-a-page-full-screen.md), which is to show it). The film itself played, from a script as from a finger.

What is known, from the engines' documents and what others report, and not tried here:

- **On a Mac** the system draws the window, in a process of its own. A sandboxed app's window is reported not to appear without a temporary exception of the sandbox's for that process; WebTiger's debug builds are not sandboxed, and the sandbox and the entitlements are settled with distribution (001 §9, F9).
- **On Android** picture in picture is an activity's, the whole window's (`enterPictureInPictureMode`, or by itself from Android 12, `setAutoEnterEnabled`): a view inside the window, as the System WebView is, has none of its own, as trial 2 found. What the window would show is the WebView's own view of a page full screen (`onShowCustomView`), once the shell takes it (112).

Still to try, besides the Mac's: a device, an iPhone (whose simulator has none) and an iPad; and Android's activity in picture in picture with a page full screen, once 112 is built.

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

On Android the adapter answers `WebViewPictureInPicture` with `host.unsupported`: the WebView has no picture in picture of its own (§3.1). That a page shows a film full screen it says once the shell takes the WebView's view of it (112).

On an iPhone the engine allows a film to play in the page where the page asks (`allowsInlineMediaPlayback`, D7): without it, no film of a page plays in a tab, and there is none to put in picture in picture by leaving the tab.

### 3.5 Where it is drawn

- **The command bar:** Picture in Picture while the tab in front has a video that plays; Leave Picture in Picture while its video is in picture in picture.
- **The strip and the sidebar:** a mark on a tab whose video is in picture in picture, said in words beside its name (058's marks).
- **110's row** is as it was: its name brings the tab in front, which brings its video back (D2).

## 4. The contract

The minor version of the contract after 112's, which is built first, would add:

- **`PageActivityChanged.plays_video`** and **`PageActivityChanged.in_picture`**: a video of the page with a picture plays; a video of the page is in picture in picture.
- **`KEEP_AWAKE_PICTURE`**: its page's video is in picture in picture.
- **`PictureInPicture { tab_id, enter }`**: answered with Ack, `tab.unknown`, or `video.none`.
- **The host request `WebViewPictureInPicture { web_view_id, enter }`:** answered with Ack, `webview.unknown`, or `host.unsupported`.
- **`WindowSnapshot.picture_on_leave`** (Android): the tab in front shows a video full screen that plays.

## 5. In what order

0. **The trials of §3.1,** and this document changed by them: made on the simulators and the emulator on 2026-12-12; the Mac's to come, with the owner's word.
1. **The core and the contract:** §3.2, §3.3, tested headless through `FakeShell`.
2. **Apple's systems:** the script's ask and the events, in every frame; the commands; the marks; the adapter suite with fake mode's stand-in for the system's window (§7); the UI suites.
3. **Android,** once a page can go full screen there (112): the activity's picture in picture with a video full screen; the commands; the marks.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | By itself on leaving a tab | Yes, on Apple's systems, for a video that plays | Only when asked; a setting, on or off |
| D2 | Coming back to the tab | Brings back a video the core put in picture in picture | Leaves it there until the person closes it |
| D3 | Android | Only a video full screen, when the app is left | Nothing on Android |
| D4 | The person's own ask | The command bar's two commands, for the tab in front | A button in 110's row; a menu item on a Mac |
| D5 | A video the person brought back while its tab is in front | Not sent again until the tab is left again | Sent again at the next leaving whatever happened |
| D6 | A private window's tab | As any other | Never in picture in picture |
| D7 | A film on an iPhone | In the page where the page asks (`playsinline`), as Safari plays it; full screen where it does not | Full screen only, as WebKit's default is |
| D8 | Where the adapter's picture in picture is tested against WebKit | The iPad simulator, in the gate: the adapter suite's class for it, with its web view in a window | By hand on the iPad simulator, outside the gate, with a stand-in in the gate |

## 7. Tests

- **The core** (through `FakeShell`): leaving a tab whose video plays asks its engine, and coming back asks for it back; a tab whose video plays nothing, or is in picture in picture already, is asked nothing; the person's ask and its refusals; D5; what an engine does not do is taken back; a tab in picture in picture is kept awake and marked; a commit, a renderer gone, a tab asleep or closed forget it; a private window as any other; a Quick window none; Android's `picture_on_leave`.
- **The adapters:** the script finds the video, in the page and in a frame, and the page's events are said. Against real WebKit, on the iPad simulator, the adapter's world asks the test site's film into picture in picture and back, with the suite's web view in a window (D8). The iPhone simulator has none, and no suite puts the system's window on a Mac's screen: there, and in fake mode, a stand-in of the adapter's answers for the system as the events would, and the Mac's real window is tried by hand (§8).
- **Pictures:** the marks in the strip and the sidebar.
- **The UI suites, in fake mode:** a page of the test site plays a video; another tab is opened and the stand-in says the video is in picture in picture; coming back brings it back; the commands. On the iPad simulator, by hand, the same with the system's real window.
- **An iPhone's film in the page** (D7), against the test site, in the adapter suite on the iPhone simulator.

## 8. What is not verified

To be filled as it is built. Known now: the Mac's window can be seen only by hand, with the owner's word (trial 3); the iPhone simulator has no picture in picture, so an iPhone's is not seen at all until a device is tried; an iPad's was seen in its simulator and on no device; that the system's window goes on playing after the app is left, without the background mode, was seen for seconds only; Android's activity in picture in picture waits for 112.

## 9. Done checklist

- [ ] The trials (step 0), and this document changed by them: 1, 2 and 4 on 2026-12-12; 3, the Mac's, waits for the owner's word.
- [ ] The core and the contract (step 1).
- [ ] Apple's systems (step 2).
- [ ] Android (step 3).
- [ ] The words, in `Localization/strings.json`.
- [x] 000 §11.1: §6's choices.
- [ ] The gate over each step.
- [ ] 000's W7 paragraph and 001, as each step is built.
