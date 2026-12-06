# 096 — Every window kept across a quit (W5, multi-window)

| | |
|---|---|
| **Status** | **Built, on a Mac.** Every window that is not private is kept across a quit, with every Space it has shown; at a start the first window opened has the first kept window, and the Mac opens a window for each of the others. A window closed while another is open is kept no longer; the last open keeps its tabs, as before. A phone, the iPad and Android show one window at a time, and keep one, as before. |
| **Phase** | W5 of [000](000-master-plan.md) §9: "multi-window and drag and drop". The session is one window's ([009](009-session-restore.md): "A window opened beside it starts with one empty tab and is not kept"), and moving a tab to another window ([045](045-moving-in-the-row.md) §2: "To another window, or another Space: with several windows side by side") would lose it at the next quit. This comes first |
| **Contract** | 1.85: how many kept windows wait to be opened (§4) |
| **Store** | 24: a kept window's place in the tabs and Groups kept, and a table of kept windows (§5) |
| **Builds on** | [009](009-session-restore.md): the session, written as it changes. [024](024-several-spaces.md): the Space a window shows (D7: "When several windows are kept, each will need its own row, and that is the migration to make then"). [037](037-private-windows.md): a private window keeps nothing. [041](041-groups.md), [042](042-favourites.md), [084](084-split-view.md): what a row keeps. [061](061-a-space-put-away.md): a Space put away, from the window that keeps the session alone |
| **Last updated** | 2026-12-05 |

## 1. User story

I work in two windows: one for a project, one for the rest. I quit, and start again: both windows are there, each with its tabs, as I left them.

## 2. What is in it, and what is not

**In:**

- **Every window that is not private is kept,** as the session's one window is now: the tabs of every Space it has shown, in order, the one in front of each, its Groups and splits, and the Space it shows. Written as it changes, as now (009 §3).
- **At a start, they come back:** the first window opened has the first kept window's rows, the second the second's, in the order they were opened.
- **A shell that has several windows (the Mac) opens one for each kept window,** told by the core how many wait.
- **Closing a window:** see §3.3.

**Not in, each with why:**

- **Where a window was on the screen, and how big:** the system's, and not the core's to keep yet. Kept windows open where the system puts a new one (D4).
- **Moving a tab to another window,** and dragging one there: next, now that a window's tabs are kept wherever they are.
- **A phone, the iPad, Android:** one window at a time (037). A store of theirs has one kept window, as now; nothing changes on them but the store.
- **A private window:** keeps nothing (037).
- **"Reopen Closed Window":** a window closed while another is open closes its tabs, as a second window's do now (§3.3, D2). Bringing it back is later.
- **Windows:** not started.

## 3. The rule

### 3.1 What is kept

For **each window that is not private**, what the session keeps of its one window now (009, 024, 041, 042, 084, 092): of every Space the window has shown, its tabs in order with the one in front, its Groups, its splits and their shares; and the Space the window shows. The windows are kept **in the order they were opened** in the run.

Written as it changes, in one transaction for every window: what the store has is what the person last saw (009 §3).

### 3.2 What comes back

- **The first window opened after a start has the first kept window's rows,** with the Space it showed; the second window opened, the second's; and so on. Their tabs come back asleep, the one in front loaded as the window opens, as now (009 §4).
- **The window is told how many kept windows still wait** for a window (§4). The Mac opens one for each (D3). A system with one window at a time opens none.
- **As built, on the Mac (D3):** the system puts back the windows it keeps of any app, where it does (a person may have it keep them, or not), and each takes a kept window as it opens. The first window of the run waits a second, and then opens a window for each kept window that none took: the count the core gave as the last window opened. The system is not stopped from putting windows back: stopped, it left the app with no window at all where it had kept some (§9).
- **A window opened when every kept window has one** is a new window, as a second window is now: one empty tab, in the Space the first window shows (024).

### 3.3 Closing a window

- **The last window open keeps its tabs,** as the session's window does now: they come back in the next window opened, in this run or the next (009 §3: "closing the window is not closing its tabs").
- **A window closed while another is open closes its tabs,** as a second window's are closed now, and is no longer kept (D2). What closing a tab does to what it kept (051, the states asleep) is done.
- **Quitting closes no window:** every window open is kept.

### 3.4 What the window that keeps the session did alone

Putting a Space away (061) is done to the rows of the window that keeps the session. **It is done to every kept window's rows** (D5): a Space put away from one window is put away from that window only. (Tidying, 049, is done to every window's rows already.)

## 4. The contract

**1.85:** `WindowOpened` gains `uint32 kept_waiting = 3`: the kept windows of the last run that no window has opened yet, at the time of the answer. Nought once every one has a window, and always in fake mode, which keeps nothing.

Nothing is asked of a shell that does not open several windows: it does as now.

## 5. The store

**Version 24.** The tables of the kept tabs (`tab`, 009) and of the kept Groups (`node`, 041) gain the window a row is of, by the window's key, as part of each table's key. A table of the kept windows says, for each, the Space it shows; which Space the one window showed, until now a setting (024 D7), becomes the first's.

**As built:** a kept window's key orders the kept windows and is never given to two at once; a window kept no longer leaves its key unused, and the others keep theirs. A window that kept tabs or Groups name, and that the table of kept windows does not, is kept all the same, showing no Space known: a store written another way (a test's, or one meddled with) loses no tabs.

**What is there now becomes the first kept window's:** the session as it is, with the Space it shows. Nothing is lost by the migration, and a store of version 23 opened by this one has one kept window.

## 6. In what order

