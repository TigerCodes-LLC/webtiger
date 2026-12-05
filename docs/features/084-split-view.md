# 084 — Split view (W5)

| | |
|---|---|
| **Status** | **Built on every system there is a shell for: the core, the Mac and the iPad, and Android.** Two pages side by side in one window. The core knows which tabs of a row are a split, which of them the window's controls act on, what becomes of a split when its tabs are closed, slept, tidied or restored, undoes a split made or ended, keeps a split across a quit, and tells a shell what to draw: all through the contract (1.73), tested with the scripted shell. The shells draw what they are told (§3.5, §3.6): the two pages side by side where each has 320 points, a frame round the one in use, a press in a page that makes it the one in use, and "Split View" and "Close Split" in the command bar and the Mac's View menu. A tablet's width is drawn on the iPad's simulator and, for Android, on the JVM and once by hand on an emulator told it is that wide: on no tablet. How a split is drawn and made by hand is each shell's design, and is contested: only what cannot be done without is built (no divider that moves, no dragging a tab to a side, no key). The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W5 of [000](000-master-plan.md) §9: "Split view". 000 §6.2: "Two pages side by side, three on a wide window. A split is saved with its Group" |
| **Contract** | **1.73** (§4): `TabSummary.split_id`, `WindowSnapshot.panes`, `SplitTab` → `SplitMade`, `EndSplit`. The store is at version 20: a saved tab says its split and its place in it |
| **Builds on** | [005](005-tabs.md): tabs, and the tab in front. [001](001-foundations.md): the window's snapshot. The row and its Groups (W2). Sleeping tabs (W3): a tab that is in sight does not sleep |
| **Last updated** | 2026-11-30 |

## 1. User story

I am writing in one page from what another says. I do not want two windows to keep beside each other by hand, or to flick between two tabs. I want the two pages side by side in my window, to use either as if it were alone, and to find them still together tomorrow.

## 2. What is in it, and what is not

**In:**

- **A split is two tabs of a row, shown side by side.** Each is a tab as any other: its own page, its own address, its own history, Guard and zoom.
- **One of them is in use:** the address field, the commands and the keys act on it. Using the other (pressing in its page) makes that one the one in use.
- **Made** from the tab in front: "Split View" opens an empty tab beside it and puts the keyboard in the address field, as a new tab does; and a tab of the row can be put beside the tab in front.
- **Ended** by "Close Split": the two are tabs of the row again, the one in use in front. Closing either tab ends the split, and the other is in front.
- **Kept:** the two stay a split while both are tabs of the row. Another tab brought in front puts the split out of sight, and either of its tabs brought in front again shows both. A split is there after a quit, as its tabs are, whatever Groups its tabs are of.
- **Undo** brings back a split that was ended, and the tab of one that was closed, as it does any organising.

**Not in, each with where it goes:**

- **Three pages** on a wide window: the model is made for more than two, and two are built first (D2); since built: [093](093-three-pages.md).
- **A divider that moves:** half and half first (D3); since built: [092](092-a-divider-that-moves.md).
- **Dragging a tab to a side of the window, and dropping a link on one:** each shell's own, and W5's later work on drag and drop. (A tab dragged to a side since built, on a Mac: [095](095-a-tab-dragged-beside.md).)
- **A phone:** there is no room. A phone's window shows no split, and offers none (D5).
- **Foldables' postures** (the divider on the hinge): W5, after this.
- **A split of Sites and what a Site's home means in one:** a tab of a Site can be in a split as any tab can; nothing of a Site changes.
- **Windows:** not started.

## 3. The rule

### 3.1 What a split is

