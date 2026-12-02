# 090 — A tab moved to another Space (W2, after 089)

| | |
|---|---|
| **Status** | **The core is built (step 1); no shell offers it yet.** The core moves a tab to another Space: with the same logins its page goes with it, and with other logins it arrives asleep at its address and its web view is closed. |
| **Phase** | W2 of [000](000-master-plan.md) §9; 000 §5.6's "Moving a Site between Spaces with different logins reloads it under the new ones, and says so" |
| **Contract** | **1.80** (§4): a tab moved to another Space |
| **Builds on** | [024](024-several-spaces.md): a tab is in the Space it was opened in, and in no other. [039](039-sites.md), [041](041-groups.md), [042](042-favourites.md): Sites, with their Groups and Favourites. [045](045-moving-in-the-row.md): a tab moved within its row. [053](053-a-tab-sleeps-by-itself.md): a tab asleep at its address. [084](084-split-view.md): tabs shown side by side |
| **Last updated** | 2026-12-01 |

## 1. User story

A link from a friend opened in "Home", and it is about work. I open the tab's menu, choose "Move to Space", and then "Work". The tab is gone from Home's row and is the last of Work's. Work has its own logins: the menu said so, under Work's name, and when I go to Work and look at the tab, its page loads there, as whoever I am at work.

## 2. What is in it, and what is not

**In:**

- **A tab is moved to another Space,** in its window: out of the row it is in, and to the end of the other Space's. A tab that is no Site goes among the tabs; a Site goes among the Sites, as a Site.
- **Where the two Spaces have the same logins, its page goes with it,** alive, as it is.
- **Where they have other logins, its page does not:** the web view is closed, and the tab arrives asleep at the address it showed. It loads when it is next looked at, under the logins of the Space it is now in. **The menu says so** beside each Space that has other logins, before the choice is made.
- **The window stays where it is.** The row the tab left shows the tab that a closed tab would have left in front; an empty tab, where it was the only one.

**Not in, each with why:**

- **A Site's Group, and its place among the Favourites.** A Group is its Space's; a Favourite is one of its row's few. A Site moved is a Site in no Group, and no Favourite: it can be put in either where it now is.
- **Undo.** The line of things to undo is a Space's ([044](044-undo-for-the-tree.md)); a move between two is neither's. Moved back by hand, the tab is back.
- **Moving a whole Group,** or several tabs at once.
- **Dragging a tab onto a Space.** There is no place to drop it yet: the list of Spaces is a sheet.
- **A private window:** nothing leaves it for a Space, and nothing of a Space is moved into it.
- **Moving to another window.** A tab goes to the same window's row of the other Space.

## 3. The rule

### 3.1 Which tab, to which Space

Any tab of a Space, to any other Space there is. A tab of a private window is refused, and so is a move to the Space the tab is in already (it is where it was asked to be: answered as done, with nothing changed).

### 3.2 What goes with it

| | Same logins | Other logins |
|---|---|---|
| Its page | Goes with it, alive: nothing is loaded again | Does not: the web view is closed. The tab is asleep at the address it showed, with its title |
| Its way back and forward | With the page | Left behind: the tab starts again at its address |
| A state kept for it while it slept ([051](051-a-tabs-kept-state.md)) | Goes with it | Dropped: it was made under the other logins |
| What its page was asking the person (a permission, a sign-in) | Goes with it | Goes with the page |
| A download it started | Comes on: it is its logins', not the tab's | The same |

A **Site** keeps its home and its name. A tab **shown beside another** ([084](084-split-view.md)) leaves that showing, as a closed one does.

### 3.3 Where it lands

At the end of the other Space's row in the same window: a tab after the last tab, a Site after the last Site that is in no Group. Where the window has not shown that Space in this run, its row is made first, as when the window is shown it; the tab is then its last. It is not brought in front there: the tab that was in front of that Space still is.

### 3.4 What the window shows

The Space it showed. In the row the tab left, what closing it would have left in front: the tab it was shown beside, else the tab that opened it, else the next, else the one before; and an empty tab where the row would have none.

### 3.5 What is refused

