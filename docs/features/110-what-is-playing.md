# 110 — What is playing (W7)

| | |
|---|---|
| **Status** | **Step 1 of three built** (§5): the core and the contract (1.94). Android's and Apple's systems' to come; until then their adapters answer `WebViewSound` with `host.unsupported`, and their windows draw nothing of it. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "picture-in-picture and media controls". 000 §3 has "the engines' own picture-in-picture, with controls in the sidebar": this is the controls. Picture in picture is the next document's |
| **Builds on** | [052](052-what-keeps-a-tab-awake.md): the adapter's script in every page and every frame, which hears that a player of the page plays something that can be heard. [043](043-the-sidebar.md): the sidebar. [024](024-several-spaces.md): a window's Spaces. [048](048-the-command-bar.md): the command bar |
| **Last updated** | 2026-12-09 |

## 1. User story

A song is playing in a tab I cannot see: another Space, or far down the sidebar. At the sidebar's foot a row says which tab it is. I press its pause button and the song stops where it was, without my going to the tab; I press play and it goes on. I press the row's name and the tab is in front, in its Space. A film I started later in another tab takes the row; when everything has stopped by itself, the row is gone.

## 2. What is in it, and what is not

In it:

- **What is playing, for each window:** the tab of the window whose sound began last, in any of its Spaces, and whether the person has paused it from the window.
- **Pause and Play** from the window, for that tab, without going to it. Play starts again what Pause stopped, and nothing else.
- **Going to the tab:** its Space shown, the tab in front.
- **The command bar's Pause Playback and Resume Playback**, for the same tab.

Not in it:

- **Picture in picture**, the next document's.
- **What a page says of what it plays** (the Media Session interface: a song's name, its artist, a picture, the next and the last): the row names the tab, as the tab names itself.
- **The system's own controls** (the Mac's and the iPhone's Now Playing, Android's notification for what plays): what an engine does there by itself is left as it is.
- **Muting a tab.** No engine WebTiger uses lets an app turn a page's sound off without the page seeing it (WebKit's way is not public, and the System WebView has none); turning its players off from the page's inside would change what the page shows (D6).
- **Sound that no player of the page makes** (the Web Audio interface alone): the adapter's script does not hear it (052 §8), so no row is shown for it.
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What is playing

The core already knows, of each tab, whether its page plays something that can be heard (052). It now keeps two things more of a tab, and forgets both when the page commits another page, when its renderer goes, and when the tab sleeps or closes:

- **When its sound began:** a count the core keeps, taken each time a page's sound goes from nothing to something.
- **What the person asked:** that they paused it from a window, or that they asked it to play again and its page has not yet said what became of that.

A window's **playing** is the tab of that window (in any of its Spaces, in a split or not) that plays, was paused by the person, or was asked to play again, and whose sound began last. It is said with the window: the tab as a strip shows it (its name, its site, its icon), its Space, and whether it is paused. A Quick window says none: it is for one link. A private window's tabs are its own, as everything of it is.

Paused in the page itself, by its own controls or its own script, a tab plays nothing, and the row goes (D2): only a pause from the window keeps it.

### 3.2 Pause and Play

**Pause** (`PauseSound`, for a tab): the core marks the tab paused, says so in its window at once, and asks the shell's engine to pause what the page plays (`WebViewSound`). The adapter's script, in each frame that plays something that can be heard, pauses those players, and keeps them in mind. The page then says it plays nothing; the row stays, paused. A tab paused already is answered with Ack, and nothing more is asked; one asked to play again, whose page has not yet said, is paused as one that plays. Refused where the tab plays nothing and was not paused (`sound.none`), and where it is asleep.

**Play** (`PlaySound`): the core marks the tab asked to play, and asks the engine; the script plays again the players it paused, where they are still in the page. When the page next says what it does, the ask is answered: playing, the row shows it so; playing nothing (a player that is gone, or that the engine would not start again), the row goes. Refused where the tab was not paused from the window (`sound.none`).

The core waits for that word, so the adapter owes it: each frame told to play says what it then plays once its players have started or would not, and the adapter passes it on even where it is what it said before. Where no frame was paused, the adapter says what the page does at once; where a frame told to play says nothing (it went meanwhile), it says what the page does after two seconds.

**An engine that does not** (an adapter that has no way to yet says `host.unsupported`; a web view that is gone, `webview.unknown`): what the person asked is taken back, unless the page has said something of its sound meanwhile, and the request is answered with the engine's refusal. No window says a tab is paused whose page was not.

The page sees its players paused and played, as by their own controls. Nothing of what plays is read: the script says yes or no, as it does for 052.

### 3.3 Going to the tab

The row's name sends `SwitchSpace` for the tab's Space (answered with Ack where the window shows it already) and then `ActivateTab`: both are there already, and the order is the shell's only part.

### 3.4 Where it is drawn

- **A Mac and an iPad with the sidebar, and Android's wide window with one:** a row at the sidebar's foot, above its buttons: the tab's icon, its name on one line, and a button that pauses or plays (D4).
- **The strip along the top, and a phone:** the command bar's two commands only, until the owner says otherwise (D4).

### 3.5 The commands

**Pause Playback** is offered while the window's playing tab plays; **Resume Playback** while it is paused. Each acts on the window's playing tab, wherever it is.