A row of tabs has, of some of its tabs, the saying that they are **shown together**, and in what order they are drawn, left to right. A tab is in at most one split. Each tab stays where it is in the row: the row has its parts (Favourites, Sites, each Group's Sites, the tabs that are no Sites: 041), and a Site shown beside a tab that is none is still among the Sites, and the other among the tabs. The row says which tabs are shown together, so that whoever draws it can mark them as one.

- **In front** is still one tab: the one in use. When it is of a split, the window shows every tab of that split, each in its own page, and the snapshot says which the others are.
- **A tab brought in front** that is of a split shows the split, with that tab in use. One that is of none shows itself alone; the split is as it was, out of sight.
- **Moving** a tab of a split along the row, into a Group or out of one, changes nothing of the split; a tab moved into another Space or window leaves its split, which ends when one tab is left.
- **Closing** a tab of a split of two ends the split. The other tab is in front, whichever was in use.
- **A new tab** opened from a page of a split (a link in a new tab) opens as it would from any tab, after its opener, and is not of the split: it takes the window, and the split is out of sight until it is come back to. *(The other way, to open it in the other half, is D4.)*
- **A Site that is closed** sleeps, and stays in its row (039). It is shown with nothing any more: its split ends, and the tab it was shown beside is in front.
- **A tab chosen while typing in a split's empty tab** (038) is shown in the empty tab's place, and the empty tab goes, as it does from any row: "Split View" opened it to become a page beside the other, and the page turned out to be open already (D8). A tab that is of a split is not taken out of it for that: it comes in front with what it is shown with, and the empty tab's split goes with the empty tab.
- **Undo** (044) ends a split that was made, and brings back one that was ended, of the tabs that are still in the row. A split made with an empty tab is ended by it and the empty tab stays: it is a tab that has come since. **A closed tab that is brought back** (033) comes back a tab, and not into the split it was of.

### 3.2 In sight, and asleep

Every tab of a split that is shown is in sight: none of them sleeps for being out of use, and each is told it is shown, as the tab in front is. A split that is out of sight is out of sight in all its tabs, and each sleeps by its own time.

A split whose tabs are asleep when it is brought back wakes them all: each loads, or shows its picture until it has.

### 3.3 What a shell is told

The window's snapshot has the tab in use as it has the tab in front now, and beside it **the other pages the window shows**, in the order they are drawn, each with what a page needs to be drawn and no more: its web view, its title, whether it is loading, its address as the field would show it. The row's tabs say which split each is of, so that a strip or a sidebar can draw them as one.

A shell draws the web views it is told of, side by side, and marks the one in use. It decides nothing: which page is in use changes by a request (the one that brings a tab in front), as it does for any tab.

### 3.4 Where there is no room

A window too narrow for two pages (a phone; a window made narrow) is told the split all the same, and shows the page in use alone. Its other tab is one press away in the row. Nothing is lost by making the window narrow, and nothing is ended.

### 3.5 What the Mac and the iPad draw (step 2)

Only what cannot be done without. Each line that is a choice is in §6.

- **Side by side.** A window that is told its panes, and has room for them, draws them in the order it is told, left to right (right to left where the language is written so), with a line of one point between, each in half the width. With no room it draws the page in use alone (§3.4). There is room when each page would be at least 320 points wide (D12): the window says how wide its place for pages is (what is left of it beside a sidebar), and the model says whether two fit. Each page keeps its place in the window as the one in use changes, and as a split is made of the page there was: its web view is not taken out of the window and put back.
- **The page in use** has a frame in the accent colour, two points wide (D9). The other has none. Both pages give up the frame's width on every side, so that neither changes its size as the frame goes from one to the other. The bars above (the address field, back and forward, the Guard mark, find, zoom) are of the page in use, as the core says them.
- **A press in a page** makes it the one in use, and does in the page what it does (D10): one press on a link in the other page follows the link, and the bars are that page's from then. The window hears the press and takes nothing from it: on a Mac any button of the mouse going down in the page, and on nothing drawn over it (what is offered under the address field is); on a touch screen a tap. Scrolling the other page does not make it the one in use.
- **The keyboard, on a Mac, follows the page in use** when a page has it (D13): after another tab of the split is chosen in the row, or by a key, what is typed goes to the page that has the frame. It is taken from nothing that is no page (the address field), and never from a page that was just pressed in: that page has the keyboard a moment before the core says it is the one in use.
- **A page that has nothing to draw** (an empty tab, a load that failed, a page still on its way) and is not the one in use: its place says what the tab is, by its title, or else its site, or else the words for a tab with no page, as faintly as the name of a tab that is asleep. Pressed, it is the one in use, and is drawn as a tab in use is: the empty tab's words, the failed page with its buttons.
- **Commands.** In the command bar: "Split View" (`split.open`), where there is room and the tab in front is of no split, which opens an empty tab beside it with the keyboard in the address field; "Close Split" (`split.close`), where the tab in front is of one, room or no room. On the Mac, one item of the View menu under the layout's, with those two names, grey where it can do neither. Neither has a key yet (keys since: [094](094-keys-for-split-view.md)). An undo names them: "Undo Split View", "Undo Close Split".
- **In the row,** a tab of a split has a small mark of two panes after its name (D11), and is said to a screen reader to be "In Split View". A Favourite's tile has no room for a mark: it is said in words alone. The tabs of a split are not drawn joined: they keep their places (§3.1), and need not be beside each other.
- **An iPhone** draws no split and offers neither command (D5). It is told by its window and never by the device: upright, the window is narrower than two pages; on its side it is a short window, by the system's own class for it, and a short window has no room for two pages under its bars, however wide. An iPad's window is never short; made narrow beside another app, it is too narrow, and shows the page in use.

### 3.6 What Android draws (step 3)

What §3.5 says, in Android's own parts; where it differs, it says so.

- **Side by side** where each page would be at least 320 dp wide, with a line of one dp between; with no room, the page in use alone. The window says how wide its place for pages is, and whether it is a short one: under 480 dp tall, which is the system's own line for a short window, and a phone on its side. A phone upright is too narrow.
- **The page in use** has the frame, two dp wide; both pages give up its width.
- **A tap in a page** makes it the one in use, and is the page's all the same: the place a web view is in sees each touch as it is handed down to the page, takes none, and says a tap by the system's own measure of one. Scrolling the other page does not make it the one in use, as on an iPad; nor does a press that is held. A link's menu ([018](018-link-in-new-tab.md)), which is the shell's own on Android, is of whichever page of the window was pressed in, in use or not, and is put away when the window no longer shows that page.
- **A page that has nothing to draw** and is not in use says what its tab is called; pressed, it is the one in use.
- **Commands:** "Split View" and "Close Split" in the command bar, each where it can be done. No key, and nothing in a menu (keys since: [094](094-keys-for-split-view.md)). An undo names them.
- **In the row,** the mark after a tab's name, and "In Split View" said of it.
- **A phone** draws no split and is offered none.
- **The keyboard** (D13) is the Mac's: on Android nothing follows the page in use but what follows a tab that comes in front now.

The emulator here is a phone, where no split is drawn: a split is drawn on the JVM at a tablet's width, as the sidebar is ([043](043-the-sidebar.md)), and once, by hand, on the emulator told it is as wide as a tablet (§7).

## 4. The contract

**1.73, as built** (within v1 it only adds):

- **In a row's tab** (`TabSummary`): `split_id`, the number of the split the tab is of, which the tabs shown together share and no other tab of the row has; 0 for a tab of none. The same from one snapshot to the next while the split lasts (and another after a quit).
- **In the window's snapshot** (`WindowSnapshot`): `panes`, the pages the window shows side by side, in the order they are drawn, the one in use among them. Empty when the tab in front is of no split: the window then shows its tab in front as it always has, and a shell that knows nothing of splits draws what it drew. Each `Pane` says its tab, its web view, its title, its load state, and its address as the field would show it (a page whose certificate was gone on past is never said to be secure, in a pane as in the field): what a page needs to be drawn and marked, and no more. Everything else a window says of a page (find, zoom, a prompt, Guard) it says of the tab in use, as now.
- **`SplitTab { tab_id, beside_tab_id }` → `SplitMade { split_id, tab_id }`:** makes a split of a tab and another of its row, the other drawn after it, and the tab comes in front. With no other named, an empty tab is opened after the tab, among the tabs that are no Sites, and is the one in front (D6). The answer names the split and the tab in front. Refused: `tab.unknown` (its field says which of the two), `split.same_tab`, `split.another_row`, `split.already` (either is of a split: two pages are the most, D2). What is refused opens no tab.
- **`EndSplit { tab_id }`:** ends the split a tab is of. The tabs stay; the one in front stays in front. Refused: `tab.unknown`, `split.none`.
- **`WindowSnapshot.undo_arrangement`** names two more kinds: `split.made`, `split.ended`.
- Bringing a tab in front, closing, moving and undoing are the requests there were.

**The store, version 20:** two columns of a saved tab, `split` (the split's place among its row's, from one) and `split_place` (where the tab is drawn in it, from one); nought and nought for a tab of none, which is every tab an older store has.

## 5. In what order

1. **The core,** in three parts, each tested with `FakeShell` before the next:
   - **1a. A split in the row:** the model (which tabs are shown together), the two requests, what bringing a tab in front and closing one do to a split, and what the snapshot says. The contract.
   - **1b. In sight:** every tab of the split that is shown counts as in sight wherever the core goes by the tab in front: it is woken when the split is brought back, does not sleep or get tidied for being out of use, and its state is kept when the split leaves the window (§3.2).
   - **1c. Kept:** undo (a split made or ended is an arrangement of the row, 044), and the session and the store (a split is there after a quit).
2. **The Mac and the iPad:** two web views side by side, the one in use marked, and the commands; the adapter suite is not touched (a page is a page). Pictures of a window with a split.
3. **Android** (a tablet's width; a phone shows one).
4. **The gate.**

Each step is small enough to be tested by itself: the core's first, whole, before any shell draws anything.

### 5.1 Step 1, as built

**The model** (`wt-app`). A row has its splits: each a number and its tabs in the order they are drawn. The tabs a row shows are the tab in front and, when it is of a split, the others of that split. Everything that went by the tab in front to say what is in sight goes by those: which tabs are woken, which do not sleep (053) and are not tidied (049), whose state is asked for as they leave the window (051), and which Site of a shut Group is drawn in the row all the same (041). A tab leaves a row in two places, where a tab is closed and where a closed Site sleeps, and in both it leaves its split.

**What the tests hold** (`wt-app`, 21, with the scripted shell; `wt-store`, 1).
*A split in the row* (`split.rs`, 13): two tabs of a row, which need not be next to each other, are shown side by side whenever either is in front, each in its own web view at its own address, in the order they were named; the row says the split of each by a number; a tab of no split brought in front is shown alone and the split is as it was; none of it loads a page or destroys a web view. With no other named an empty tab is opened after the tab and is in use; beside a Site, it is the first of the tabs that are no Sites. What is no split is refused, by its code and its field, and changes nothing. Ending a split leaves its tabs and the one in front. Closing a tab of a split ends it, and the other is in front, and not the tab after; closing the other leaves the one in use; a closed Site sleeps, leaves its split, and the tab it was shown with is in front. Two splits of a row are each their own, and a step along the row goes from tab to tab. A Site of a shut Group is drawn in the row while it is shown in a split, and not after. A pane never shows as secure a page whose certificate was gone on past. A private window's tabs, and the tabs of a row its window is not showing, are split as any. A tab chosen while typing in a split's empty tab is shown in its place; a tab of a split is not; brought in front any other way, a tab takes nobody's place. A split made or ended is undone as any arranging is; one whose tab has gone since is not brought back; another thing done and undone leaves a split alone.
*In sight* (`split_in_sight.rs`, 4): no tab of a split that is shown sleeps, and one out of sight sleeps in all its tabs, each by its own time; a split brought back wakes all its tabs, and one made with a sleeping tab wakes it; a tab's state is asked for when its split leaves the window and not while the one in use changes within it; a tab shown beside the tab in front is not tidied.
*Kept* (`split_kept.rs`, 4, over a store on disk): a split that was shown is shown again after a quit, in the order it was drawn, with both its pages loaded and the others asleep; one that was out of sight comes back out of sight, and wakes in both when it is shown; one that was ended, or lost a tab, is none; what a meddled store says of a split of one tab is none, and of three, the first two.
*The store* (`wt-store`, 1): a tab says its split and its place in it; a store from before has none, and can keep one once it is opened.

**Broken on purpose** (2026-11-30): 51 changes, each of which fails a test. What is shown together, and what leaving a split does (5); a row made from what the store kept (5); what is in sight, for sleep, kept state and tidying (4); what the session says of a split (3); undo (5); making a split (9) and ending one (2); a tab chosen while typing (3); closing a tab and a Site (4); what a window is told (4); the requests (5); the store's two columns (2). Before they were run, two things were taken out for changing nothing a test could see, a split being of two: which of several tabs is "beside" one that leaves, and a check that a tab chosen while typing is of the row of the empty tab it replaces, which it always is. One test was made to tell more: that the tab a closed Site was shown with comes in front, where the tab after the Site would have been the same tab.

### 5.2 Step 2, as built

**The model** (`WTUI`, `SplitModel.swift`). The window's model keeps the panes the core says, and two things the window says of itself: how wide its place for pages is, and whether it is a short window. From those: whether the tab in front is of a split (the core says two pages or more, the tab in front among them), whether there is room, which pages are drawn and how (a web view; the failed page or the empty tab's words, for the one in use; a name, for another that has nothing to draw), and what "Split View" and "Close Split" ask of the core (`SplitTab` with no other tab named; `EndSplit`). The page in use is drawn from what the core says of the tab in front, as it is when it is alone.

**The view** (`Pages.swift`). The window's pages in a row, each in a place that is its own by where it is drawn and not by its tab, so that a place keeps its web view as the one in use changes. The window's other parts (its bars, its sheets) are as they were: they speak of the tab in front.

**The web view's place** (`WebViewHost.swift`). It says a press that begins in its page: on a Mac it hears the window's mouse-down events and asks the window what was pressed, so that a press on something drawn over the page is not the page's; on a touch screen a tap recogniser that takes nothing from the page's own. On a Mac it gives the page in use the keyboard when another page of the window has it (D13). And it takes away only a web view that is still in it: with two places in a window a web view can go from one to the other, and the place it left must not take it out of the place it went to.

**The commands, the undo, the row:** `CommandBarModel.swift` (`split.open`, `split.close`), `WindowCommands.swift` (the Mac's View menu), `TreeUndoModel.swift` (the two kinds' words), `TabParts.swift` and `TabStrip.swift` (the mark, and what is said). The words are `split.open`, `split.close`, `split.said`, `undo.split.made` and `undo.split.ended` in `Localization/strings.json`.

**The design catalogue** ([004](004-design-catalogue.md)) has two more states of the window, each wide enough for two pages: two pages side by side, the one in use with its frame and the other a page that is on its way and says its name; and a split just made, the page there was and the empty tab in use beside it.

### 5.3 Step 3, as built

Android's shell has the same parts as Apple's, in its own words. **The model** (`Split.kt`, and the panes and the two requests in `BrowserModel.kt`): whether the tab in front is of a split, whether there is room (by what the window says of its width in dp and of being short), which pages are drawn and how. **The pages** (`Split.kt`): a row of places, each its own by where it is drawn, the frame a border round the one in use, and both padded by its width. **The web view's place** (`WebViewHost.kt`): a frame that hands every touch down to the page as before and gives each to the system's own detector of gestures on the way, which says a tap. **A link's menu** is of a page the window shows, and no longer only of the one in front. **The command bar, the undo, the row:** `CommandBar.kt`, `TreeUndo.kt`, and the tab's chip in `BrowserWindow.kt`, with a mark drawn for it (`ic_split.xml`). **The catalogue** has the two states, pictured at a phone's width (the page in use alone, the marks in the strip) and at a tablet's.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A split is tabs of the row shown together, each still a tab | Everything a tab is and can have done to it holds, with nothing new to learn or to build twice: sleep, restore, Guard, zoom, undo | A split as one thing in the row with pages inside it (as Arc has it): tidier to look at, and every command needs a second meaning |
| D2 | Two first; the model allows more | Two is what is asked for nine times in ten, and three is a matter of drawing | Three from the start |
| D3 | Half and half | A divider that moves is a control with its own states to keep and restore | A divider that moves, kept with the split |
| D4 | A link opened in a new tab from a split takes the window, as from any tab | It is what the same press does everywhere else | It opens in the other half, taking the place of what was there: quicker for reading through a list of links, and it throws a page away with no asking |
| D5 | A phone shows no split, and offers none; a narrow window shows the page in use | There is no room, and a split made on a tablet is not on the phone (nothing is shared between devices yet). A phone is told by its window, never by the device (§3.5) | One page over the other on a phone |
| D6 | "Split View" opens an empty tab beside the tab in front | The second page is most often one that is not open yet; and an empty tab already knows how to become any page | Ask which open tab to put beside it; or put the last tab used there |
| D7 | Closing one tab of a split leaves the other in front, whichever was in use | The page that is left is the one the person is looking at | The tab after it in the row comes forward, as when any tab in front is closed |
| D8 | A tab chosen while typing in a split's empty tab is shown in the empty tab's place | "Split View" opened the empty tab to become a page beside the other; that the page was open already should not undo the split the person asked for | The chosen tab comes in front alone, and the split ends with the empty tab: what a choice made while typing does in any row |
| D9 | The page in use has a frame in the accent colour, two points wide | It is seen at a glance from across the window, and costs the page two points | A line along its top edge only. Or the other page dimmed: which makes a page that is being read harder to read |
| D10 | A press in a page makes it the one in use, and does what it does in the page | One press, not two: a link in the other page is followed when it is pressed | The first press only chooses the page |
| D11 | A tab of a split has a small mark in the row, and the tabs are not drawn joined | They keep their places in their parts of the row (D1), and need not be beside each other | Drawn as one wide tab, which needs them beside each other, and so a split of a Site and a tab cannot be |
| D12 | There is room for a split when each page would be at least 320 points wide | The width of the narrowest phone, which pages are made to fit | Another width; or always split, however narrow |
| D13 | On a Mac the keyboard follows the page in use, when a page has it | A key typed after ⌃Tab or a press on the other tab would otherwise go to the page that is no longer marked: the frame says one page and the keys go to the other | The keyboard stays where it was until a page is pressed in |

## 7. Tests

With each step: §5.1 (the core), and here the Mac and the iPad (step 2).

**The model, against a scripted core** (`SplitModelTests`, 6). A window draws the pages the core says, in its order, the one in front marked as in use, where each has 320 points and the line its one; a point narrower it draws the page in use alone and the split is as it was; a short window has no room however wide; three pages need room for three. What is no split (pages without the tab in front among them; one page) is drawn as one page. A page beside the one in use that has no web view, or whose load failed, says what it is by its title, else its site; one that is loading in a web view is drawn. The page in use is drawn from what the core says of the tab in front: the failed page, the empty tab's words, its web view. "Split View" asks the core for a split of the tab in front with no other tab named, where there is room and no split, and not before the window is open; "Close Split" asks for the split to be ended, room or no room; the one command with two names does the one there is. The command bar offers each where it can be done, and a narrow window neither. An undo names a split made and one ended; the row says "In Split View" of a tab of one, after what the tab is and before what it is doing.

**The window, with a real engine's web views** (`SplitPagesTests`, 3 on the Mac, 2 on the iPhone simulator). A window told of two pages has both in it, side by side in the order said, as wide as each other to the point, with the frames' and the line's width between and nothing else lost. A press in the page in use asks nothing; one in the other asks the core to bring its tab in front; one in the window's bars, or in another window at the same place, asks nothing. The frame's colour is counted in the picture of the window (a frame two points wide is less of a picture than the pictures' tolerance lets through, [004](004-design-catalogue.md)): round the page in use and nowhere round the other, and round the other once the core says that one is in use; round nothing where a page is alone. When the one in use changes, each web view stays in the place it had; and on the Mac the keyboard, which the first page had, is the other's. A press on what is offered under the address field, where it is drawn over the second page, is no press in that page; under it, it is (the Mac). A window a point too narrow has the page in use alone, at all its width, and the other is not in the window.

