# 111 — Picture in picture (W7)

| | |
|---|---|
| **Status** | **Designed, tried on the simulators and the emulator (§3.1), its core built (step 1, contract 1.96) and gated (gate 149, §9), Apple's adapter built (step 2a) and gated (gate 150), and Apple's window built (step 2b) and gated (gate 151).** The core asks a page's engine to put its video in picture in picture as its tab is left and to bring it back as the tab is shown again, takes the person's ask from the command bar, keeps a tab awake for it, and says when Android's app is to go there as it is left. Apple's adapter says that a page's film plays, and that one is in picture in picture, in every frame, and puts it there and brings it back when the core asks: with the system's window in the app started for real, and with a stand-in of its own in fake mode, on a profile and in the adapter suite; an iPhone plays a film in the page where the page asks. Apple's window offers Picture in Picture and Leave Picture in Picture in its command bar, as the core says the page's video is, and a tab whose video is there has a mark of its own in the row (058); Android's adapter answers the core's ask with `host.unsupported`. The trials changed §2, §3.1, §3.4 and §5 to §8: an iPad's WebKit puts a page's film in the system's window when the adapter's script asks; the iPhone simulator has no picture in picture; and Android's WebView has none, and in WebTiger no full screen either, which comes first ([112](112-a-page-full-screen.md)). The Mac's trial waits for the owner's word. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "picture-in-picture and media controls". 000 §3 has, for automatic picture in picture and media controls, "The engines' own picture-in-picture, with controls in the sidebar": [110](110-what-is-playing.md) is the controls, and this is the picture in picture |
| **Builds on** | [052](052-what-keeps-a-tab-awake.md): the adapter's script in every page and every frame, and what keeps a tab awake. [110](110-what-is-playing.md): what is playing among a window's tabs, and the row at the sidebar's foot. [024](024-several-spaces.md): a window's Spaces. [048](048-the-command-bar.md): the command bar |
| **Last updated** | 2026-12-13, with Apple's window, and gate 151 over it |

## 1. User story

I am watching a talk in a tab. I go to another tab to write something down: the talk goes on in a small window of the system's, over everything, and I go on watching it while I write. When I come back to its tab, the talk is back in its page. I can send it there myself too, from the command bar, and bring it back the same way. On a phone, when I leave the app with a film playing full screen, it goes on in the corner of the screen.

## 2. What is in it, and what is not

In it:

- **A page's video in the system's picture-in-picture window**, by the engine's own way to it: WebKit's on Apple's systems; on Android, the activity's own, with the page's video full screen.
- **By itself, on Apple's systems:** leaving a tab whose video plays, for another tab or another Space of the window, puts its video in picture in picture; coming back to the tab brings it back to its page (D1, D2).
- **When the app is left:** on Android, a video the page plays full screen goes on in picture in picture, as in Chrome (D3), now that a page can go full screen there ([112](112-a-page-full-screen.md)); on an iPhone and an iPad, what WebKit does by itself: a film in picture in picture stays there, and one that plays in the page is paused until the app is back (§3.1).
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
- **An iPhone plays a page's film only full screen in WebTiger.** WebKit's `allowsInlineMediaPlayback` is false by default on an iPhone, and the engine left it so until step 2a: a film that the page asks to play in the page (`playsinline`), as Safari plays it, is played full screen instead (`webkitbeginfullscreen`). With it allowed, as tried, the film played in the page (D7).
- **The iPad simulator has it** (iPadOS 27.2): AVKit says so, and WebKit offers it. A tap on the page's button that asks `requestPictureInPicture()` put the film in the system's window over the app (`webkitpresentationmodechanged`, then `enterpictureinpicture`); with the app left, the window stayed over the home screen and the film was not paused; the page's other button brought it back (`leavepictureinpicture`). The same with the background mode for audio, AirPlay and picture in picture and without it: none of this needs it.
- **The adapter's own world may ask, with no tap.** In the adapter suite's process on the iPad simulator, a script in the adapter's world (`callAsyncJavaScript`, in its content world) asked the page's film into picture in picture, and it went: what §3.3 has the engine asked for by itself (D1) and from the command bar (D4) can be done by the adapter's script. A web view in no window loaded no film, and the ask was refused as the film not being ready (`InvalidStateError`): the suite puts its web view in a window.
- **A film that plays in the page when the app is left** is paused, and plays again when the app is back; it does not go into picture in picture by itself (the iPad; the iPhone with inline playback allowed). One that is in picture in picture already stays there.
- **The System WebView has neither picture in picture nor, in WebTiger, full screen** (Android's emulator, with its WebView as installed): `document.pictureInPictureEnabled` is false, and `requestPictureInPicture()` is refused (`NotSupportedError`, "Picture-in-Picture is not available"); `document.fullscreenEnabled` is false, and `requestFullscreen()` is refused ("Fullscreen is not supported"), whether a finger on the page or a script asks. WebTiger's shell does not take the WebView's view of a page full screen (`onShowCustomView`), and the WebView is reported to offer full screen only to an app that does: without it no page can go full screen at all, a film included ([112](112-a-page-full-screen.md), which is to show it). The film itself played, from a script as from a finger.

What is known, from the engines' documents and what others report, and not tried here:

- **On a Mac** the system draws the window, in a process of its own. A sandboxed app's window is reported not to appear without a temporary exception of the sandbox's for that process; WebTiger's debug builds are not sandboxed, and the sandbox and the entitlements are settled with distribution (001 §9, F9).
- **On Android** picture in picture is an activity's, the whole window's (`enterPictureInPictureMode`, or by itself from Android 12, `setAutoEnterEnabled`): a view inside the window, as the System WebView is, has none of its own, as trial 2 found. What the window would show is the WebView's own view of a page full screen (`onShowCustomView`), once the shell takes it (112).

Still to try, besides the Mac's: a device, an iPhone (whose simulator has none) and an iPad; and Android's activity in picture in picture with a page full screen, now that 112 is built.

### 3.2 What the core knows

The adapter says two things more of a page (052's `PageActivityChanged`): that a video of it with a picture plays, one that could be asked into picture in picture (not one the page keeps from it, `disablePictureInPicture`); and that a video of it is in picture in picture, whoever put it there (the page, its own controls, the adapter). The core keeps them as it keeps sound, and forgets them when the page commits another, its renderer goes, or the tab sleeps or closes. A tab whose video is in picture in picture is kept awake (`KEEP_AWAKE_PICTURE`), and its row in the strip and the sidebar has a mark for it, as for sound (058).

It keeps too, of each tab, what it asked of the page's video and has heard nothing of since; whether the video in picture in picture is there because the core put it there (D2); and whether the person brought it back while its tab was shown (D5). Each goes with the page, as the rest does.

### 3.3 What the core decides

- **Leaving a tab** (D1): when a tab a window showed in its row is shown no more (another tab in front, another Space shown; a tab beside it in a split is still shown, 084), and its page plays a video, and is heard, and the video is not in picture in picture, the core asks its engine to put it there (`WebViewPictureInPicture`, enter), once until the page says again. A page whose video plays without sound (a moving background, say) is left as it is. The core looks after every change, as it does for a page full screen (112). A Preview's tab and a Quick window's are in no row: neither is asked. Not for a tab the person took out of picture in picture themselves while it was shown (D5): that leaving is let go, and the next is as any other. The core asks whatever the system: an engine that has no picture in picture says so (`host.unsupported`, Android's), or the page's engine refuses it (WebKit, where the device has none: the iPhone simulator), and nothing comes of it.
- **Coming back** (D2): when a tab whose video the core put in picture in picture is shown in a row again, the core asks for it back, once until the page says again. The core put it there where it went there while its tab was shown in no row, or after the core had asked and before its page said anything else: a person who comes straight back to the tab, before the system's window has opened, has the video brought back as it opens. One the page or the person put there while its tab was shown is left there.
- **The person's ask** (D4): `PictureInPicture { tab_id, enter }`, which the command bar offers for the page a window shows (`WindowSnapshot.picture`): refused where its page plays no video (`video.none`), or, to bring one back, has none in picture in picture (`video.none`); a video there already is answered at once, and nothing is asked. The engine's refusal (`host.unsupported`) is the person's to hear. Nothing is taken as done: the page says what came of it.
- **Leaving the app, on Android** (D3): the window says, with every change, whether the page it shows has a video full screen that plays (`picture_on_leave`); the shell has the system put the activity in picture in picture as it is left only where the window says so. The shell decides nothing: it is told before it is asked.
- **A private window's tab** may go into picture in picture as any other: nothing of it is kept (D6). A Quick window's none: it is for one link. Its window offers no picture in picture, and says no `picture_on_leave`.

### 3.4 The adapters

On Apple's systems the adapter's script, in every frame (052), keeps which of its frame's films play with a picture, and which is in picture in picture, whoever put it there: read from what the players and the document say in the adapter's own world, which no script of the page's can change, whatever event it makes up; and says both with the rest of what the frame does. Asked to put the page's film there, the adapter tells the page's own frame, where a film of it plays, or else the first frame that said one of its did; the frame's script asks the film with the most of its picture in sight, as a person's press would (the adapter's world asks with a person's gesture, §3.1). Asked to bring it back, the adapter tells each frame that said a film of it is there. Each answers at once with Ack, and the page's events then say what became of it, as for 110's pause. An engine that cannot says `host.unsupported`; the core then takes nothing as done.

The system's window is the engine's only where the app gives it, started for real. In fake mode, on a profile (the real app under a test, as for 109) and in the adapter suite, a stand-in of the adapter's answers for the system: the film it is asked to put there is said to be there, and to be back when it is asked back, as the page's events would say it, and nothing of the system's is shown, nor anything of the page's changed. Apple's engine takes every ask: where the device has no picture in picture, as the iPhone simulator has none, WebKit refuses the script's ask, and nothing comes of it. It does not ask AVKit beforehand whether the device has one (§8). The stand-in has it everywhere, as every device has that WebTiger runs on.

On Android the adapter answers `WebViewPictureInPicture` with `host.unsupported`: the WebView has no picture in picture of its own (§3.1). That a page shows a film full screen it says since the shell takes the WebView's view of it (112); that the film plays it is to say with step 3.

On an iPhone the engine allows a film to play in the page where the page asks (`allowsInlineMediaPlayback`, D7): without it, no film of a page plays in a tab, and there is none to put in picture in picture by leaving the tab.

### 3.5 Where it is drawn

- **The command bar:** Picture in Picture while the tab in front has a video that plays; Leave Picture in Picture while its video is in picture in picture.
- **The strip and the sidebar:** a mark on a tab whose video is in picture in picture, said in words beside its name (058's marks).
- **110's row** is as it was: its name brings the tab in front, which brings its video back (D2).

## 4. The contract

1.96, after 112's 1.95:

- **`PageActivityChanged.plays_video`** and **`PageActivityChanged.in_picture`**: a video of the page with a picture plays, one that could be asked into picture in picture; a video of the page is in picture in picture.
- **`KEEP_AWAKE_PICTURE`**: its page's video is in picture in picture.
- **`WindowSnapshot.picture`** (`PictureView { tab_id, shown }`): the video of the page the window shows, where it plays one or has one in picture in picture, and whether it has; what the command bar offers. Absent in a Quick window.
- **`PictureInPicture { tab_id, enter }`**: answered with Ack, also where the video is there already (nothing is asked); `tab.unknown`; `video.none`, where the page plays no video, or has none there to bring back, as for a tab asleep; or the engine's refusal.
- **The host request `WebViewPictureInPicture { web_view_id, enter }`:** answered with Ack, also where there was nothing to put there or bring back; `webview.unknown`; or `host.unsupported`, where the engine has no picture in picture.
- **`WindowSnapshot.picture_on_leave`** (Android): the page the window shows has a video full screen that plays; never in a Quick window.

Its words: `error.video.none`, and `awake.why.picture` for the list of tabs that are awake (052).

## 5. In what order

0. **The trials of §3.1,** and this document changed by them: made on the simulators and the emulator on 2026-12-12; the Mac's to come, with the owner's word.
1. **The core and the contract:** §3.2, §3.3, tested headless through `FakeShell`.
2. **Apple's systems,** in two parts. (a) The adapter: the script's word and its ask, in every frame; the stand-in for the system's window (§3.4); an iPhone's film in the page (D7); the adapter suite (§7). (b) The window: the commands; the marks; the UI suites.
3. **Android,** where a page can go full screen since 112: the activity's picture in picture with a video full screen; the commands; the marks.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | By itself on leaving a tab | Yes, on Apple's systems, for a video that plays, heard: not one that plays without sound, as a page's moving background does | Only when asked; a setting, on or off |
| D2 | Coming back to the tab | Brings back a video the core put in picture in picture | Leaves it there until the person closes it |
| D3 | Android | Only a video full screen, when the app is left | Nothing on Android |
| D4 | The person's own ask | The command bar's two commands, for the tab in front | A button in 110's row; a menu item on a Mac |
| D5 | A video the person brought back while its tab is in front | Not sent again until the tab is left again | Sent again at the next leaving whatever happened |
| D6 | A private window's tab | As any other | Never in picture in picture |
| D7 | A film on an iPhone | In the page where the page asks (`playsinline`), as Safari plays it; full screen where it does not | Full screen only, as WebKit's default is |
| D8 | Where the adapter's picture in picture is tested against WebKit | With the stand-in, in the gate, on the Mac and the iPhone simulator; with the system's real window by hand on the iPad simulator, outside the gate (changed as step 2 was begun, §7) | The iPad simulator, in the gate: the adapter suite's class for it, with its web view in a window |

## 7. Tests

- **The core** (through `FakeShell`): leaving a tab whose video plays, heard, asks its engine, once, and coming back asks for it back, once; a page that plays no video, or one without sound, or whose video is in picture in picture already, or one beside the tab in front, is asked nothing; another Space shown asks; a video that goes there after the core asked, the person having come straight back, is brought back; the person's ask and its refusals, an engine's refusal among them, with nothing taken as done; D5; a tab in picture in picture is kept awake, and not put to sleep with the others; a commit, a renderer gone and a close forget it; a private window as any other; a Quick window none; Android's `picture_on_leave`.
- **Apple's adapter,** against real WebKit and the test site, on the Mac and the iPhone simulator: a film that plays is said, in the page and in a frame, and one that stops is said to have; not one the page keeps from picture in picture, nor a video that plays only sound, nor what a page's own script makes up; the stand-in puts the film there and brings it back, of the frame whose film is there whichever would go now, and the page hears nothing of it; a page with no film is asked, and nothing comes of it; a web view that is not there is refused; the engine stands in unless it is given the system's, which the app gives it only started for real, not in fake mode nor on a profile. On the iPhone simulator the system's is asked, and WebKit refuses it: nothing comes of it. By hand on the iPad simulator (D8), the same test asks the system's real window, with the suite's web view in a window, and the film goes there and comes back. No suite puts the system's window on a Mac's screen: the Mac's is tried by hand, with the owner's word (trial 3).
- **Why D8 changed,** as step 2 was begun: a stage of the iPad simulator's in each gate would boot a second simulator for one test class, and grow its data with every run, which nothing of the gate's clears; and the stand-in tests all of the adapter's part but the system's own window on every system the gate runs. The system's window is the system's: what the by-hand run shows of it holds until WebKit or the system changes.
- **Android's adapter:** `host.unsupported`, on the JVM (step 1); step 3's part on the device.
- **The window's model** (`PictureModelTests`, against a scripted core, on the Mac and the iPhone simulator): what the core says of the page's video, and none once it says none; Picture in Picture offered while the video plays in the page, Leave Picture in Picture while it is there, each with its own words, and each asking the core for that tab, with nothing taken as done; nothing offered, nor asked, where the page plays none.
- **The mark,** drawn alone, as 058's are (`TabDoingTests`): it differs from none, from the speaker and from the recording mark; with sound it is the one drawn, and with the camera the camera's is (058 §7). Not in the catalogue's pictures, as was planned: the window of marks there (058) shows its row's first two tabs only, and a mark is less of a whole window than a picture's comparison lets pass (058 §7).
- **The UI suites, in fake mode** (`PictureInPictureTests`, on the Mac and the iPhone): a page of the test site (`/film-heard`) plays a film and a sound at a press; its tab says "Playing sound"; another tab is opened and the tab says "In picture in picture", there still with another page in front, and Apple's audit passes; in front again, it says "Playing sound". The command bar offers Picture in Picture, not Leave Picture in Picture, and puts the film there; then Leave Picture in Picture brings it back. On the iPad simulator, by hand, the same with the system's real window.
- **An iPhone's film in the page** (D7), against the test site, in the adapter suite on the iPhone simulator: the film that asks to play in the page does, and one that does not is played full screen, by WebKit.

## 8. What is not verified

**The core (step 1).** Thirty-eight mutants of the core were run against its nine tests, each made and tested alone: thirty-six were caught. The two that lived took away a Quick window's own check in what a window offers of picture in picture and in whether its app is to go there as it is left: a Quick window's snapshot is made apart, and says neither, so the checks could change nothing, and they were taken out. Lines that the mutants showed, as they were written, could change nothing were taken out before they ran: who put a video there is said each time one goes there, and a renderer that goes leaves no page to say anything until another commits, which forgets the rest. Two mutants were not run, as each would ask the engine without end: one has the core not take its ask for a video back as asked, and one asks again however it has asked.

Known, and left so:

- **Who put a video there** is told by when it went (§3.3): where the core asked it into picture in picture as its tab was left, and its page has said nothing since, a video that goes there while the tab is shown again is taken as the core's, and brought back. So it should be when the system's window opens late, for a person who came straight back; but so it would be too were the engine to have done nothing of the core's ask, and the page then to put its own there before saying anything else. The adapter is to say that a video plays only where it could be asked there (§3.2), which leaves that to a refusal of the system's.
- **That a video is heard** is the page's sound (`plays_sound`), not the video's own: a page whose film plays without sound while something else of it is heard has its film sent.
- **The core asks on every system:** where the engine has no picture in picture, Android's says so, and on the iPhone simulator WebKit refuses the script's ask (§3.1); nothing comes of it.

**Apple's adapter (step 2a).** Forty mutants of the script, the page and the engine, on the iPhone simulator alone (none on a Mac, where one that put the system's window in the stand-in's place would show it), against `WebKitPictureInPictureTests`: 36 caught. Of the four that lived, one was a line that did nothing (the window's ear for a pause: the film's own hears it wherever the film is), which was taken out; one was a test that changed the film too soon (as the film began, what its player said next told the script that it was kept, before the ask came; the test waits now for the film to have begun); and two wanted tests, which were written: a video that plays only sound, and a film asked back of the frame whose film is there while another frame's would go now. Run again, with the film's own ear, the four were caught. Three of the session's choice of the system's window (given on a profile, given in fake mode, never given), against `ProfileTests`: the three caught.

The engine was first written to ask AVKit whether the device has picture in picture. Linked into the adapter suite's process, AVKit had the system open a connection to the person's contacts as the process started, before any test ran, and then ask for the system's ways to share: the process was refused, and nothing was read; the suite's runs before it opened none, and with AVKit taken out none did again. So the engine asks nothing of AVKit, and WebKit refuses the script's ask where the device has no picture in picture (§3.4). Such lines are not in a gate's log, whose test runner leaves out what is not a test's.

Its tests brought the run of the adapter suite on a Mac past what one of WebKit's network processes allows, and the suite's tests of cookies and storage failed: the suite runs in three processes since (001 §8).

Known, and left so (Apple's):

- **The system's own window** is seen only by hand on the iPad simulator (D8): that WebKit puts the film there at the script's ask and says so, that the larger of two films goes, and that it comes back. Not on a Mac (trial 3), nor with a web view that has just left its window, as a tab's does when it is left (step 2b's, by hand).
- **A film the page keeps from picture in picture once it plays** (`disablePictureInPicture` set then) is said to play until its player next says something of it, as it stops or its picture changes; the core may ask meanwhile, and nothing comes of it.
- **The stand-in holds its film** until it is asked back or its frame goes: a film the page takes out meanwhile is said to play no more, and to be there still.
- **A frame that is another page by now** is told by the way it last spoke, and does nothing, as it is not the frame that was named (as for 110 and 112): no test makes that race.

**Apple's window (step 2b).** Nineteen mutants of the window's model, its command bar's two commands and the row's mark, on the Mac, against `PictureModelTests` and `TabDoingTests`: all nineteen caught, at the first run. A film went on playing as its tab was left, in the UI suites on the Mac and on the iPhone simulator: the core's ask, made as the tab was left, found it playing, and the stand-in took it, and it was there still with another page loaded in front. Whether the system's own window takes a film then is the iPad's by-hand run (D8), as for 2a.

Known before it was built: the Mac's window can be seen only by hand, with the owner's word (trial 3); the iPhone simulator has no picture in picture, so an iPhone's is not seen at all until a device is tried; an iPad's was seen in its simulator and on no device; that the system's window goes on playing after the app is left, without the background mode, was seen for seconds only; Android's activity in picture in picture, with a page full screen, is to be tried with step 3.

## 9. Done checklist

- [ ] The trials (step 0), and this document changed by them: 1, 2 and 4 on 2026-12-12; 3, the Mac's, waits for the owner's word.
- [x] The core and the contract (step 1), 2026-12-13: contract 1.96, the core's nine tests and its mutants (§8); Apple's adapter answers the new host request with `host.unsupported` until step 2, and Android's for good, with a test on the JVM.
- [ ] Apple's systems (step 2). 2a, the adapter, 2026-12-13: the script's word of a film that plays and of one in picture in picture, in every frame; its ask, and the stand-in for the system's window, which the app gives the engine only started for real; an iPhone's film in the page (D7); `WebKitPictureInPictureTests` (11 on the Mac, 13 on the iPhone simulator, with the system's asked) and the session's choice; the mutants (§8); the adapter suite in three processes on a Mac (001 §8). 2b, the window, 2026-12-13: the command bar's two commands, from the core's word of the page's video; the row's mark (058); `/film-heard`; `PictureModelTests` (4), `TabDoingTests`' marks and `PictureInPictureTests` (2, on the Mac and the iPhone); the mutants (§8). The by-hand run on the iPad simulator (D8) is to come.
- [ ] Android (step 3).
- [ ] The words, in `Localization/strings.json`: `error.video.none` and `awake.why.picture` with step 1, the second said of the mark too; the commands', `picture_in_picture.command_enter` and `picture_in_picture.command_leave`, with step 2b. Android's, if step 3 has any, to come.
- [x] 000 §11.1: §6's choices.
- [ ] The gate over each step. Step 1: gate 149, on 2026-12-13, every stage on its first run: `lint`, `core` (1367, 9 of them new, and the strings tool's 34), `unit` (755 on the Mac), `build`, the Mac's UI suite (124), `ios` (721 on the iPhone simulator), the iPhone's UI suite (91), `android` (844 on the JVM, 1 of them new, and core-engine's 45, which Gradle answered from their run just before the commit, as nothing they are built from had changed since) and `android-device` (311 on the emulator). Step 2a: gate 150, on 2026-12-13, every stage on its first run: `lint`, `core` (1367, and the strings tool's 34, none of them changed), `unit` (767 on the Mac, 12 of them new, in the suite's three processes (001 §8), with no login set's store refused in the system's log and nothing asked of the person's contacts), `build`, the Mac's UI suite (124), `ios` (735 on the iPhone simulator, 14 of them new), the iPhone's UI suite (91), `android` (844 on the JVM and core-engine's 45, which Gradle answered from their run of the morning, as nothing they are built from had changed since: the test site's new pages are the device suite's only) and `android-device` (311 on the emulator). Step 2b: gate 151, on 2026-12-13: `lint`, `core` (1367, and the strings tool's 34, none of them changed), `unit` (771 on the Mac, 4 of them new, with no login set's store refused in the system's log and nothing asked of the person's contacts) and `build` on their first runs; then the Mac's UI suite failed two tests of its 126, whose count of the first window's tabs met a window of the system's AutoFill over a field of the app, not the app's; run alone they passed, and the gate was resumed from the Mac's UI suite on the same commit, every stage on its first run: the Mac's UI suite (126, 2 of them new), `ios` (739 on the iPhone simulator, 4 of them new), the iPhone's UI suite (93, 2 of them new), `android` (844 on the JVM, run again for Android's new words, and core-engine's 45, which Gradle answered from their run of the morning, as nothing they are built from had changed since) and `android-device` (311 on the emulator).
- [ ] 000's W7 paragraph and 001, as each step is built: step 1's with step 1, 2a's with 2a and 2b's with 2b.
