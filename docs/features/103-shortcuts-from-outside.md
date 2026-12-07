# 103 — Shortcuts: a Space, a new tab, a private window and an address, asked for from outside the app (W7)

| | |
|---|---|
| **Status** | **Step 1 is built: Android's launcher shortcuts, on the recommendations of §6, which are provisional.** Of Apple's (step 2), the session's asks are built (part a): the order of the windows, the window opened for an ask on a Mac, and fake mode's asks. The intents (part b) are not. |
| **Phase** | W7 of [000](000-master-plan.md) §9: "Shortcuts and App Intents, jump lists, Android shortcuts" |
| **Builds on** | [024](024-several-spaces.md): a window shows a Space (`SwitchSpace`). [031](031-links-from-other-apps.md): an address from another app (`OpenAddress`), and the window that takes it. [037](037-private-windows.md): private windows. [087](087-link-rules.md): link rules. [101](101-the-quick-window.md): the Quick window. [088](088-deleting-a-space.md): a Space deleted, and its number never another's |
| **Last updated** | 2026-12-07 |

## 1. User story

I touch and hold WebTiger's icon on my phone: "New Tab", "New Private Window", "Work" and "Reading" are there, and "Work" opens WebTiger showing my Work Space. On my Mac, a shortcut I made in the Shortcuts app opens an address in WebTiger, as a link pressed in another app would, and Spotlight offers "Open Space" and asks me which. On my iPhone I say "Open Work in WebTiger".

## 2. What is in it, and what is not

**In it:**

- **Four things the system can ask of WebTiger**, on Apple's systems and Android alike where the system has a way to ask: show a Space; open a new tab; open a private window; open an address.
- **Apple's systems:** the four as actions (App Intents) in the Shortcuts app, and in Spotlight, which on a Mac runs them since macOS 26. On the iPhone and the iPad, App Shortcuts too, which Siri, Spotlight and the Action button offer without the person making anything: "New tab in WebTiger", "Open ‹a Space› in WebTiger". The Mac has no App Shortcuts: Apple's guidelines say macOS does not support them, though it runs an app's intents.
- **Android:** the launcher's shortcuts, those shown when WebTiger's icon is touched and held: "New Tab", "New Private Window", and two Spaces.

**Not in it:**

- **Windows' jump lists:** the Windows shell is not written.
- **Android's static shortcuts,** those an app declares in its manifest: the system starts each with its task cleared, which closes every page that is open (§3.3).
- **Pinning a shortcut from inside WebTiger** (Android's `requestPinShortcut`): the launcher asks the person in a dialog of its own. A person can still pin one by dragging it from the list.
- **Sites as shortcuts, and a Space's own colour and icon drawn as its shortcut's:** later, once the plain ones are in use.
- **Spotlight's index of Sites:** "Spotlight for Sites" is a feature of its own in W7.
- **An address scheme of WebTiger's own** (`webtiger://…`): any page and any app could open one.
- **Google Assistant's App Actions** (capabilities in Android's `shortcuts.xml`): a manifest's shortcuts file is static, as above.

## 3. The design

### 3.1 What each asks of the core

No request is new. The system is one more way of asking for what a person can ask for already, and each thing is asked as the window's own command asks it:

| Asked for | The request | Where it is refused |
|---|---|---|
| Show a Space | `SwitchSpace` (024) for the window of §3.2 | `space.unknown`: the Space is gone. Nothing changes, and the system is told so in words, those the app has already for a Space that is gone: "That Space isn’t there any more." |
| A new tab | `OpenTab` in that window, in front, as ⌘T or the strip's button | |
| A private window | `OpenWindow` with `private_window` (037) | |
| An address | `OpenAddress` (031), as a link pressed in another app: only an address of the web opens; a link rule sends it to its Space (087); on a Mac, where no rule does, it opens in a Quick window (101) | `address.not_web`: nothing opens, and the system is told so in words |

### 3.2 Which window

The window that takes a link pressed in another app (031) takes what a shortcut asks for, by the same rule: one rule for everything that comes from outside.

- **On a Mac:** the browser window in front, or else the one that was in front last, that is neither private nor a Quick window. Where none is open, a new window, as the Dock's icon opens one.
- **On an iPhone and an iPad:** the window in front.
- **On Android:** the one window. Where a private window is what it shows, the first window is shown again, and the private one stays open behind it, as for a link (037). The shortcut for a private window shows one, as the list of Spaces does; where the app was not running, the first window opens behind it, as it is there when a private window is opened from it.