**The web view's place** (`WebViewHostTests`, 3 more: one on both systems, two on the Mac). A place takes away only the web view that is still in it. The keyboard follows the page in use when a page has it; a page that was just pressed in keeps it though the window is drawn again; it is taken from nothing that is no page, nor from a field of the window's. A place that is in use has the keyboard from another page when its web view comes, and when it comes into the window; a place out of use never takes it.

**Pictures** (`CatalogueSnapshotTests`): the two states of §5.2, light and dark, on each system. Looked at.

**The app, in fake mode, with the real core and the real engine** (`SplitTests`, one test). On the Mac: "Split View" found by its words in the command bar opens an empty tab beside the page, both tabs say they are of a split, and the page there was is still shown, before the empty tab. A press in the first page on words that are no link makes it the one in use, and the empty tab's place says "New Tab"; pressed, the empty tab is in use again, and an address typed (the keyboard is in the field) loads beside the first page: two web views, side by side, and Apple's accessibility audit of the window passes. One press on the link in the page that is not in use follows the link and makes that page the one in use; the other page is not loaded again. "Close Split" in the View menu leaves the page in use alone and both tabs; "Undo Close Split" in the Edit menu brings both pages back, with nothing loaded; closing a tab of the split leaves the other. On an iPhone the same test finds that "split" offers no command, and that another command's words do. **On the iPad simulator** (iPad Pro 11-inch (M5)), once, by hand, outside the gate, on 2026-11-30: the same test by touch, with "Close Split" found by its words and the undo in a tab's own menu. It passed, the audit of the window with two pages in it included. A tap on words of the page that was not in use made it the one in use, and a tap on its link followed the link and did the same: the only test there is of the tap.

