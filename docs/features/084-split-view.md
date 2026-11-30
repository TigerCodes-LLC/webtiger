# 084 — Split view (W5)

| | |
|---|---|
| **Status** | **Designed; nothing is built.** Two pages side by side in one window. The core's part is designed here to be built first: which tabs are a split, which of them the window's controls act on, what becomes of a split when its tabs are closed, moved, slept or restored, and what a shell is told to draw. How a split is drawn and made by hand (the divider, the mark of the page in use, dragging a tab to a side) is each shell's design, and is contested: of that, only what cannot be done without is built at first (two pages drawn side by side, and commands in the command bar). The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W5 of [000](000-master-plan.md) §9: "Split view". 000 §6.2: "Two pages side by side, three on a wide window. A split is saved with its Group" |
| **Contract** | **To come** (§4): which tabs of a row are shown together; the pages a window shows beside the one in use; the requests that make a split and end one |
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

### 3.2 In sight, and asleep

Every tab of a split that is shown is in sight: none of them sleeps for being out of use, and each is told it is shown, as the tab in front is. A split that is out of sight is out of sight in all its tabs, and each sleeps by its own time.

A split whose tabs are asleep when it is brought back wakes them all: each loads, or shows its picture until it has.

### 3.3 What a shell is told

The window's snapshot has the tab in use as it has the tab in front now, and beside it **the other pages the window shows**, in the order they are drawn, each with what a page needs to be drawn and no more: its web view, its title, whether it is loading, its address as the field would show it. The row's tabs say which split each is of, so that a strip or a sidebar can draw them as one.

A shell draws the web views it is told of, side by side, and marks the one in use. It decides nothing: which page is in use changes by a request (the one that brings a tab in front), as it does for any tab.

### 3.4 Where there is no room

A window too narrow for two pages (a phone; a window made narrow) is told the split all the same, and shows the page in use alone. Its other tab is one press away in the row. Nothing is lost by making the window narrow, and nothing is ended.

## 4. The contract

**To come, as designed** (the numbers are given when it is built; within v1 it only adds):

- **In a row's tab** (`TabSummary`): `split_id`, the number of the split the tab is of, which the tabs shown together share and no other tab of the row has; 0 for a tab of none. The same from one snapshot to the next while the split lasts.
- **In the window's snapshot** (`WindowSnapshot`): `panes`, the pages the window shows side by side, in the order they are drawn, the one in use among them. Empty when the tab in front is of no split: the window then shows its tab in front as it always has, and a shell that knows nothing of splits draws what it drew. Each pane says its tab, its web view, its title, whether it is loading, and its address as the field would show it: what a page needs to be drawn and marked, and no more. Everything else a window says of a page (find, zoom, a prompt, Guard) it says of the tab in use, as now.
- **`SplitTab { tab_id, beside_tab_id }`:** makes a split of a tab and another of its row, the other drawn after it. With no other named, an empty tab is opened beside it, and is the one in use (D6). Answered with the tab in use. Refused, by a code, for a tab there is none of, two tabs of different rows, and a tab that is of a split already.
- **`EndSplit { tab_id }`:** ends the split a tab is of. The tabs stay; the one in use stays in front.
- Bringing a tab in front, closing, moving and undoing are the requests there are.

## 5. In what order

1. **The core,** in three parts, each tested with `FakeShell` before the next:
   - **1a. A split in the row:** the model (which tabs are shown together), the two requests, what bringing a tab in front and closing one do to a split, and what the snapshot says. The contract.
   - **1b. In sight:** every tab of the split that is shown counts as in sight wherever the core goes by the tab in front: it is woken when the split is brought back, does not sleep or get tidied for being out of use, and its state is kept when the split leaves the window (§3.2).
   - **1c. Kept:** undo (a split made or ended is an arrangement of the row, 044), and the session and the store (a split is there after a quit).
2. **The Mac and the iPad:** two web views side by side, the one in use marked, and the commands; the adapter suite is not touched (a page is a page). Pictures of a window with a split.
3. **Android** (a tablet's width; a phone shows one).
4. **The gate.**

Each step is small enough to be tested by itself: the core's first, whole, before any shell draws anything.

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

## 7. Tests

To be written with each step.

## 8. What is not verified

- **Everything:** nothing is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] The Mac and the iPad (step 2).
- [ ] Android (step 3).
- [ ] The gate.