1. **The core and the store:** every window kept; the migration; what comes back; closing; a Space put away from every kept window; `kept_waiting`.
2. **The Mac:** a window opened for each that waits; the system no longer puts browser windows back itself.
3. **The gate.**

## 7. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Every window that is not private is kept, with every Space it has shown | What the one window keeps now, for each; a person's windows are as much theirs as their tabs | Only the window in front; only the Space each shows |
| D2 | A window closed while another is open closes its tabs; the last window open keeps its tabs, as now | As other browsers do, and as a second window is now: closing a window is closing it. The last is kept so that closing it and opening another, as a Mac lets one do, loses nothing (009) | Every closed window kept, to come back when a window is next opened: a new window would then never be empty |
| D3 | The Mac opens a window for each kept window, and the system no longer puts browser windows back itself (as built otherwise: §3.2) | One that decides how many windows there are: two would open some twice | The system puts windows back and the core hands each a kept window, the Mac opening any left over: the two race |
| D4 | Where a window was and how big is not kept | The system's; a kept window opens where a new one does | The core keeps each window's frame, which the Mac puts back |
| D5 | A Space is put away from every kept window's rows | Each kept window's rows cost what the session window's do, and are kept as theirs are | Only the first window's, as now |
| D6 | Kept windows come back in the order they were opened | What a person did; the first window is the one the others were opened beside | The order they were last in front |

## 8. Tests

- **The core** (`Core/crates/wt-app/tests/windows_kept.rs`, four, through the contract, over a store on disk started twice): two windows, the first with tabs in two Spaces, a Site in a Group and the Space it shows, the second with a split, come back in order with all of it, the first told one waits and the second none; before the second is opened, the tabs it keeps and the first window's of the Space it does not show are counted asleep (056); a third window opened is new, in the Space the first shows; a window closed while another is open does not come back, and the last closed comes back in the next window opened, in the same run and in the next; a private window is never kept; in fake mode nothing is kept and none waits. (`put_away.rs`, one restated: a second window's Space is put away as the first's is, and made again from what that window keeps.) That a window closed while another is open drops its tabs' states is `kept_state.rs`'s, as before.
- **The store** (`Core/crates/wt-store/src/session.rs`, three more): two windows' tabs and Groups of one Space side by side, one forgotten whole and the other as it was; a window that tabs alone name, kept all the same; a store of version 23 opened by this one is one kept window, with its tabs, its Groups and the Space it showed, and no setting left; one with no session has no kept window. (`space.rs`, one restated: the Space a kept window shows, kept, in the order of the keys, and none for one that is no Space.)

**The core changed on purpose:** twenty-two changes to the model, to what is written and to the store (a window that takes no kept window that waits; a kept window that comes back in the Space windows open with; a new window given the last one's key, or not kept; the windows that wait miscounted; a window opened with none of its kept rows; the first window's Space not where windows open; a window closed beside another kept, or the last closed not kept; nothing worked out anew, or the forgotten not told; the Space shown not written; the forgotten left in the store; every window written as the first; only the first window's Spaces put away; a waiting window's tabs not counted asleep; the kept windows read the other way round; a window its tabs alone name not kept; a forgotten window's tabs left; saving one window's tabs clearing every window's; and the change losing the Space shown, or the one window's tabs), against these tests: all caught.
- **Apple's shell** (`Packages/Tests/WTUITests/WindowsKeptTests.swift`, two, against a scripted core, on the Mac and on the iPhone simulator): the first window of a run that is not private, alone, opens a window for each kept window that waits a moment after it opened, and once it has, none; a private window opened first opens none, and no window after the first opens any. A window that opens in the first window's moment, as one the system put back does, takes a kept window of its own and is counted out.
- **The app** (`Apps/WebTiger/UITests/WindowsKeptTests.swift`, one, on the Mac, on a profile of its own, with the real core and WebKit): two windows, each with its page, ended and started again, come back as two windows, each with its page, and no more; the one in front closed while the other is open, ended and started again, does not come back, and the other does.

**The shell changed on purpose:** seven changes to Apple's session and model (a private window counted, every window told, the first told none, a window put back not counted out, the moment not waited, none opened a moment later, and what was opened not said), against the package's tests on the Mac: all caught. Three that only the app shows (the kept windows not opened, one window too many opened, and none said to be opened), against the Mac's UI test: all caught.

## 9. What is not verified

**Found by test, as it was built:**

- **The system told to put back no browser window left the app with no window at all** where it had kept some: told so for the windows' whole scene, or of each window, it keeps an app that has none, and an app it puts back with none starts with none, as any app last quit with no window does until one is asked for (⌘N, or its icon). So the system goes on putting back what it keeps (D3, as built), and the first window opens only what none of those took.
- **The design catalogue's test (004) heeded what the system kept of the run before,** the one run of the suite that did: whether it had a window was what an earlier run left. It starts as every other run does now.

**Not verified:**

- **Windows the system put back taking kept windows:** every run of the suite starts without what the system kept of the run before, and a run that heeded it would find what any earlier run left. The package's test has a window that opens in the first window's moment counted out; that a second is long enough for what the system puts back is not measured.
- **The iPad, a phone and Android:** one window at a time (037). Their stores keep one window, as before; nothing was run on them against the change but their suites.
- **Where a window was, and how big:** not kept (D4).
- **Windows:** not started.

## 10. Done checklist

- [ ] The owner's word on §7.
- [x] The core and the store (step 1).
- [x] The Mac (step 2).
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-05: `lint`, `core` (1166, and the strings tool's 24), `unit` (639 on the Mac), `build`, the Mac's UI suite (99), `ios` (615 on the iPhone simulator), the iPhone's UI suite (83), `android` (754 and 43 on the JVM) and `android-device` (273 on the emulator).
