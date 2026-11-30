# 084 — Split view (W5)

| | |
|---|---|
| **Status** | **The core's part is built; no shell draws a split yet.** Two pages side by side in one window. The core knows which tabs of a row are a split, which of them the window's controls act on, what becomes of a split when its tabs are closed, slept, tidied or restored, undoes a split made or ended, keeps a split across a quit, and tells a shell what to draw: all through the contract (1.73), tested with the scripted shell. How a split is drawn and made by hand (the divider, the mark of the page in use, dragging a tab to a side) is each shell's design, and is contested: of that, only what cannot be done without is to be built at first (two pages drawn side by side, and commands in the command bar). The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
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

- **Three pages** on a wide window: the model is made for more than two, and two are built first (D2).
- **A divider that moves:** half and half first (D3).
- **Dragging a tab to a side of the window, and dropping a link on one:** each shell's own, and W5's later work on drag and drop.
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

### 3.5 What the Mac and the iPad draw (step 2, designed; not built)

Only what cannot be done without. Each line that is a choice is in §6.

- **Side by side.** A window that is told its panes, and has room for them, draws them in the order it is told, left to right (right to left where the language is written so), with a hairline between, each in half the width. With no room it draws the page in use alone (§3.4): there is room when each page would be at least 320 points wide (D12).
- **The page in use** has a frame in the accent colour, two points wide (D9). The other has none. The bars above (the address field, back and forward, the Guard mark, find, zoom) are of the page in use, as the core says them.
- **A press in a page** makes it the one in use, and does in the page what it does (D10): one press on a link in the other page follows the link, and the bars are that page's from then.
- **A page that has nothing to draw** (an empty tab, a load that failed, a page still on its way) and is not the one in use: its place says what the tab is, by its title or its address, quietly. Pressed, it is the one in use, and is drawn as a tab in use is: the empty tab's words, the failed page with its buttons.
- **Commands,** in the command bar, and on the Mac in the menu the layout's commands are in: "Split View", where there is room and the tab in front is of no split, which opens an empty tab beside it with the keyboard in the address field; "Close Split", where the tab in front is of one. An undo names them: "Undo Split View", "Undo Close Split".
- **In the row,** a tab of a split has a small mark of two panes (D11). The tabs of a split are not drawn joined: they keep their places (§3.1), and need not be beside each other.
- **An iPhone** draws no split and offers neither command (D5).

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

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A split is tabs of the row shown together, each still a tab | Everything a tab is and can have done to it holds, with nothing new to learn or to build twice: sleep, restore, Guard, zoom, undo | A split as one thing in the row with pages inside it (as Arc has it): tidier to look at, and every command needs a second meaning |
| D2 | Two first; the model allows more | Two is what is asked for nine times in ten, and three is a matter of drawing | Three from the start |
| D3 | Half and half | A divider that moves is a control with its own states to keep and restore | A divider that moves, kept with the split |
| D4 | A link opened in a new tab from a split takes the window, as from any tab | It is what the same press does everywhere else | It opens in the other half, taking the place of what was there: quicker for reading through a list of links, and it throws a page away with no asking |
| D5 | A phone shows no split, and offers none; a narrow window shows the page in use | There is no room, and a split made on a tablet is not on the phone (nothing is shared between devices yet) | One page over the other on a phone |
| D6 | "Split View" opens an empty tab beside the tab in front | The second page is most often one that is not open yet; and an empty tab already knows how to become any page | Ask which open tab to put beside it; or put the last tab used there |
| D7 | Closing one tab of a split leaves the other in front, whichever was in use | The page that is left is the one the person is looking at | The tab after it in the row comes forward, as when any tab in front is closed |
| D8 | A tab chosen while typing in a split's empty tab is shown in the empty tab's place | "Split View" opened the empty tab to become a page beside the other; that the page was open already should not undo the split the person asked for | The chosen tab comes in front alone, and the split ends with the empty tab: what a choice made while typing does in any row |
| D9 | The page in use has a frame in the accent colour, two points wide | It is seen at a glance from across the window, and costs the page two points | A line along its top edge only. Or the other page dimmed: which makes a page that is being read harder to read |
| D10 | A press in a page makes it the one in use, and does what it does in the page | One press, not two: a link in the other page is followed when it is pressed | The first press only chooses the page |
| D11 | A tab of a split has a small mark in the row, and the tabs are not drawn joined | They keep their places in their parts of the row (D1), and need not be beside each other | Drawn as one wide tab, which needs them beside each other, and so a split of a Site and a tab cannot be |
| D12 | There is room for a split when each page would be at least 320 points wide | The width of the narrowest phone, which pages are made to fit | Another width; or always split, however narrow |

## 7. Tests

With each step: §5.1 (the core).

## 8. What is not verified

- **Any shell:** no shell draws a split, and none asks for one. What the core says has been read by the scripted shell alone.
- **Three pages:** the model holds its splits as lists, and nothing makes one of more than two. What comes in front when a tab of three is closed is not said yet.
- **A tab moved to another Space or window:** no request moves one (§3.1 says what is to happen when one does).
- **A row of thousands with many splits:** not measured. The plan's budget for telling a change to a row of 200 was measured again with this in (`Tools/test.sh budgets`, a release build on this Mac: a median of 0.18 ms), and holds; that row has no split in it. The split of each tab is found in one pass; whether a Site of a shut Group is shown beside the tab in front is asked only of such Sites.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.73, the store's version 20.
- [ ] The Mac and the iPad (step 2).
- [ ] Android (step 3).
- [ ] The gate, over the whole.
- [x] The gate over the core: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1049, and the strings tool's 24), `unit` (560 on the Mac), `build`, the Mac's UI suite (83), `ios` (540 on the iPhone simulator), the iPhone's UI suite (72), `android` (636 and 43 on the JVM) and `android-device` (266 on the emulator). The Mac's UI suite was run twice: the first time one test failed, one that fails now and then and is recorded in [041](041-groups.md) §9; run again whole on the same commit, all 83 passed.