**Broken on purpose** (2026-11-30): 58 changes to the shell's part, each of which fails a test: 53 the package's tests on the Mac, and 5 the app's UI test on the Mac, which alone can see them. What a split is and whether there is room (9); what the two commands ask, and when (8); which pages are drawn and how (10); the command bar, the undo's words and what the row says (7); the view: the frame, the room given to it, the line, the width the window says, a press that asks (9, one of them by the app's test: the press on a page's place); the web view's place: what it takes away, the keyboard, a press in another window and on what is drawn over a page (11); and by the app's test alone, a left press that is not heard and the Mac's menu item (its name, when it is grey, what it does: 4). One was missed at first, a frame drawn round a page that is alone, and has a test now. Two did not compile as first written and were written again. Not broken, there being no test that could tell: the tap on a touch screen (the iPad run above is all there is); the mark's picture in the row (it is smaller than the pictures' tolerance; what is said of the tab is tested); and that a page which has the keyboard already is not given it again.

### 7.1 Android (step 3)

**On the JVM, against a scripted core and drawn by Compose** (`SplitTest`, 12). The model's tests are the Mac's, in dp: which pages are drawn and how, when two have room, a short window, three pages, what is no split, what the two commands ask and when, what the command bar offers, the undo's words. A link's menu is of whichever page the window shows was pressed in, and of no other; it stays while that page is shown, whichever is in use and whatever else the core says meanwhile, and is put away when the window no longer shows the page; with no room, a press in the page beside is not the window's. Drawn at a tablet's width: the page in use as a page with the frame, the other after it saying what it is, as tall and as wide to the dp, the page set in by the frame's width and the two apart by twice that and the line; each tab of the split says so and has the mark; the place, pressed, asks for its tab, and is then drawn as a tab in use is, with the frame. A tap in a page, as its place says one, asks nothing in the page in use and asks for the other's tab in the other; and the other way about once the core says so. At a phone's width: the page in use alone, no frame, no split offered. A phone on its side says it is short, is wide enough for two, and draws one. A wide window says its width, and is offered a split.

**The web view's place** (`WebViewHostTest`, 1 more). Touches given to a place as the system gives them: a tap is said, and the page under it had the touch down and up; a touch that moves further than a tap may is no tap, and the page had every part of it; a press that is held is no tap; with nobody to tell, a tap is the page's alone.

**Pictures** (`CatalogueSnapshotTest`, 2 more tests and 8 pictures): the two states at a tablet's width, light and dark, and the same two at a phone's width among every state of the window. Looked at.

**On the emulator** (`AppSplitTest`, 1). As it is, a phone: the list offers another command for its words, and for "split" offers nothing of a split. **With the emulator told it is as wide as a tablet** (its density changed by hand to 200, which makes its window 864 dp wide, and put back afterwards), once, on 2026-11-30, outside the gate: "Split View" by its words opened an empty tab beside the page, both tabs said so, an address typed loaded beside the first page, a tap in each page of two real WebViews made it the one in use and loaded nothing, and "Close Split" left the page in use with both tabs. It passed; and, so as to know that it was this part that ran, it was run once more with a failure put at its end, which failed there, and was taken out again.

**Broken on purpose** (2026-11-30): 51 changes to Android's part, each of which fails a JVM test. What a split is and whether there is room, the short window among them (10); what the two commands ask, and when (7); which pages are drawn and how (10); what the window says of itself, the frame, the room given to it, the line, a tap and a press that ask (8); the web view's place: that it sees touches, that only a tap is one, that the page has them, that it is told whom to tell (4); a link's menu (4); the command bar, the undo's words, what the row says and its mark (8). None was missed. Not broken, there being no test that could tell: that the picture of a page as it was (059) is over the page in use alone.

## 8. What is not verified

- **A tablet:** none. Android's split is drawn on the JVM, and ran once on an emulator that is a phone told it is wider; the suite that is run each time has the phone's half of that test. Nothing but the next such run by hand keeps the other half true.
- **Android's real WebViews side by side** past that one run: two pages drawing, scrolling one while the other is in use, a link's menu in the page beside (the model's rule is tested; the menu was not opened there on a device).
- **A foldable,** and a window resized by the system (split screen, a free-form window): the rule is the window's own width and height, and was tried at fixed sizes.
- **An iPad, and an iPhone:** simulators only. The iPad's simulator ran the app's test once, by hand, outside the gate: nothing but the next such run keeps it so. A tap in a page is tested by that run alone; the package's tests on the iPhone simulator call what the tap calls.
- **A phone on its side:** the model's rule is tested (a short window has no room); no simulator was turned. A large iPhone on its side is as wide as two pages, and is kept from a split by being short.
- **A window made narrow and wide by hand,** on a Mac and on an iPad beside another app: the model is tested at each width, and the window at two fixed widths.
- **Right to left:** the row of pages runs the way the language is written, by the system's own doing; not run.
- **The keyboard on an iPad** stays where it was when the other tab of a split is chosen in the row (D13 is the Mac's). **A page in use whose load failed,** or that is still to come: the keyboard stays in the other page until something is pressed.
- **A screen reader:** which page is in use is said by the row (the tab in front is the selected one, and each tab of a split says it is of one) and not by the pages. Not listened to.
- **The mark in the row:** looked at in the pictures; no test would notice it gone.
- **A tab that slept, beside the one in use:** its place is empty until its page has loaded. The picture of a page as it was (059) is the tab in front's alone.
- **What it costs:** two pages drawing at once, and every press in a window being looked at by each page's place. Not measured.
- **Find, zoom, a prompt, Guard's panel, in a split:** each is the page in use's, as the core says them, and is drawn where it was; none was tried with two pages but by the address field and the row.
- **Three pages:** the model holds its splits as lists, and nothing makes one of more than two. What comes in front when a tab of three is closed is not said yet.
- **A tab moved to another Space or window:** no request moves one (§3.1 says what is to happen when one does).
- **A row of thousands with many splits:** not measured. The plan's budget for telling a change to a row of 200 was measured again with this in (`Tools/test.sh budgets`, a release build on this Mac: a median of 0.18 ms), and holds; that row has no split in it. The split of each tab is found in one pass; whether a Site of a shut Group is shown beside the tab in front is asked only of such Sites.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.73, the store's version 20.
- [x] The Mac and the iPad (step 2): what §3.5 says, with the tests of §7. The iPad on its simulator, by hand.
- [x] Android (step 3): what §3.6 says, with the tests of §7.1. A tablet's width on the JVM, and once by hand on the emulator.
- [x] The gate, over the whole: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1049, and the strings tool's 24), `unit` (572 on the Mac), `build`, the Mac's UI suite (84), `ios` (549 on the iPhone simulator), the iPhone's UI suite (73), `android` (651 and 43 on the JVM) and `android-device` (267 on the emulator).
- [x] The gate over the Mac's and the iPad's part: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1049, and the strings tool's 24), `unit` (572 on the Mac), `build`, the Mac's UI suite (84), `ios` (549 on the iPhone simulator), the iPhone's UI suite (73), `android` (636 and 43 on the JVM) and `android-device` (266 on the emulator).
- [x] The gate over the core: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1049, and the strings tool's 24), `unit` (560 on the Mac), `build`, the Mac's UI suite (83), `ios` (540 on the iPhone simulator), the iPhone's UI suite (72), `android` (636 and 43 on the JVM) and `android-device` (266 on the emulator). The Mac's UI suite was run twice: the first time one test failed, one that fails now and then and is recorded in [041](041-groups.md) §9; run again whole on the same commit, all 83 passed.