A private window is never asked to show a Space (the core refuses it, `window.private`) and is never given a tab from outside.

**On Apple's systems the app keeps the order of its windows itself.** The system can hand an intent to a window of the app's choosing on the iPhone and the iPad (`TargetContentProvidingIntent`), but not on a Mac: the SDK marks it unavailable there, and SwiftUI on a Mac hands a window only what comes as an address. So one rule serves the three: the session keeps the order in which the windows came in front, each saying so as SwiftUI says it appears active (`appearsActive`), and an ask is made of the first of them that is open.

- **On a Mac** the order is of the browser windows that are neither private nor Quick windows. The window asked is brought forward. A private window is opened as New Private Window opens one.
- **On the iPhone and the iPad** it is of the system's windows (scenes), each of which shows the window the app opened with or, in its place, a private one (037). An ask that is not for a private window shows the window the app opened with again, and the private one stays open behind it; an ask for a private window shows that window's, or opens one where there is none, as the list of Spaces does.
- **With no browser window open, on a Mac** (the app runs with none, or with private or Quick windows only): the ask waits, and the app opens a browser window, as New Window opens one, whose ask it then is. The window is opened by the app's own scene, which is there with no window open (SwiftUI's `openWindow`, as the app has it). A probe in the app (2026-12-07) found that it opens a window with none open, and that, without it, none opens of itself; a window's own `openWindow`, kept after that window closed, opened one too, but there is none before a first window opens. Where the app was started by the ask, the windows the system puts back come first: the ask waits a moment for them, as the first window waits for them (096), before a window is opened for it.
- **Before the window is open** (the core has not made its window yet), the ask waits for it, as an address from another app waits (031).

### 3.3 Android: the launcher's shortcuts

- **Dynamic shortcuts only,** set by the app as it comes in front and whenever the list of Spaces changes: "New Tab" (rank 0), "New Private Window" (1), and, where there are two Spaces or more, the first two in the person's order (2 and 3). Launchers show four; there is no point in more. With one Space there is no Space to choose, and none is offered.
- **Their words are the app's own,** from `Localization/strings.json`: "New Tab"; "New Private Window", and "Private Window" where a launcher has room for about ten letters only, as under a shortcut pinned to the home screen.
- **A Space's shortcut is labelled with its name,** or "Home" for the Space the app made itself, until the person names it ([024](024-several-spaces.md)).
- **No drawings of their own** while the app has none (its icon waits for the brand, [003](003-android-shell.md) A10): the launcher draws its default for each, as it does for the app. Drawings, and a Space's own colour and icon on its shortcut, are later.
- **Each shortcut's intent names an activity other apps cannot start:** an alias of the window's activity, not exported, with an action of WebTiger's own for each of the three (`…SHORTCUT_NEW_TAB`, `…SHORTCUT_NEW_PRIVATE_WINDOW`, `…SHORTCUT_SHOW_SPACE`, the last with the Space's number). The launcher starts it on WebTiger's behalf, which a shortcut may do: Android's documentation says a shortcut's intent may start whatever the app itself may start, an activity that is not exported included. Another app cannot, so no other app can switch WebTiger's Space or open its private windows. The window's activity is `singleTask` already: it hears each in `onNewIntent`, or at its start.
- **A Space that is gone:** its dynamic shortcut goes with the list. One the person pinned stays on their home screen, and is disabled, with the app's words for a Space that is gone, which the launcher shows when it is touched. A shortcut of a Space that is gone that is used all the same (one the launcher kept) opens the list of Spaces, saying so, for another to be chosen.
- **Static shortcuts are not used.** The system starts a manifest's shortcut with `FLAG_ACTIVITY_NEW_TASK | FLAG_ACTIVITY_CLEAR_TASK`, which, Android's documentation says, ends every activity of the app that is there: in a browser, every page that is open.
- **The system's limits:** setting shortcuts while the app is not in front is rate-limited (on AOSP's defaults, ten times a day). WebTiger sets them only while it is in front, which is when a person changes their Spaces.

### 3.4 Apple's systems: App Intents

