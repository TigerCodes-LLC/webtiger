# 101 — The Quick window: a link from another app opens by itself (W7)

| | |
|---|---|
| **Status** | **Built: the core (step 1), and the Quick window on a Mac (step 2), on the recommendations of §6.** On a Mac an address from another app that no rule sends to a Space opens in a Quick window in front, which ⌘O, or its own button, moves into its Space as a tab; ⌘F finds on its page, and ⌘= makes it bigger, as in a browser window. Android draws none: a link from another app opens in a tab there, as before, until its own step. |
| **Phase** | W7 of [000](000-master-plan.md) §9: "the Quick window". 000 §6.2: "A link from another app opens in a small window, unless a link rule sends it to a Space. One key moves it into a Space." It is what Arc calls Little Arc (000 §3) |
| **Contract** | 1.89: a Quick window, said in an answer and in a window's snapshot, and moved into its Space (§4) |
| **Builds on** | [031](031-links-from-other-apps.md): a link from another app, and the core's rule of what is opened. [087](087-link-rules.md): a rule that sends one to a Space. [096](096-every-window-kept.md): every window kept, and how a shell opens a window. [097](097-a-tab-moved-to-another-window.md): a tab moved to a window, and a window opened with one. [100](100-preview.md): a look that is kept or closed. [006](006-new-windows.md) and [018](018-link-in-new-tab.md): a page that opens another. [037](037-private-windows.md): nothing from outside opens in a private window. [068](068-link-cleaning.md): what is taken off an address from outside |
| **Last updated** | 2026-12-06 |

## 1. User story

Somebody sends me a link in a message. I press it, and the page opens in a small window of its own, in front of the message, apart from my Spaces: none of my tabs has moved, and none was added. I read it and close the window: nothing of it is left but the visit in my history. Another time I want to keep it: ⌘O, and it is a tab in my Space, in front, in my window, as it was, loaded once. A link from my bank's app that I have a rule for still goes straight to the Space I keep for money, as before (087).

## 2. What is in it, and what is not

**In:**

