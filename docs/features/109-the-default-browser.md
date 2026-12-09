# 109 — The default browser (W7)

| | |
|---|---|
| **Status** | **Built (steps 1 to 3, contract 1.93):** what the shell says of the system, the first run's question asked once and the command offered, the answer kept; on Android, the system's browser role read, and asked for by the system's own question from the first run's question and by its settings of default apps from the command; on a Mac, the app that opens an address of the web read by its bundle identifier, and the system's own dialog asked for from either; an iPhone and an iPad say that their system lets WebTiger neither be the default nor ask (§3.7). The Mac's dialog has not been seen (§8). The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "default-browser flows". It is also the first run's fourth choice (000 §6.3): "make WebTiger the default browser" |
| **Builds on** | [031](031-links-from-other-apps.md): WebTiger answers the system's request to show an address of the web, and so is among the browsers the system knows. [020](020-search-engine.md): the first run's question of where searches go, and how a first-run question is kept. [048](048-the-command-bar.md): the command bar's commands. [101](101-the-quick-window.md): a window that is for one link |
| **Last updated** | 2026-12-09 |

## 1. User story

The first time I open WebTiger, once I have said where my searches go, it asks whether it should be the browser that links open in. I press Make Default, and my Mac asks me in its own words whether to use WebTiger or keep the browser I had; on my Android phone the system asks me the same in its own. Or I press Not Now, and WebTiger does not ask again. If I change my mind, "default" typed in the field at the top offers Make WebTiger the Default Browser, for as long as it is not.

## 2. What is in it, and what is not

In it:

- **What the system says**, read by the shell, which alone can: whether WebTiger is the browser that links of the web open in, said to the core as the app starts and each time it comes to the front.
- **The first run's question**, once, after the question of where searches go: Make Default or Not Now. Either answer is kept.
- **The command bar's Make WebTiger the Default Browser**, at any time after, for as long as WebTiger is not the default.
- **The system's own way of asking**, on a Mac and on Android. The system asks the person; WebTiger never changes the system's choice itself, and could not.

Not in it:

- **The iPhone and the iPad.** There only an app that Apple has granted its browser entitlement (000 §13.5) can be the browser, and none is granted yet. Their shell says that the system lets it neither be the browser nor ask, and so nothing is asked or offered there (§3.7).
- **Asking again** after Not Now, at a later start or after some weeks (D2).
- **Opening saved pages** (`.html` files) as a browser does: WebTiger opens no local files yet ([031](031-links-from-other-apps.md) §2).
- **A setting that says whether WebTiger is the default:** there is no settings page yet ([048](048-the-command-bar.md) §2).
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What the system says

The shell asks its system and tells the core one of three things (`SayDefaultBrowser`):

- **The default:** links of the web open in WebTiger.
- **Not the default:** they open in another app, or the system asks each time, and the system lets WebTiger ask to be the default.
- **Unavailable:** the system lets WebTiger neither be the default nor ask (an iPhone without the entitlement; an Android device whose system has no browser role).

It is said as the app starts, and again each time the app comes to the front: what the system says may have changed in the meantime, in the system's own settings or by another browser's question. It is said again when the system's question closes. Until a shell has said anything, the core takes it as unavailable: nothing is asked or offered. It is not kept: it is the system's, and is read again at each start.

### 3.2 The core: whether to ask, and whether to offer