- **Four intents:** "Open Space" (its parameter a Space), "New Tab", "New Private Window", and "Open Address" (its parameter an address). Each brings the app forward (`supportedModes`, macOS and iOS 26; the apps need 26 already) and asks what §3.1 says, of the window §3.2 says.
- **A Space is an entity** whose identifier is its number in the core, whose title is its name ("Home" where it has none), and whose query lists the Spaces in the person's order (Spaces are few: the whole list is the suggestion).
- **App Shortcuts, on the iPhone and the iPad:** "New tab in WebTiger"; "Open ‹a Space› in WebTiger", and "Open a Space in WebTiger" without one; "New private window in WebTiger". The app tells the system when its Spaces change, as App Intents asks (`updateAppShortcutParameters`), so that the phrases name the Spaces there are.
- **Where they are written:** in the package, with the shell, as an App Intents package that each app includes, which Apple's session for Xcode 26 says a Swift package can now hold. The intents do no more than ask the window's model, and their model's part is tested with the rest of the package (§7). Should the system not find intents in a package (§8), the intents move to the apps, unchanged, and still only ask the model.
- **The running app is reached** through App Intents' dependency manager: the app hands it the session as it starts. An intent asks the session, with one of the four, and the session finds the window (§3.2), asks the core and answers with what the core answered: done, or the code of its refusal, which the intent says in the app's words; or, where no window came for the ask within fifteen seconds, that it failed, and the core is asked nothing. A test asks the session the same way.
- **The Spaces an intent offers** are those the core lists (`QuerySpaces`), which needs no window.
- **Fake mode's asks.** `WEBTIGER_FAKE_ASK="<ask> <ask> …"`, with `WEBTIGER_FAKE_ASK_EVERY=<seconds>`, has the session make those asks so many seconds apart, as the intents make them (`new-tab`, `private-window`, `space:<number>`, `address:<address>`): for a UI suite that must see what the window does for each, which no test can have the system do. Like fake mode's other knobs, it is read in fake mode only.
- **The words** are in `Localization/strings.json`, as every word is. App Intents wants an intent's title as a constant: the title is a fixed key of the String Catalog, which the generator writes.

### 3.5 The core: nothing new

A shortcut keeps a Space's number for as long as the person keeps the shortcut, which can be years, and must never come to show a Space the person did not choose. The core promises that already: a Space's number is never another's, those of Spaces that were deleted among them ([088](088-deleting-a-space.md) D8, which the store keeps by remembering the largest number a Space has had), and a window is never shown a Space that went (`space.unknown`). Both are tested there.

## 4. The contract

Nothing is added. What a shortcut relies on is 088's: a Space's number is never another's.

## 5. In what order

1. **Android:** the launcher's shortcuts, and the window hearing them.
2. **Apple's systems,** in three parts: (a) the session's asks, the order of the windows, and fake mode's asks, with the UI suites on the Mac and the iPhone; (b) the four intents, the Space as an entity, and on the iPhone and the iPad the App Shortcuts; (c) by hand, in the iPhone simulator's Shortcuts app, and on a Mac the intents as the built app declares them.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Four things: show a Space, a new tab, a private window, an address | What a person does first, from outside a browser; each is a request the core has | Sites; a search; the history; the downloads |
| D2 | Android: dynamic shortcuts, "New Tab", "New Private Window" and the first two Spaces in the person's order | Static ones close every page; launchers show four; the person's own order is the one they chose | Static ones through a trampoline activity; the Spaces most used; three Spaces and no private window |
| D3 | Android: the shortcuts' intents name an alias of the window's activity that other apps cannot start | Otherwise any app could switch the Space or open private windows | The window's own activity, which is exported, as a browser's must be |
| D4 | Apple: the intents in the package, as an App Intents package the apps include | The shell is in the package, and its tests with it | In the apps, where the system has found intents since App Intents began |
| D5 | The window: the one that takes a link from another app (031) | One rule for whatever comes from outside | A new window each time; the first window |
| D6 | A Space that is gone: refused, with words; Android disables a pinned shortcut of it | A shortcut never shows something the person did not choose | Show the first Space instead |
| D7 | Android: no drawings for the shortcuts while the app has no icon of its own | The app's icon waits for the brand (003 A10), and the shortcuts' drawings belong with it | A plain drawing for each now, to be drawn again with the brand |

## 7. Tests