`tab.unknown`; `space.unknown`; `tab.private` (a private window's tab).

## 4. The contract

**1.80, as built.**

- **`MoveTabToSpace { tab_id, space_id }`** → `Ack`, or a code of §3.5. The models have changed when the request's function returns; what it waits for is the shell closing the web view (other logins), and the loading of a sleeping tab that came in front in the row the tab left.
- `SpacesPage` already says which Spaces share logins (`SpaceSummary.logins`): a shell knows from it which Spaces to mark.
- Nothing new is asked of a shell: a web view that does not come is closed with `WebViewDestroy`, as a closed tab's is.

**As built, beyond §3:**

- **A tab's time out of sight ([049](049-tidying-temporary-tabs.md)) begins again where it arrives.** A tab that was out of sight for a day in a Space that tidies after a month is not tidied at once by a Space that tidies after twelve hours.
- **A download that waited for an answer in a page that did not come is stopped,** as when its tab is closed: there is nobody to ask. With the same logins it waits on, with its page.
- **A page that came with its tab is under Guard as its new Space says** ([067](067-guards-switches.md)): the switches are told which web view is whose with the change.
- **An empty tab arrives empty,** whatever the logins: it has nowhere to wake.
- **The state kept for a tab ([051](051-a-tabs-kept-state.md)) is dropped with the page,** with other logins: a tab that was asleep already arrives asleep at the same address, and wakes there anew.

## 5. In what order

1. **The core:** the model's move, with the page or without it; the request; the scripted engine.
2. **The shells:** "Move to Space" in a tab's menu, with the Spaces and the mark of other logins.
3. **The gate,** after each.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | With the same logins the page goes with the tab, alive | Nothing about the page has changed: loading it again would lose what was typed in it, for no reason | Always arrive asleep: one path, and a page lost |
| D2 | With other logins the tab arrives asleep at its address, and loads when looked at | The plan's "reloads it under the new ones". Asleep, because the window does not show it: a page nobody looks at is not loaded | Load it at once, behind: a page fetched under new logins before anyone asked to see it |
| D3 | Its way back and forward is left behind with other logins | Pages reached while signed in as somebody else are not this Space's to go back to | Keep it: a "back" that leads to a page of another account's |
| D4 | The menu says "other logins" beside each such Space, before the choice | The plan's "and says so"; said before, it can still be declined | Say it after, in a notice that goes away |
| D5 | The window stays on the Space it shows | The person was looking at this Space; the tab was the thing sent away | Follow the tab: the window jumps to another Space on a menu's press |
| D6 | A Site arrives as a Site in no Group, and no Favourite | Groups and Favourites are the other Space's own | Make a Group of the same name there; keep it a Favourite while there is room |
| D7 | It lands last in its part of the row, and not in front | The least surprise in a row nobody is looking at | First; or in front |
| D8 | No undo in the first cut | The undo line is a Space's | A line of the window's |
| D9 | In a tab's own menu, under "Move to Group" | It is the same kind of thing, for the same tab | The command bar; dragging |

## 7. Tests

**The core** (`Core/crates/wt-app/tests/space_move.rs`, ten, through the contract against the scripted engine): with the same logins the page goes with the tab, nothing is closed or loaded, a download that waits in it waits on, and the window stays; with other logins the web view is closed and no other, the download that waited is stopped, the tab is asleep where it was and loads there anew under the other Space's logins, from no kept state and with no way back, and a late word from the closed web view changes nothing; a Site arrives as a Site, in no Group and no Favourite, awake with the same logins and asleep at its home with others, before the other Space's tabs; a tab shown beside another leaves that showing; what is refused (no such tab, no such Space, a private window's row as a Space, a private window's tab) changes nothing and asks nothing of the shell, and a tab moved where it is stays; a Space the window has not shown has its kept tabs with the moved one last, and it is there after a quit; the tab that comes in front in the row that was left is woken; a tab's time out of sight begins again; an empty tab arrives empty; Guard is as the new Space says.

**Changed on purpose** (24 changes to the model's move and the request, each against those tests): all caught. Three were not at first: a state kept under the other logins (the test's state was dropped from the store by another line, which was then the only one needed: the two were made one); a Site's Group kept (the tests did not look at a tab's Group); and a tab's time carried over (the Space it left had no time, so there was none to carry).

The shells' tests come with step 2.

## 8. What is not verified

- **Nothing of this in an app:** no shell sends the request yet.
- **A real engine's page moved alive between two rows** is the shells' to show (step 2): the core only leaves the web view as it is.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.80.
- [ ] The shells (step 2).
- [ ] The gate.
