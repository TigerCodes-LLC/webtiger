# 090 — A tab moved to another Space (W2, after 089)

| | |
|---|---|
| **Status** | **Designed, not built.** |
| **Phase** | W2 of [000](000-master-plan.md) §9; 000 §5.6's "Moving a Site between Spaces with different logins reloads it under the new ones, and says so" |
| **Contract** | To come (§4): a tab moved to another Space |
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

To come, within v1:

- **`MoveTabToSpace { tab_id, space_id }`** → `Ack`, or a code of §3.5.
- `SpacesPage` already says which Spaces share logins (`SpaceSummary.logins`): a shell knows from it which Spaces to mark.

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

With each step.

## 8. What is not verified

Written as it is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] The shells (step 2).
- [ ] The gate.