- **The core:** nothing new. What a shortcut relies on is tested by 088: a deleted Space's number is never another's (`wt-store`), and a window asked to show a Space that went is refused with `space.unknown` and stays as it was (`wt-app`, `tests/space_gone.rs`).
- **Android on the JVM** (`ShortcutsTest`, 12)**:** the shortcuts for a list of Spaces (one Space: two shortcuts; three Spaces: the first two; a Space with no name, "Home"); each intent asks the core what §3.1 says, of the window §3.2 says, and a refusal other than a Space's being gone leaves the window as it was; a Space that is gone is said in words, on the list of Spaces, whose picture is in the catalogue (004); what becomes of the shortcuts the person pinned (those of Spaces that are gone disabled, those of Spaces that are there named as they are now), as a function. Through Robolectric's shortcut manager: the shortcuts the app gives and what each starts; that what was given is not given again until the Spaces or their names change; that they are given anew as the Space the window shows changes, or its name, or the window's list of Spaces, each alone; that they are given as the app comes in front, which gives what the system would not take before, and not while it is out of sight; and what the system is told of pinned shortcuts, to disable one in the app's words and to name one anew. That manager keeps pinned shortcuts otherwise than the system does, and no word of what it is asked to disable: a shadow of the test's own, over it, says what it was asked, and takes nothing while the test says the system would not. The alias is not exported, and nothing finds it by what it asks.
- **Android on a device** (`AppShortcutsTest`, 6)**:** the shortcuts the app gives, read back from the system's launcher service. An intent of each kind, sent to the alias by the test, which runs in the app's own process, and what the window does: a new tab in front, a private window shown, the other window shown again for a new tab, the list of Spaces for a Space that is gone. A window that the shortcut for a private window makes afresh, as the launcher does when it starts the app by it, shows one, with the first window open behind it (§3.2). The same asks sent to the window by its own name, as another app could send them, are nothing. The shortcuts stay given after the test, as the app gives them at every start.
- **By hand** (2026-12-07; the emulator, Android 16 and its own launcher; the app on its own data, with no network). Started once, the app had given the launcher its two shortcuts, each naming the alias, and the launcher showed them as "New Tab" and "New Private Window" when the app's icon was held. Each worked while the app ran: a new tab in front; a private window shown; then a new tab in the other window, shown again, the private one left open behind it. With the app stopped, "New Private Window" started it with a private window in front, whose way back showed the first window with its tabs. Started from the shell, which is another app to the system, the alias was refused (a `SecurityException`); the window by its own name, sent each of the three asks, did nothing. With a second Space made, the launcher had four shortcuts, the Spaces' in their order, and "Home" showed Home in the window that showed the other. The other Space's shortcut, pinned to the home screen, showed it; with that Space deleted, the launcher had the app's two again, and the pinned shortcut was disabled with the app's words for a Space that is gone: the home screen called it disabled to a screen reader, and a press started nothing. Started by "New Tab" from stopped, then stopped and opened again from the list of recent apps, the window had no second new tab: the system handed it the shortcut's intent again, marked as from that list. After the shortcuts came to be given by the window as the app comes in front, in place of the activity's start, the app was run so again: the two given at its first start; four with a Space made, its shortcut saying "Office" when it was renamed and coming first when it was moved up, and the two again when it was deleted. Afterwards the app's data was cleared, and the app removed.
- **By breaking it** (2026-12-07): the step's code was broken a part at a time, 42 ways (a line removed, a condition turned, a word dropped), each against the tests that should see it: `ShortcutsTest` on the JVM, or `AppShortcutsTest` on the emulator for what the window does. All 42 are caught. The first run missed six of its 38; the second, one of the four added after it. The tests that catch them were then written: what the system is told of pinned shortcuts (three), a refusal other than a Space's being gone (one), each of the window's changes alone (two), and the shortcuts given as the app comes in front (one), which the activity had done, out of a JVM test's reach, and the window's drawing now does. One break was "caught" in the second run by a device test that found no Compose content in the app to ask, just after the window was sent an intent, and not by what it broke: that test now asks again, and every break a device test had caught was run again after that, and caught by what it broke.
- **Apple, the package's tests** (`OutsideAskTests`, 11, on the Mac and the iPhone simulator, against `ScriptedCore`)**:** each ask asks the core what §3.1 says, of the window §3.2 says: the first that opened, of windows none of which has come in front; the one last in front; where it went, the one in front before it, and then the first that opened; never a private window or a Quick window in front of it, nor one that has closed. An ask that waits: for a window the core has not made yet; on a Mac where every window was closed, with a browser window asked for at once, one for two asks, each made of it in the order it came, and taken once by the app's scene; as the app starts, with none asked for while a window the system puts back comes within the moment, and one asked for after the moment, not before; and one no window came for, answered that it failed, asking the core nothing. Where the app shows one window at a time, the first window shown again for an ask, its private window kept, and a private window shown for one, the one there is or a new one; on a Mac a private window asked of the app's scene, with no window open. A Space that is gone (refused by a throw, and by an answer that is the error) and an address that is not of the web, answered with their codes. Fake mode's asks: read from what a suite gives, and nothing else (outside fake mode, without the seconds, with a word that is none of the four); asked in turn, so many seconds apart. The words for a refusal, and the Spaces as entities, are part (b)'s.
- **Apple, the apps' UI suites** (`AskedFromOutsideTests`, 4 on the Mac and 1 on the iPhone, with fake mode's asks)**:** on a Mac, a private window asked for opens, and a new tab asked for then opens in the browser window, not the private one, and that window comes forward (⌘T, asked of the window in front, opens a tab there too); of two browser windows, the one brought in front again by the Window menu takes the ask; a Space asked for is shown; with every window closed, a window is opened for an ask, and has it. On the iPhone, a private window asked for is shown in the first window's place, and a new tab asked for then shows the first window again, with the new tab, the list of Spaces saying the private window is open still.
- **Apple, by breaking it** (2026-12-07): part (a)'s code was broken 38 ways (a line removed, a condition turned, a call made of another), each against the tests that should see it: the package's, on the Mac (`OutsideAskTests`, and the tests of the code of 031, 037 and 101 it changed), and on the iPhone simulator for what only the window that shows one window at a time does; or the apps' UI suites, for what only the apps' scenes and windows do. Of the 30 the package's tests should see, 28 are caught. The two missed both took a window out of the order as it closed (`wentAway`, and the call to it), which no test could see: a window that has closed is never asked, having no window of the core's, and one that has gone is held weakly. That code was dead, and is gone. The other 8 had not been run when this was written: the app's scene opening nothing; fake mode asking nothing; a Mac opening no window of its own; a Mac window saying nothing of itself, never that it opened, never that it came in front, or that it came in front where it only opened; the phone's window never saying that it opened. A dialog of the system's, left by a process of the iPhone simulator's that crashed as the simulator shut down, was on the Mac's screen, and the Mac's suite does not start while one is.
- **Not by any test:** Siri, Spotlight and the Shortcuts app finding and running the intents; a launcher drawing the shortcuts. No test starts another app or puts a dialog of the system's on the screen.

