# 091 — The Spaces in another order (W2, after 090)

| | |
|---|---|
| **Status** | **Built, on every system that is built here.** The page that edits the Space the window shows says its place in the list, and "Move Up" and "Move Down" move it there a place at a time; the order is the app's, and is kept. |
| **Phase** | W2 of [000](000-master-plan.md) §9; 000 §5.6: a Space has "name, icon, colour, order". The last of what [024](024-several-spaces.md) left out: "Putting the Spaces in another order" |
| **Contract** | **1.81** (§4): a Space moved a place in the list |
| **Builds on** | [024](024-several-spaces.md): the Spaces are in an order, which is the order they were made in. [045](045-moving-in-the-row.md): a tab moved a place by a command. [088](088-deleting-a-space.md): a window that showed a deleted Space is shown the one before it in the list |
| **Last updated** | 2026-12-04 |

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

## 5a. The shells, as built

**Where:** on the page that edits the Space the window shows (the list of Spaces, "Edit…"), under that page's own buttons and above "Clear Data…" and "Delete Space…": "Place in the list: 2 of 4", and "Move Up" and "Move Down" beside each other. "Up" is towards the list's start, which is its top on every system: the list is a column, whichever way words run.

**Which presses can be made** is worked out from what the core listed (the Space's place among `SpacesPage.spaces`), by one small function in each shell, which is tested: the first has no "Move Up", the last no "Move Down"; each is there, grey. **The only Space has no place to say,** and the page shows neither press: it has no order to be in.

**A press** sends `MoveSpace` at once, for the Space the window shows. Done, the Spaces are asked for again, and the page, which stays, says the new place. Refused, the page says why above its buttons, as it says its other refusals: "That Space isn't there any more.", or, for anything else, "The Space couldn't be changed." Nothing is asked of the core for a private window, nor before the core has said which Space the window shows.

**Another window** whose list of Spaces is open as the order changes says the old order until its list is opened again, as it does after a Space is renamed elsewhere: nothing is pushed (§4).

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

**Apple's shell** (`Packages/Tests/WTUITests/SpaceOrderingTests.swift`, five, against a scripted core, on the Mac and on the iPhone simulator): a press moves the Space the window shows, towards the start and towards the end, and the list is asked for again after each; a move the core will not make is said by a code the page has words for, however the core says no (an error answered, an error thrown, an answer that is neither), and the list is not asked for after it; nothing is asked of the core for a private window, nor before the core has said which Space the window shows; where a Space is, and which way it can go (none for a Space the list has not, nor for the only one); and the words.

**Android's shell** (`Android/app/src/test/…/ui/SpaceOrderingTest.kt`, six, the window drawn over a scripted core that moves a Space in its list as a core does): the page says the place; a press moves the Space, the page stays and says the new place, and the press that has nowhere to go is grey, at either end; the only Space has no place to say and no press; each refusal's words, the place as it was, and the list not asked for again; a private window asks nothing, nor does a window before the core has said its Space; the places. **Through the real core** (`ThroughTheCoreTest`, one): the page's model moves the Space the window shows, and the list the core then gives is in the new order; at an end of the list nothing changes and nothing is refused; and the window shows the Space it showed.

**Pictures:** the page that edits a Space, on each system, light and dark, with its place and its two presses; every one looked at. The old pictures still matched on every system within their tolerance (a row of small buttons is inside it), so they were recorded again on purpose. On Apple's systems the picture is taller now (1,250 points): on a phone, whose buttons are the tallest, "Delete Space…" had come to be cut off at its foot.

**The app** (`Apps/WebTiger/UITests/SpaceOrderTests.swift`, one, on the Mac and on the iPhone simulator, with the real core and WebKit): with three Spaces, the page that edits the last says "Place in the list: 3 of 3", and "Move Down" is grey; up twice, it says 1 of 3, and "Move Up" is grey; down once, 2 of 3; the list then has the new order; the window shows the Space it showed; and the test's site was asked for nothing. Apple's accessibility audit passes over the page. The four older tests of the Spaces (`SpaceTests`), whose page this is, pass on both.

**On the emulator** (`AppSpacesTest`, in the one test that makes the suite's Spaces, with the real core): the page that edits the second of three says so; moved down, it says 3 of 3 and "Move Down" is grey; moved up again it is where it was, which is where every other test of the process finds it. A device test may not leave the Spaces in another order than it found them: the device suite's tests share one core.

**The shells changed on purpose:** 17 changes to Apple's model and to what its page works out of a Space's place, each against the package's tests on the Mac; and 23 changes to Android's model, its page's place and presses, and what the window hands the page, each against the JVM's tests. All caught, at the first run. And five changes that only the app's own tests can see (each press moving the other way; a press that has nowhere to go not grey; the page not saying the place; a press that moves nothing), each against the Mac's UI test: all caught.

## 8. What is not verified

- **A real device,** of any system; **an iPad** (the page is the same sheet as on the Mac and the iPhone).
- **A screen reader moving through the presses:** Apple's audit and Android's checks pass over the page; nobody has listened to it.
- **Two windows with their lists open at once,** one moving a Space: the other's list says the old order until it is opened again (§5a). Seen in no test; it is how the list has always been asked for.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.81.
- [x] The shells (step 2): Apple's and Android's.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-04, in two parts (`lint` and `core` in gate 113; from `unit` on in gate 113b, once an adapter test's wait was mended, [051](051-a-tabs-kept-state.md) §7): `lint`, `core` (1134, and the strings tool's 24), `unit` (621 on the Mac), `build`, the Mac's UI suite (93), `ios` (598 on the iPhone simulator), the iPhone's UI suite (83), `android` (732 and 43 on the JVM) and `android-device` (273 on the emulator).