**The question is asked** (the window's snapshot says `ask`) when all three hold:

- nobody has answered it yet (the answer is kept in the store);
- where searches go has been chosen or kept ([020](020-search-engine.md)): the first run's questions come one at a time, and that one first;
- the shell has said that WebTiger is not the default, and may ask.

Fake mode takes the question as answered, as it takes the search engine as chosen, unless a suite asks for a first run (020's `first_run`).

**The command is offered** (`offer`) when the shell has said that WebTiger is not the default, and may ask, whatever the question's answer was.

Both are said in the snapshot of every window that shows a Space, and of a private window. Every window is told again when either changes. A Quick window has neither: it is for one link, and the question waits for a window of the app's own.

**Make Default** (`MakeDefaultBrowser`): the person asks, by the question or by the command. From then the question is answered, and that is kept; the core answers Ack, and the shell asks the system its own way. It is refused, and nothing changes, where the shell has said that WebTiger is the default (`default_browser.already`), or that the system does not let it ask, or has said nothing yet (`default_browser.unavailable`). The core does not wait for the system, and is not told what the person said to it: the shell says what the system says afterwards, as at any other time.

**Not Now** (`DeclineDefaultBrowser`): the question is answered, and that is kept. Nothing else changes, and the command is still offered.

A store that refuses keeps nothing: the answer holds for this run, and the question is asked again at the next start, as for the search engine (020).

### 3.3 The question

Over the window, as the question of where searches go is (020 §6), when the core says to ask. It has a heading, "Make WebTiger your default browser?", a sentence that says what it means and that the system asks too, and two buttons, Make Default and Not Now. Closed any other way (a swipe, Escape, Back), it is Not Now, as closing the search question keeps the default (020 D3).

### 3.4 The command

"Make WebTiger the Default Browser", in the command bar ([048](048-the-command-bar.md)), is a command of the window. The shell sends it with the commands that can be done now while the core says to offer it, and the core's matching does the rest. Chosen, it is Make Default.

### 3.5 A Mac

- **Read:** the app that opens an `https` address (`NSWorkspace.urlForApplication(toOpen:)`), by its bundle identifier. This app's, from any build of it, is the default; another's, or none, is not. A Mac always lets an app ask.
- **Said** when the app's session starts, and each time the app becomes active (`NSApplication.didBecomeActiveNotification`), which it does when the system's question closes.
- **Asked:** `NSWorkspace.setDefaultApplication(at:toOpenURLsWithScheme:)`, for `http`, with the app's own bundle. The system asks the person in a dialog of its own before it changes anything ("Some URL schemes require user consent before you can change their handlers", in AppKit's header). Once the person has said yes, `https` is asked for as well, where the system did not change it with `http`; a refusal asks nothing more. What the system then says is said, as the app becomes active again and once the system has answered.

### 3.6 Android

- **Read:** the system's browser role (`RoleManager`): held by WebTiger (`isRoleHeld(ROLE_BROWSER)`) is the default; available and not held is not the default; not available (`isRoleAvailable`) is unavailable.
- **Said** when the window starts, and each time it resumes, which it does when the system's question or its settings close.
- **Asked,** from the first run's question: the system's own question for the role (`createRequestRoleIntent(ROLE_BROWSER)`), started from the window. From the command: the system's settings for default apps (`Settings.ACTION_MANAGE_DEFAULT_APPS_SETTINGS`), where the person picks a browser (D4). Android stops asking for a role once a person has refused it and asked it not to ask again; a command that then did nothing the person could see would be worse than the system's settings.

### 3.7 The iPhone and the iPad

The shell says unavailable, always, until Apple grants the browser entitlement: nothing is asked or offered. What it would do then is a later step. It would read `UIApplication.isDefault(.webBrowser)` (iOS 18.2), which the system answers only now and then ("The system reserves the right to aggressively rate-limit its response", in UIKit's header). It would open the system's settings for default apps (`UIApplication.openDefaultApplicationsSettingsURLString`), where the person picks.

### 3.8 Fake mode

No test may put a dialog of the system's on the screen or start another app. And a suite's run must not depend on which browser the machine has. So **fake mode never reads the system, and never asks it.** A stand-in of the shell's says that WebTiger is the default browser, unless a suite says otherwise (`WEBTIGER_FAKE_DEFAULT_BROWSER=no`; on Android `--es webtiger.fake.default_browser no`). Asked, by either way, the stand-in answers yes at once: the state said becomes the default, and nothing of the system's is shown. An iPhone and an iPad say unavailable in fake mode as for real: their shell reads nothing of the system's to begin with (§3.7).

**A profile** (`WEBTIGER_PROFILE`) is the app itself on data of its own: for a test that must outlive a quit, and for running the app without touching one's own data. The system's choice of browser is the person's own, so a run on a profile has the same stand-in as fake mode, and neither reads the system nor asks it. The Mac's UI suite found this: in gate 142's first run, the four tests that start the app on a fresh profile met this question as a sheet, after the one of where searches go (the copy of the app a suite runs is not the Mac's browser), and could not type where they meant to.

### 3.9 Words

The question's heading, its sentence and its two buttons, and the command, in `Localization/strings.json`. The two refusals have no words: they are never shown, as a shell offers only what the core says it may.

## 4. The contract

Contract 1.93, adding only:

| What | Kind | What it carries |
|---|---|---|
| `SayDefaultBrowser` | Request | `state`, a `DefaultBrowserState`: what the system says. Answered with Ack |
| `MakeDefaultBrowser` | Request | Nothing. Answered with Ack, after which the shell asks the system; or refused with `default_browser.already` or `default_browser.unavailable` |
| `DeclineDefaultBrowser` | Request | Nothing. Answered with Ack |
| `DefaultBrowserState` | Enum | Not said (taken as unavailable); the default; not the default; unavailable. A value the core does not know is taken as unavailable |
| `WindowSnapshot.default_browser` | Field | A `DefaultBrowserView`: `ask`, the first run's question to be shown over the window now, and `offer`, the command to be offered. Absent where there is nothing to ask or offer, and in a Quick window's |

## 5. In what order

1. **The core and the contract:** §3.1 and §3.2, tested headless through `FakeShell`.
2. **Android:** what the system says, the question, the command, and the system's two ways of asking; the window's tests on the JVM, the device suite, and the system's own question seen by hand on the emulator.
3. **Apple's systems:** on a Mac, what the system says, the question, the command and the system's dialog; on the iPhone and the iPad, unavailable; the model's tests and the Mac's UI suite.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | When to ask | Once, at the first run, after the search question, where WebTiger is not the default and may ask: 000 §6.3's fourth choice | At every start until it is the default; never, and leave it to the system's settings |
| D2 | After Not Now | Never asked again by the app; the command stays, for the person to find | Asked again after some weeks, or at some later start |
| D3 | The question closed any other way | Not Now: the system's browser is left as it is unless the person presses Make Default | Make Default as the question's marked default |
| D4 | Android's way from the command | The system's settings for default apps, which always let the person choose | The role's question again, which Android may refuse without showing anything |
| D5 | Fake mode's stand-in | Says WebTiger is the default unless a suite says otherwise, and answers yes when asked | Not the default unless a suite says, which every suite of a first run would then have to answer |

## 7. Tests

- **The core** (through `FakeShell`): nothing asked or offered until the shell has said; asked at a first run only once the search question is answered, and only where WebTiger is not the default; offered whatever the answer; neither where the system does not let it ask, nor for a state the core does not know; Make Default and Not Now each answer the question for good, kept when the app starts again; Make Default refused where WebTiger is the default and where it may not ask, changing nothing; every window told when the question or the command changes, and a Quick window told of neither; fake mode takes the question as answered unless it is a first run; a store that refuses keeps the answer for the run.
- **The window's model, on Apple's systems and on Android** (against a scripted core): the question shown where the core says, and each button and every other way of closing it sends what §3.2 says; the command sent with the commands that can be done now only while the core says to offer it; Make Default asks the system only after the core's Ack, by the question's way or the command's (on Android, the two differ); what the system says is said at the start and each time the app comes to the front; the stand-in answers yes when asked.
- **The UI suites, in fake mode:** on a Mac, a first run with the stand-in saying that WebTiger is not the default: the search question, then this one; Make Default closes it, and the command is not offered once the stand-in has said yes. Escape closes it as Not Now does, and the command is offered; chosen, it is offered no more. Whether the command is offered is read from the rows the command bar offers for "the", which have Tabs at the Side whatever else they have. On Android, on a device, the command and the stand-in's yes, since the device suite's core is shared and cannot be at a first run.
- **By hand, on Android's emulator:** the system's own question for the role at the app's first real run, and the system's settings from the command; the emulator's browser put back as it was afterwards.
- **The words:** the question's and the command's, in `Localization/strings.json`.

## 8. What is not verified

- **The Mac's dialog.** Seeing it means changing the browser of the Mac it runs on, or saying no to the system: never in a test, and not on a person's own Mac without their word. Whether a Mac changes `https` with `http`, and whether it asks once or twice, has not been seen; nor when the system answers the app (as the person answers, or at once), nor whether the app becomes active again as the dialog closes. Each is covered either way: what the system says is said both once it has answered and as the app becomes active.
- **The Mac's reading on a Mac whose default is WebTiger:** the comparison of bundle identifiers is tested on what the system would answer; the system's own answer is never read in a test, as fake mode never reads it.
- **The iPhone and the iPad:** not built (§3.7).
- **What a device maker's Android does** with the browser role beyond what the emulator shows.
- **Android's question once refused for good.** Android stops showing its question for a role once a person has refused it and asked it not to ask again (D4): not seen, as the emulator's question has no such choice the first time it is asked.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core and the contract (step 1): contract 1.93; `default_browser.rs` in `wt-app`, 8 tests through `FakeShell`; 21 mutants of the rule, its wiring and the search choice's telling of the windows, each caught by the test meant for it.
- [x] Android (step 2): the system's browser role read (`RoleManager`) and asked for, by the system's own question from the first run's question and by its settings of default apps from the command (D4); said as the window starts and each time it resumes; the question over the window after the one of where searches go, and the command after Link Rules; fake mode's stand-in, and its launch's word (`webtiger.fake.default_browser`). Tests: 14 on the JVM (11 of the model, the session, the system's role through Robolectric's and the stand-in; 3 of the question drawn in a window), the launch's word in the launch options' test, and the catalogue's two pictures of the question; the device test, three runs alone, with a second launch that says again for itself; 33 mutants on the JVM and 2 of the window on the emulator, each caught by the test meant for it. Seen by hand on the emulator (Android 16, Chrome the default): at the app's first real run, the question after the one of where searches go; Make Default brought up the system's own question for the role, which Cancel left as it was and "Set as default" answered by making WebTiger the browser; the command opened the system's Default apps, where picking WebTiger made it the browser; once it was, the command was offered no more. Chrome was put back as the browser afterwards.
- [x] Apple's systems (step 3): on a Mac, the app the system opens an address of the web with, read by its bundle identifier, said as the session starts and each time the app becomes active, and the system's own dialog asked for, for `http` and, once the person has said yes, for `https` where that did not change with it; on an iPhone and an iPad, unavailable, in fake mode as for real; the question as a sheet over the window after the one of where searches go, with Escape as Not Now, and the command after Link Rules; fake mode's stand-in and its word (`WEBTIGER_FAKE_DEFAULT_BROWSER`). Tests: 10 of the model, the session, the stand-in and the Mac's reading, on the Mac and on the iPhone simulator, and the catalogue's picture of the question on the Mac; the Mac's UI suite, 2, three runs alone; mutants: 33 of the model, the session, the stand-in and the Mac's reading, every one caught (the stand-in's default value only once the tests were built again whole: a default value is compiled into each place that leaves it out, and a build of the changed file alone kept the old one), and 4 that only the Mac's UI suite sees, 3 of them caught; the fourth, Not Now without Escape as its key, changes nothing, as a sheet of the Mac's takes Escape by itself and its binding says Not Now as it is put away. The Mac's own dialog is not seen (§8).
- [x] The gate over each step. Steps 1 and 2: gate 141, on 2026-12-08, every stage on its first run: `lint`, `core` (1343, 8 of them new, and the strings tool's 34), `unit` (715 on the Mac), `build`, the Mac's UI suite (119), `ios` (680 on the iPhone simulator), the iPhone's UI suite (89), `android` (820 and 45 on the JVM, 14 of them new; both as Gradle's cache had them from runs before the commit over the same inputs) and `android-device` (296 on the emulator, 1 new). Step 3: gate 142, on 2026-12-08, over its commit: `lint`, `core` (1343, and the strings tool's 34), `unit` (726 on the Mac, 11 of them new) and `build` on their first runs; then the Mac's UI suite failed, as its four tests that start the app on a fresh profile met this question as a sheet (§3.8), which the commit after it keeps from a profile. Gate 142b, over that commit, on 2026-12-08 and 09, every stage on its first run but `core`, whose sources it did not touch: `lint`, `unit` (726 on the Mac), `build`, the Mac's UI suite (121, 2 of them new), `ios` (690 on the iPhone simulator, 10 of them new), the iPhone's UI suite (89), `android` (820 and 45 on the JVM, as Gradle had them from runs before the commits over the same inputs) and `android-device` (296 on the emulator).
- [x] 000's W7 paragraph and 001, as each step is built.