## 8. What is not verified

- **That the system's intents reach the app as fake mode's asks do.** The UI suites have the session make the asks; that an intent run by the Shortcuts app, Spotlight or Siri reaches the same session, and finds the same window, is seen by hand only, on the iPhone simulator.
- **Whether the system finds intents in a Swift package,** on macOS 26 and iOS 26. Apple's session for Xcode 26 says it does; one of Apple's pages still says to make the package a binary framework. It is seen in the Shortcuts app, by hand, before step 2 is called done; if it does not, D4's other way is taken.
- **App Intents Testing** (Apple's framework of 2026, on systems numbered 27) runs intents out of the app's process, as Siri and the Shortcuts app run them. Whether it starts anything or shows anything could not be confirmed, and it is not used here.
- **What a launcher shows:** four is what most do, and some show fewer.
- **Other launchers.** One was tried, by hand: the emulator's own, of Android 16. A phone maker's, or one a person installs, was not; that a launcher can start the alias for its shortcuts was seen on that one only.
- **The words of a disabled shortcut on the screen.** The system holds them, as the app gave them (read back from it); a press of the disabled shortcut started nothing, and no words were seen (a picture of the screen just after the press showed none).
- **Pinning, on a device, in a test.** A device test could pin a shortcut only by the launcher's drag or by a dialog of the system's. What becomes of a pinned shortcut is tested on the JVM, as a function and as what the system is told, and was seen on the launcher by hand.
- **A phone.** An emulator.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Android's shortcuts (step 1).
- [x] Apple's: the session's asks, the order of the windows and fake mode's asks (step 2, part a).
- [ ] Apple's intents and App Shortcuts (step 2, part b), and by hand (part c).
- [x] The gate over step 1: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-07: `lint`, `core` (1265, and the strings tool's 24), `unit` (667 on the Mac), `build`, the Mac's UI suite (108), `ios` (641 on the iPhone simulator), the iPhone's UI suite (86), `android` (783 and 45 on the JVM) and `android-device` (288 on the emulator).
- [ ] The gate over step 2.
- [ ] 000's W7 paragraph and 001, as each step is built.
