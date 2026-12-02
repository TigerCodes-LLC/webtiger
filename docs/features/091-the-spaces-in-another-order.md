# 091 — The Spaces in another order (W2, after 090)

| | |
|---|---|
| **Status** | **The core is built (step 1); no shell offers it yet.** The core moves a Space a place in the list, towards its start or its end, and keeps the order. |
| **Phase** | W2 of [000](000-master-plan.md) §9; 000 §5.6: a Space has "name, icon, colour, order". The last of what [024](024-several-spaces.md) left out: "Putting the Spaces in another order" |
| **Contract** | **1.81** (§4): a Space moved a place in the list |
| **Builds on** | [024](024-several-spaces.md): the Spaces are in an order, which is the order they were made in. [045](045-moving-in-the-row.md): a tab moved a place by a command. [088](088-deleting-a-space.md): a window that showed a deleted Space is shown the one before it in the list |
| **Last updated** | 2026-12-01 |

## 1. User story

I made "Errands" last, and it is the Space I go to most. On the page that edits it I press "Move Up" twice: it is now the second in the list of Spaces, after "Home", on this device, in every window, and when the app starts again.

## 2. What is in it, and what is not

**In:**

- **A Space is moved one place in the list:** towards its start or towards its end. At either end it stays where it is.
- **The order is kept:** it is the order the list has in every window, at once, and after a quit.
- **Two presses on the page that edits the Space the window shows:** "Move Up" and "Move Down", each grey where the Space has nowhere to go, with the Space's place said beside them ("2 of 4").

**Not in, each with why:**

- **Dragging a Space in the list.** The list is a sheet of rows that are pressed; a row that is dragged too is a second gesture on it, and no test here drags in a sheet. A place at a time is enough for a list that is seldom long. (The contract leaves room: a place named by the Space it is put before can be added.)
- **Undo.** The line of things to undo is a Space's own ([044](044-undo-for-the-tree.md)); the order of the Spaces is no Space's. Moved back by the other press, it is back.
- **A private window:** its row is no Space, and has no place in the list.
- **An order of its own for each window,** or for each device: one order, the app's. (Between devices it is sync's, W9.)

## 3. The rule

### 3.1 What moves

A Space, by one place: it changes places with the Space before it, or with the one after it. Nothing else changes: no window shows another Space, no tab is loaded, closed, woken or put to sleep, and the Spaces' numbers are what they were.

### 3.2 At the ends

The first Space moved towards the start stays the first, and the last moved towards the end stays the last. That is answered as done: it is where it was asked to go, as far as there is anywhere.

### 3.3 What follows the order

- The list of Spaces, on every system.
- The Spaces offered in the address field ([048](048-the-command-bar.md)), where several are offered.
- Which Space a window is shown when the one it shows is deleted ([088](088-deleting-a-space.md)): the one before it, by the order as it then is.

### 3.4 What is refused

`space.unknown` (no such Space; a private window's row); `move.nowhere` (no way named, or one this core does not know).

## 4. The contract

**1.81, as built.**

- **`MoveSpace { space_id, by }`**, `by` a `RowStep` (back: towards the start; forward: towards the end) → `Ack`, or a code of §3.4.
- `SpacesPage` lists the Spaces in their order, as it does: a shell that asks again after a move has the new one. Nothing is pushed: the list is asked for when it is opened, and after each move.

**As built:**

- **The store had the order already** (`space.position`, from the first schema): no new version of it. A move reads the Spaces in their order, changes two places, and **writes every Space's place anew**, in one transaction: an order with gaps in it (a Space was deleted) has none after, and a Space that does not move is never left at a place after one that did.
- **Which is said, where a request names neither a Space nor a way:** `move.nowhere`. The way is read first; the store then says whether there is such a Space.
- **No window is told anything:** a window's snapshot does not say the order, and none is sent.

## 5. In what order

1. **The core:** the store's order rewritten, the model's, the request.
2. **The shells:** the two presses on the page that edits a Space, and the place said.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A place at a time, by two presses | The same on every system; a press is what a screen reader, a keyboard and a test can all do | Dragging rows in the list: quicker over many places, a second gesture on a row that is pressed, and nothing for a keyboard |
| D2 | The presses are on the page that edits the Space the window shows | That page is where everything about one Space is; the list's rows stay rows to press | Arrows on every row of the list: 64 small buttons in a long list |
| D3 | At an end it stays, and that is no error | Nothing is wrong: a press that is grey cannot be made, and a press that came late does no harm | Refuse it |
| D4 | The page stays open after a move, and says the place | Two places are two presses, and the person sees where it now is | Close the list, as saving does: one place for each opening |
| D5 | No undo | The undo line is a Space's; the other press undoes it | A line of the app's |
| D6 | One order for the app | A list that is the same in every window | Each window its own |

## 7. Tests

**The core** (`Core/crates/wt-app/tests/space_order.rs`, six, through the contract against the scripted engine): a Space is moved a place at a time, towards the start and towards the end, and stays at either end, and the Spaces' numbers are what they were; nothing else changes (the window is as it was, nothing is asked of the shell, no snapshot is sent, and which Spaces share logins is said as before); the order is kept across a quit, the window opens on the Space it showed and not on the first, and the order is moved on from where it was kept; a window whose Space is deleted is shown the one before it as the order then is, and the order that is left moves as any other; the Spaces offered in the address field are in the order as it is; and what cannot be moved (no such Space, a private window's row, no way, a way this core does not know) is refused, and nothing moves. **The store** (`wt-store`, four): a place at a time and the ends, with nothing of a Space changed but its place; an order with a gap in it has none after; Spaces that do not move are given their places anew too; and a Space that is not there is not moved, and nothing is written.

**Changed on purpose** (22 changes to the store's move, the model's and the request, each against those tests): all caught. One was not at first: the store writing only the two places that changed (with Spaces deleted from the start of the list, the first that is left keeps a place after theirs: no test had such a list).

The shells' tests come with step 2.

## 8. What is not verified

- **Nothing of this in an app:** no shell sends the request yet.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.81.
- [ ] The shells (step 2).
- [ ] The gate.