- **On a Mac, an address from another app that no rule sends to a Space opens in a Quick window:** a small window of its own with one page, in front. The windows that were there are as they were.
- **The Quick window:** the page, with its title and its address (once it has committed, as an address is everywhere), that it is loading while it is, Back, Forward, Reload and Stop, and the Space it would go to, with a way to move it there ("Open in" and the Space's name, ⌘O). It is closed as any window is (⌘W, and the window's own button). Find and zoom are a window's, and it asks what its page asks, as a window does.
- **Its logins are a Space's:** those of the Space the window it was handed to shows. The site sees the person as it knows them, which is what a link from another app did before (031).
- **Moved into the Space:** its page becomes a tab of that Space, after the tab in front, in front, in the window it was handed to, which comes forward. It is not loaded again. The Quick window is gone.
- **Closed:** its page is gone, and is in the history as any page that was shown.
- **What its page opens** in a tab or a window of its own (a link so asked for, a page's script) opens in a Quick window of its own (D5).
- **Several links at once:** each its own Quick window, in the order they came (031).

**Not in, each with why:**

- **Android.** Links from other apps go on opening in a tab (031), or in a rule's Space (087). A phone has one window at a time (037 §5.3): a Quick window there is either a sheet over WebTiger's window, as a phone's Preview is (100), or a window over the other app, which Android lets an app offer as Custom Tabs. Which is better wants seeing on a phone, and is its own step (§5), with its own choice.
- **The iPhone and the iPad:** the system hands them no link from another app (031 §2).
- **Windows:** not built.
- **Typing in a Quick window:** its address is shown, not a field. Its links take it on; for anything else, ⌘O, and the Space's own field (D6).
- **A Quick window kept across a quit:** it is a look (as a Preview is, 100 D6). A quit closes it, and nothing of it comes back.
- **Another Space than its own:** ⌘O moves it into the Space whose logins it has. Once it is a tab, "Move to Space…" (090) takes it to any other.
- **A setting to open links from other apps in tabs, as before:** later (D9). A rule for a site (087) sends that site's links to a Space now.
- **A private Quick window:** nothing from outside opens in a private window (037), and a Quick window is never one.
- **A Quick window with no window behind it:** on a Mac a link that comes while no window is open has the system open the app's window first, as now (031 §6); the Quick window opens in front of it.
- **Guard's panel and the page's menu** in a Quick window: Guard acts there as in any page of the Space; its panel is the Space's window's.
- **Fake mode's own list** (063): it opens tabs, as before, for the runs that are measured with many tabs open.

## 3. The rule

### 3.1 Where an address from outside opens

**The shell** hears that the system hands it an address, and hands it to the core as now (`OpenAddress`, 031), with the window it was handed to; a shell that draws a Quick window says so. It decides nothing.

**The core** decides, in this order:

1. The address is held to 031's rule: of the web, whole, with a host. Anything else is refused (`address.not_web`), and nothing opens.
2. A window it does not have (`window.unknown`) and a private one (`window.private`) are refused, as now.
3. **A rule that means the address** (087): the window shows the rule's Space, and the address opens there in a new tab, in front, as now.
4. **Otherwise, where the shell draws a Quick window, a Quick window opens** with the address, in the logins of the Space the window shows. The answer names it, and its tab.
5. Where the shell draws none (Android, as yet), and for fake mode's own list (063): a new tab in front, as before.

What Guard takes off an address that comes from outside (068) is taken off, as now, where Guard is on for the Space it opens in.

### 3.2 What a Quick window is

**A window of the core's with one tab** (D3), of the Space whose logins it has; it has no row, no Space to switch to, and is kept nowhere (096). Its tab is loaded as an address from outside is: the person's own address, not a page's navigation (031, 072), with no mark until its page arrives (029). What it shows is in that Space's history, as any page's (008).

- **Its tab is in no list:** not in its Space's row (024), in no window's, and not among the command bar's open tabs (038). It is not tidied into an Archive (049), not kept as a Site (039: `tab.unknown`), and opens no Preview (100: it is no Site).
- **It does not sleep** (053): it is its window's tab in front for as long as it is open.
- **A request that needs a row** (a new tab, a Space switched, a tab moved within a row or into it, an undo, a tab brought back from the Archive, an address from outside handed to it) names a window that has none, and is refused as for a window there is not (`window.unknown`). A shell that draws a Quick window offers none of them, and hands an address from outside to a window of the Spaces.
- **What acts on a page acts on it**, by its tab, as on any tab: Back, Forward, Reload and Stop, zoom, Find, and the answer to what its page asks.

### 3.3 What its page opens

A link of its page asked for in a tab of its own (018), and a window its page's script opens (006), open in **a Quick window of their own** (D5), in the same logins: a look begun in a Quick window stays out of the Spaces until the person moves it in. The page that opened one keeps the link to it that a page's window has (006), so that a sign-in in a window of its own can answer the page that asked.

The core says so in the snapshot of the Quick window whose page opened it (`opened_windows`), until a shell has subscribed to it: a shell draws a window for each, as for one that came from outside.

### 3.4 Moving it into its Space (⌘O)

`MoveQuickWindow`: its tab becomes a tab of its Space's row, after the tab in front, in front (D4), in:

1. the window it was handed to, where that is open still;
2. otherwise, the first window that is open and is not private (063).

That window is made to show the Quick window's Space where it shows another, as when a person chooses it. The tab goes alive, with its page, its history and its logins: nothing is loaded again. The Quick window is then closed by the core (§3.5). The answer names the window the tab went to, and the shell brings that window forward.

**With no window open that is not private,** nothing is moved and the answer names none: the shell opens a window with the Quick window's tab (`OpenWindow.moved_tab_id`, 097), which shows the tab's Space; that closes the Quick window too.

### 3.5 When it closes

- **The person closes it** (`CloseWindow`, as any window): its page is gone.
- **Its tab moves into its Space** (§3.4).
- **Its page closes itself,** where a page's script opened it (§3.3; a page so opened may close itself, 006): it has no other.
- **Its Space is deleted** (088): its tab is that Space's, and goes with it, as the Space's tabs do: its page before the engine's store of the Space's logins is asked to go, where they go with it (088 §3.4). (A Preview of the Space's, 100, goes so too.)
- **At a quit**, and when the app is stopped: nothing of it is kept.

Where the core closes it, the last snapshot of its window says so (`closed`), and a shell closes the window it draws, and asks nothing more of it. Nothing is written to the journal of closed tabs (033): no tab of a row was closed.

### 3.6 On a Mac (step 2)

**The window.** Quick windows are a kind of window of their own, apart from the browser's windows and the private ones: 760 by 600 points to begin with (D8), where the system puts a new window. None is put back when the app starts again (D3), and none takes what other apps hand the app. Each draws one window of the core's, by its id, from its snapshots.

**What it draws.** The page of its one tab, under a bar: Back and Forward; Reload, or Stop while the page loads; the page's title, and under it its address as the address field would show it (words, not a field: D6), with the padlock or the warning beside it, as there (029); and at the end "Open in" with the Space's name, in the Space's colour (⌘O). The window's title is the page's. While its page asks something, a bar under it asks, as a browser window's does. Find (⌘F, with ⌘G) and zoom (⌘+, ⌘−, ⌘0) are its own, for its tab, as a browser window's are for the tab in front. It has no Guard mark: Guard's panel is the Space's window's (§2).

**A link from another app.** The browser window the system hands it to (031) hands it to the core with `draws_quick_window`. Answered with `QuickWindowOpened`, the app opens a Quick window for it, in front; answered otherwise (a rule's Space), the browser window shows the tab, as before. A private window takes none (037).

**What its page opens** is named in its snapshot (`opened_windows`): the app opens a Quick window for each.

**⌘O** asks `MoveQuickWindow`. The browser window the answer names comes forward, with the page in front, and the Quick window, closed by the core, goes. Where the answer names none, a browser window is opened with the tab, as "Move to New Window" opens one (097).

**Closing.** Its close button and ⌘W ask `CloseWindow`; a snapshot that says it is closed closes it.

**The menus.** File's ⌘O item says "Open in" and the Space's name while a Quick window is in front, and "Open as Tab" (100) while a browser window is. The items for a page (Back, Forward, Reload, Stop, Find and zoom) act on the Quick window's page while it is in front; those for tabs, Spaces, a window's row and its lists are grey, as with no browser window in front, and ⌘W and ⇧⌘W close it, as they close any window that is no browser window.

**Bringing a browser window forward.** Nothing in the app did yet: each browser window now says which window of the core's it draws, and the window the core names comes forward by AppKit's own `makeKeyAndOrderFront`.

**For the app's tests,** fake mode stands in for the system: `WEBTIGER_FAKE_HAND="<address> <address> …"`, with `WEBTIGER_FAKE_HAND_EVERY=<seconds>`, has the first browser window hand each address to the core as a link from another app is handed, so many seconds apart. It is the shell's own path from the system's handing on (the core's `WEBTIGER_FAKE_OPEN`, 063, opens tabs, as before).

## 4. The contract

**1.89:**

- **`OpenAddress` gains `bool draws_quick_window`:** the shell draws a Quick window (§3.1). Where no rule sends the address to a Space, it opens in one, and the answer is `QuickWindowOpened`. Without it, a tab as before.
- **`QuickWindowOpened { window_id, tab_id }`**, a new answer: the shell opens a window for it and subscribes to it, as to a window it opened itself.
- **`WindowSnapshot` gains three fields:** `quick_window` (the window is a Quick window: a shell draws its page and the Quick window's bar, and nothing of a row; `tab` is its tab, `tabs` holds it alone, and `space_id`, `space_name`, `space_colour` and `space_icon` name the Space ⌘O moves it into); `closed` (the core has closed the window itself, §3.5: the last snapshot of its subscription); `opened_windows` (the Quick windows its page opened that no shell has subscribed to yet, §3.3).
- **`MoveQuickWindow { window_id }`** → **`QuickWindowMoved { window_id }`**: the window the tab went to (§3.4), or none (0) where no window is open that is not private, and nothing has changed. Refused with `window.unknown` for a window there is not, or one that is no Quick window.
- **`OpenWindow.moved_tab_id`** takes a Quick window's tab too, and closes the Quick window; so does `MoveTabToWindow` with its tab, to a window with a row.

Nothing is added to the store: a Quick window is kept nowhere.

## 5. In what order

1. **The core:** where an address from outside opens; the Quick window as a window of the core's with one tab; what its page opens; moving it in; closing it; contract 1.89.
2. **The Mac**, in two: (a) the Quick window, opened for a link from outside and for what its page opens; its bar; ⌘O and its button, and the window it went to brought forward; ⌘W; the menus' items for a page; fake mode's way of handing the app a link; (b) find in it, ⌘=, and its picture in the catalogue.
3. **Android:** its own step and its own choice, of a sheet over the window or a window over the other app (§2).
4. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | On a Mac every link from another app that no rule sends to a Space opens in a Quick window | 000 §6.2 asks for it: a link from elsewhere is mostly a look, and a look should not leave a tab behind in a Space | A new tab, as 031 has it; a setting from the start |
| D2 | Its logins are those of the Space the window it was handed to shows | The site sees the person as a link from outside showed it before (031); moved in, the page is alive, with nothing loaded again | The first Space's; a Space chosen once in the settings; a login set of its own, thrown away |
| D3 | A window of the core's with one tab, in no row, kept nowhere: a quit closes it | Back, Forward, Reload, Stop, Find, zoom, a page's questions and the history are a tab's already, by its id; a look is not a place to come back to | Kept across a quit as every window is (096) |
| D4 | ⌘O moves it into its Space: in the window it was handed to, made to show that Space, after the tab in front, in front, alive; that window comes forward | One key, as 000 §6.2 says: the one that keeps a Preview as a tab (100 D4), as this keeps a look, and a Quick window has no Preview. The logins are the Space's already, so the page goes as it is | A choice of Space at each move; ⌘↩ |
| D5 | What its page opens in a tab or a window of its own opens in a Quick window of its own | A look stays out of the Spaces until the person moves it in; a sign-in in a window of its own is seen beside the page that asked | A tab of the Space's window, behind; loaded in the Quick window itself |
| D6 | Its address shown, not typed in | A Quick window is for the link it was given; what is typed goes to a Space, whose field it is | An address field that loads in the Quick window |
| D7 | Each link its own Quick window, in the order they came | Each is a link somebody pressed (031 D5) | One Quick window whose page each new link replaces; one Quick window with tabs |
| D8 | A small window (760 by 600 points on a Mac), placed by the system | Small enough to be beside what the person was reading; the system's place is where a person looks for a new window | The size and place of the last one |
| D9 | No setting yet to open links from other apps in tabs | A rule for a site sends its links to a Space already (087); a setting is a page of its own, for later | A setting now, as Arc has |

## 7. Tests

Listed here as each step is built.

- **The core** (`Core/crates/wt-app/tests/quick_window.rs`, twelve, through `FakeShell`): an address from outside, with no rule and a shell that draws a Quick window, opens one, which the answer names: its snapshot says so, with its one tab loading the address as it was given, as the person's own load and not a page's (072), in the logins of the Space the window showed, that Space named, and nothing opened from it; the window it was handed to is as it was, no tab added, the same tab in front and the same Space. With a rule, the rule's Space, as before; with a shell that draws none, a tab, as before. Refused as before, with nothing loaded: addresses that are not of the web, a window there is not, a private window. What follows a click is taken off, as from any address from outside (068). Its tab kept as no Site (`tab.unknown`), in no window's row, and not among the open tabs the command bar offers; a new tab, a Space switched, an undo and an address from outside refused for it (`window.unknown`), and it is as it was; Reload, zoom and Find by its tab; and out of sight for an hour the tab behind it sleeps, and its own does not. Moved in: to the window it was handed to, after the tab in front, in front, with its web view and its page, nothing loaded again; the Quick window's last snapshot saying it is closed; asked again, and asked of a window that is no Quick window, `window.unknown`; and kept as a Site once it is a tab of the row. Where that window shows another Space, it shows the Quick window's again. To the window it was handed to though another is open and came first; with that window closed, to the first that is open; with none open, to none, with nothing changed, and then a window opened with its tab takes it, alive, and closes the Quick window. A link of its page for a tab of its own, and a window its script opens, each a Quick window of its own in the same Space, said in the opener's snapshot until a shell subscribes to it, with nothing put in the window's row; a link to another site loaded as a page's load is; one its script opened and its page closes is closed by the core, its web view gone, and the Quick window that opened it left open; one a link opened, and the first, are not closed by their pages. What its page opened that no shell has drawn goes with it, its page gone, when it is moved in, closed, or taken by a window opened with its tab. Closed by the person: its page goes, and nothing is said to its subscription, whose shell closed it. With its Space deleted: closed by the core, its page gone before the engine is asked for the store of the Space's logins to go, and that store gone. Nothing of it kept: started again, the one window comes back as it was, and nothing waits; its page is in its Space's history.
- **The Mac's window model** (`Packages/Tests/WTUITests/QuickWindowModelTests.swift`, eleven, against a scripted core): a Quick window drawn by the id the core gave it, subscribed to and nothing else asked (no window opened, nothing of where searches go, nothing that waited from outside), and a Quick window from the start; what the core says of it, with "Open in" its Space by its name, or by the shell's word for the Space the app made; moved in, the window the core names brought forward, and no other; with none named, a browser window to be opened, which opens with the Quick window's tab; closed by the core, nothing more to move, and nothing asked as it goes; closed by the person, the core asked to close it; what its page opened asked to be opened once each, though the core names it again until it is drawn. A browser window asks for a Quick window for an address from outside where the app draws one, and opens the one the core answers with; none where a rule's Space took the address; none asked for where the app draws none, which is every system but a Mac. Fake mode's addresses handed over by the first window that is not private, in order, once each; read from what the app was started with, in fake mode only, and only with the seconds.
- **The app on a Mac** (`Apps/WebTiger/UITests/QuickWindowTests.swift`, six, fake mode: the real core and real WebKit): started by a link from another app ([031](031-links-from-other-apps.md)'s test, which this one takes the place of), the window the app opened with has its own tab and no other, and the link opens in a Quick window in front of it, with no tabs, its page's title and address as words and no field, and "Open in Home"; the Mac lists the app among those that show the web; the site was asked for the two pages once each. A link handed while the app runs, by fake mode's knob: a Quick window, which passes Apple's audit with the browser window behind it; ⌘O moves its page into the Space, after the tab in front and in front, in the window it was handed to, which shows it, the page not loaded again, and the Quick window goes. Two links: a Quick window each; ⌘W closes the one in front, and the Space is as it was; the other's own button moves it in. Moved in while another browser window, opened since, is in front of the one it was handed to (the Quick window brought in front from the Window menu, as the new window may cover it): the page goes to the one it was handed to, which comes forward, so that the next new tab opens there. What its page opens: a window its script opens is a Quick window of its own, whose page tells the page that opened it hello, and closes itself, leaving that one open; a link with a target opens in a Quick window of its own; nothing is put in the Space. Find and the zoom keys: ⌘F opens a find bar in the Quick window, not in the browser window behind it, with the keyboard in it; what is on its page is found, and there is a match to go to, what is not is said not to be, both words typed went into the field, and the bar passes Apple's audit; a press in the page takes the keyboard, and ⌘F gives it back to the field; Esc closes it. ⌘= makes its page bigger, as ⌘+ does (the View menu's Zoom In takes it), and ⌘0 puts it back, as the View menu's Actual Size, grey at actual size, says. This test found that the find bar did not take the keyboard as it opened: in a Quick window never, and in a browser window only after a moment, so that what was typed at once after ⌘F was lost there ([010](010-find-in-page.md) §5).
- **The catalogue** (004): "A Quick window", on the Mac alone, light and dark: a link's page at rest, over a secure connection, with "Open in" a Space named Work, which is blue. Where the page would be there is nothing, as in every picture of the catalogue.

**Broken a part at a time, step 1:** thirty-six changes to the core's Quick window, against its tests (the Quick window's; for three of them, the tests of a link in a new tab (018), of fake mode's own list (063) and of Preview): thirty-four caught. Where an address opens (a private window let in; the rule losing to the Quick window; no Quick window at all; the person's address loaded as a page's; fake mode's list opening Quick windows); the requests that need a row (a Space switched, an undo, its tab kept as a Site); moving it in (always to the first window; a Quick window taken for the first; with none, refused; its Space not shown; its tab not in front, at the end of the row, or left the Quick window's; what its page opened and no shell drew left alive); what its page opens (any tab's link opening one; its link put in the row; its script's window made a tab; its link loaded as the person's; a link's page let close it; what it opened not said, and said after it was drawn, two ways); closing it (its page left when the person closes it, and what its page opened; not ended with its Space, nor the Space's Previews closed before its logins' store is asked to go; not ended when its page closed itself; the core's closing not said, two ways; never settled; what settling ended left alive); and asleep while in sight. Nine survived the first run. Seven were caught once the tests asked more: how each load was asked for (the person's address loaded as a page's, and a link of its page as the person's: once they arrive, the scripted engine shows both alike); a move with another window open first (the test closed the window it came from first); a window its page opened that no shell has drawn, before it is moved in, closed or taken (no test had one); and a page opened by a link closing itself. Two are not caught, and no request can reach them: the model's own refusal of a private Space, after the app's of a private window; and a Quick window whose Space is gone ended by the settling, which deleting the Space does first. The checks stay, for a path that comes to either without the other.

**Broken a part at a time, step 2a:** twenty-two changes to the Mac's window model, against its tests: all caught. A Quick window opened where it was to be drawn, or asking on once drawn; one that is a Quick window only once the core has said so; its closing by the core not heard, or asked of the core again; what its page opened not opened, or opened again and again; one moved in after the core closed it; the Space the app made left unnamed; no window brought forward; with no window to go to, none opened, its tab not given to the window that opens, or a window brought forward all the same; an address from outside never asked for in a Quick window, always asked for, its answer not opened, or opened where none was asked for; fake mode's addresses handed over by every window, by a private window, outside fake mode, or without the seconds; and a Mac that draws none. (One was first written so that it did not compile, and was caught once mended.) And six changes to the window as the app draws it, each against one of the app's UI tests on the Mac: all caught. No Quick window opened for what the model names; the window left open when the core has closed it; ⌘O keeping a Preview while a Quick window is in front; no browser window bringing itself forward (the next new tab then opened in the other window); what a Quick window's page opened not opened; and its own button moving nothing.

**Broken a part at a time, step 2b:** eight changes to find and the zoom keys in a Quick window, each against the app's UI test of them on the Mac. Seven were caught: Find on Page opening a find bar in a browser window only; no find bar drawn in a Quick window; the field asking for the keyboard once, as the bar opens; ⌘F, with the bar open, leaving the keyboard where it is; Next Match grey in a Quick window; and Zoom In and Actual Size acting on a browser window only. The eighth took away a key of the Quick window's own for ⌘=, on a button nobody sees, as a browser window has one ([034](034-the-macs-menus.md)), and was missed: on this Mac the View menu's Zoom In, whose key is ⌘+, takes ⌘= too (the app's own log said which item acted). The button was taken out.

## 8. What is not verified

- **Android draws none.** A link from another app opens in a tab there, or in a rule's Space, as before, until Android's step (§5).
- **A Quick window's zoom level is not said.** It has no zoom bar: the View menu's items and their keys make its page bigger and smaller, and only Actual Size, grey at actual size, tells that it is not.
- **A link the system hands to a copy of the app that is running:** XCTest cannot hand one ([031](031-links-from-other-apps.md) §6), and fake mode's knob hands the address to the window's model as the system's handing does, after the system. The app started by a link is tested; a link handed by the system to a running copy is not, by test or by hand.
- **The browser window brought forward** is AppKit's `makeKeyAndOrderFront`, which the test tells by where the next new tab opens, not by looking.
- **A real engine.** The core's tests have the scripted engine. With WebKit, in the app on a Mac, a window a Quick window's page opened by its script, its closing itself, and a link with a target were tried (§7). The System WebView: none, until Android's step.
- **Back, Forward, Stop and a page's question in a Quick window** go by its tab, as on any tab; the core's tests ask Reload, zoom and Find.
- **A Preview from its page:** the rule gives one only to a Site's page (100), and a Quick window's tab is none; its snapshot has none, and no test presses a link in it.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): where an address from outside opens, a Quick window as a window of the core's with one tab, what its page opens, moving it into its Space and closing it; contract 1.89.
- [x] The gate over the core: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-06: `lint`, `core` (1245, and the strings tool's 24), `unit` (655 on the Mac), `build`, the Mac's UI suite (103), `ios` (630 on the iPhone simulator), the iPhone's UI suite (86), `android` (769 and 45 on the JVM) and `android-device` (282 on the emulator).
- [x] The Mac's Quick window (step 2a): opened for a link from outside and for what its page opens; its bar; ⌘O and its button, with the window it went to brought forward; ⌘W; the menus' items for a page; fake mode's handing.
- [x] The gate over the Mac's Quick window (step 2a): every stage of `Tools/test.sh all` green, and `android-device`, between 2026-12-06 and 2026-12-07: first `lint`, `core` (1245, and the strings tool's 24), `unit` (666 on the Mac) and `build`; then the Mac's UI suite failed on one test, which pressed the Quick window's button while the browser window it had just opened covered it (the press lands on what covers it), and was mended in the test, which now brings the Quick window in front first (three runs alone passed); then, from `lint` again, the Mac's UI suite (107), `ios` (641 on the iPhone simulator), the iPhone's UI suite (86), `android` (769 and 45 on the JVM) and `android-device` (282 on the emulator).
- [x] The Mac's find in it, ⌘=, and its picture in the catalogue (step 2b); and the find bar's keyboard, in both windows.
- [x] The gate over step 2b: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-07: `lint`, `core` (1245, and the strings tool's 24), `unit` (667 on the Mac), `build`, the Mac's UI suite (108), `ios` (641 on the iPhone simulator), the iPhone's UI suite (86), `android` (769 and 45 on the JVM) and `android-device` (282 on the emulator, in a second run: the first failed at one test that 101 does not touch, the adapter's report of a name that never resolves, which did not come within the test's fifteen seconds; alone, that test passed three times).
- [ ] Android (step 3), once its form is chosen.
- [ ] The gate.
- [ ] 000's W7 paragraph and 001, as each step is built.