### 3.6 Words

`playing.pause` ("Pause"), `playing.play` ("Play"), `playing.go` (the row's name read aloud: "Go to the tab that is playing"), `playing.command_pause` ("Pause Playback"), `playing.command_resume` ("Resume Playback"), and the catalogue's names for the row's states; an error's words for `sound.none` ("Nothing is playing in that tab.").

## 4. The contract

Contract 1.94 adds:

- **`WindowSnapshot.playing`** (`PlayingView`): the tab as a strip shows it (`TabSummary`: its name, its site and its icon, drawn as its row draws them), its Space, and whether it is paused. Absent where nothing plays.
- **`PauseSound { tab_id }`** and **`PlaySound { tab_id }`**: answered with Ack, `tab.unknown`, or `sound.none`.
- **The host request `WebViewSound { web_view_id, pause }`:** pause (true) or play again (false) what the page's players play. Answered with Ack (also where nothing played), or `webview.unknown`.

## 5. In what order

1. **The core and the contract:** §3.1, §3.2, tested headless through `FakeShell`, whose scripted engine answers `WebViewSound` and is told what a page plays as before.
2. **Android:** the script's pause and play in every frame, through the frame's own way back (the System WebView hands the adapter one for each frame that speaks); the row in the wide window's sidebar; the commands; tests on the JVM, the device suite, the window's suite.
3. **Apple's systems:** the script's pause and play in every frame, called in the adapter's own world; the row in the sidebar; the commands; the model's tests, the adapter suite on the Mac and the iPhone simulator, pictures, the Mac's UI suite.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | Whose tabs | The window's own, in any of its Spaces: the one whose sound began last | Every tab that plays, each in a row; the whole app's, in every window |
| D2 | A pause in the page itself | The row goes: only a pause from the window keeps it, until Play, another of the window's tabs beginning to play, the page going on, or the tab sleeping or closing | A row for any player paused after it played (the page's own pauses too, which pages make by themselves) |
| D3 | The row's name | Goes to the tab, its Space shown | Nothing; a menu |
| D4 | Where | The sidebar's foot (a Mac, an iPad, Android's wide window); elsewhere the command bar only | A button at the strip's end; a row in a phone's switcher |
| D5 | A paused tab and sleep | It may sleep as any tab that plays nothing; asleep, its row goes | Kept awake while paused from the window |
| D6 | Muting | Not offered | Turning the page's players off from inside the page, which the page sees |

## 7. Tests

- **The core** (through `FakeShell`): nothing is playing until a page says so; the tab whose sound began last is the window's, in another Space too, and never another window's; Pause marks it paused at once and asks its engine, and the row stays when the page then says it plays nothing; a paused tab gives way to one that begins after it, and is the window's again when that one stops; Play asks the engine and the row shows it playing until the page says otherwise; a pause in the page itself takes the row away; a commit, a renderer gone, a tab asleep or closed forget it; refusals change nothing and ask nothing; what an engine does not do is taken back, and what the page said meanwhile stands; a private window's own; a Quick window none.
- **The adapters** (Android's device suite, Apple's adapter suite on the Mac and the iPhone simulator), against the test site: a page that plays silence again and again is paused by `WebViewSound` and says it plays nothing, and plays again; the same in a frame of the page; a player taken out of the page is not played again.
- **The window's model, on Apple's systems and on Android** (against a scripted core): the row as the core says; its button and the commands send what §3.2 says; its name sends what §3.3 says.
- **Pictures:** the row, playing and paused, in the sidebar.
- **The UI suites, in fake mode:** a Mac's window with the test site's page that plays: the row appears, Pause pauses the page (its own title says so), Play plays it again, and the name brings the tab in front from another Space.

## 8. What is not verified

- **A sound that is heard.** What the suites play is silence (052 §8).
- **A frame of another site** under an engine's site isolation, unless the test site can be given one.
- **Players a page makes and never puts in the document**, which the script cannot hear (052 §8).

## 9. Done checklist

- [x] The core and the contract (step 1): `PauseSound`, `PlaySound`, the host request `WebViewSound` and `WindowSnapshot.playing`, contract 1.94; the scripted engine answers `WebViewSound` and keeps what it was asked; nine tests through `FakeShell` (`wt-app/tests/playing.rs`), §7's first point; 40 mutants of the model, the requests and the host's answer, every one caught. The adapters of Apple's systems and of Android say `host.unsupported` until steps 2 and 3.
- [ ] Android (step 2).
- [ ] Apple's systems (step 3).
- [ ] The words, in `Localization/strings.json`: `error.sound.none` with step 1; the row's and the commands' with the shells'.
- [x] 000 §11.1: §6's choices.
- [ ] The gate over each step. Step 1: gate 143, on 2026-12-09, every stage on its first run: `lint`, `core` (1352, 9 of them new, and the strings tool's 34; with the fast path's tests under change made to wait for their threads, after one of them failed once in a run of the core's tests before the commit), `unit` (726 on the Mac), `build`, the Mac's UI suite (121), `ios` (690 on the iPhone simulator), the iPhone's UI suite (89), `android` (820 and 45 on the JVM, run, as the contract they are built from had changed) and `android-device` (296 on the emulator).
- [ ] 000's W7 paragraph and 001, as each step is built.
