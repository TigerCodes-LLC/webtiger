# 097 — A tab moved to another window (W5, multi-window)

| | |
|---|---|
| **Status** | **Built, on a Mac, but for dragging.** "Move Tab to New Window" moves the tab in front to a window of its own, with its page as it was. The core moves a tab to another window where it is let go, but no window drags one there yet: on a Mac another window's row does not hear a drag of the row (§8). |
| **Phase** | W5 of [000](000-master-plan.md) §9: "multi-window and drag and drop". Put off by [045](045-moving-in-the-row.md) §2 ("To another window, or another Space: with several windows side by side") and by [090](090-a-tab-moved-to-another-space.md) ("Moving to another window"); possible since [096](096-every-window-kept.md), which keeps a tab in any window across a quit |
| **Contract** | 1.86: a tab moved to another window, and a window opened with a tab of another (§4) |
| **Builds on** | [090](090-a-tab-moved-to-another-space.md): what goes with a tab moved out of its row, and what is left. [045](045-moving-in-the-row.md) §5b: a tab dragged on the Mac, and the places that take it. [096](096-every-window-kept.md): every window kept. [037](037-private-windows.md): a private window's tabs are its own |
| **Last updated** | 2026-12-05 |

## 1. User story

I have two windows open. A tab in one belongs with the work in the other: I drag it across, and it is there, with its page as it was. Another tab I want by itself: I move it to a new window of its own.

## 2. What is in it, and what is not

**In:**

- **"Move Tab to New Window"**, for the tab in front: a window opens with that tab in it, its page as it was, and the tab leaves the window it was in.
- **A tab dragged onto another window's row** (on a Mac, where a tab is dragged, 045 §5b): it goes to that window, where it was let go. **As built:** the core's part only; another window's row does not hear the drag (§8).
- **What goes with it, and what is left,** as for a tab moved to another Space (090).

**Not in, each with why:**

- **A list of windows to move a tab to, in a menu:** a window is known by what its tab in front shows, which changes, and a menu drawn from it is out of date as soon as it is drawn (090 D9 chose a page over a menu of Spaces for the same reason). Dragging is the way to a window that is open, and "Move Tab to New Window" to one that is not. Later, if dragging is not enough.
- **A private window:** its tabs are its own logins' (037). None leaves one, and none goes into one.
- **A Group moved to another window, or several tabs at once:** one tab first, as 090 did.
- **Undo:** the line of things to undo is a row's (044); a move between two rows is neither's (090). Moved back, the tab is back.
- **A touch screen and Android:** one window at a time (037), and nothing is dragged on a touch screen yet (045 §9).
- **Windows:** not started.

## 3. The rule

### 3.1 Which tab, and to where

- **Any tab of a window that is not private,** to another window that is not private. A tab moved to the window it is in is where it was asked to be: done, with nothing changed.
- **It goes to the row of the Space the other window shows** (D2): where it is seen.
- **"Move Tab to New Window"** is offered where the window has another tab (D4): a window's only tab, moved to a window of its own, would leave an empty window behind.

### 3.2 What goes with it

As a tab moved to another Space (090 §3.2), by whether the two rows' Spaces have the same logins: with the same logins its page goes with it, alive, and nothing is loaded again; with other logins its web view is closed, and, the tab in front where it arrives (D3), it loads the address it showed anew, under those logins. A **Site** keeps its home and its name, and is in no Group and no Favourite where it arrives. A tab **shown beside another** (084) leaves that showing, as a closed one does.

### 3.3 Where it lands

- **Dragged:** where it was let go, as a tab dropped in its own row is (045 §5b): before the tab it was dropped on, or at the end of the part it was dropped at; and becomes what that place makes it.
- **To a new window:** the new window's only tab, showing the Space the tab was in.
- **It is the tab in front where it arrives** (D3): it was moved there to be looked at.

### 3.4 What the window it left shows

What closing it would have left (090 §3.4): the tab it was shown beside, else the tab that opened it, else the next, else the one before; and an empty tab where the row would have none (D5).

### 3.5 What is refused

`tab.unknown`; `window.unknown`; `tab.private` (a private window's tab, or a move into a private window). A place in the other window's row that is not of it is refused as a move within a row is (045).

## 4. The contract

**1.86:**

- **`MoveTabToWindow { tab_id, window_id, before_tab_id, end_of }`** → `Ack`, or a code of §3.5. To the row of the Space `window_id` shows: just before `before_tab_id`, a tab of that row; or, with none, at the end of the part `end_of` names, as `MoveTab` does (045). The models have changed when the request's function returns; what it waits for is the shell closing a web view (other logins), and the loading of a sleeping tab that came in front in the row the tab left.
- **`OpenWindow` gains `uint64 moved_tab_id`:** the window opens with that tab, moved to it from the window it was in, as its only tab, showing the tab's Space. Refused as `MoveTabToWindow` is; a private window is never opened so.

## 5. In what order

1. **The core:** the move, to a window that is open and to one opened for it.
2. **The Mac:** "Move Tab to New Window"; a tab let go on another window's row.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Dragging, and "Move Tab to New Window"; no menu of windows | A window is known by what it shows, which changes: a menu of them is out of date as it is drawn | A submenu of the other windows by their tabs in front, as some browsers have |
| D2 | A tab goes to the row of the Space the other window shows | Where it is seen; a tab moved to a window and not seen there is lost to the person | To the other window's row of the Space the tab was in, which that window may not show |
| D3 | It is the tab in front where it arrives | It was moved there to be looked at | Behind, as a tab moved to another Space is (090) |
| D4 | "Move Tab to New Window" only where the window has another tab | A window's only tab, moved, would leave an empty window | Offered always; the window it left closes |
| D5 | A window left with no tab has an empty one, as 090's row does | One rule for a row left empty, whatever emptied it | The window closes, as some browsers do |
| D6 | No undo | A move between two rows is neither's (044, 090) | An undo of its own, in the window it went to |
| D7 | The Mac first | It alone has several windows and dragging | Wait for every system |

## 7. Tests

- **The core** (`Core/crates/wt-app/tests/window_move.rs`, six, through the contract against the scripted engine, over a store on disk where it matters): a tab moved to another window with the same logins, alive, nothing loaded, at the end of the tabs there or before the tab it was let go on, in front, and the window it left showing what closing it would; moved to the window it is in, nothing; with other logins, its web view closed and its address loaded anew, after the empty tab of a Space new to that window (as 090's row); a Site of a Group arrives a Site of no Group; a tab of a split leaves the showing, and the other is by itself; let go at the end of the Sites, a Site there; refused for a tab there is none of, a window there is none of, a private window's tab, a move into a private window, a place that is no tab of that row and a Group there is none of, each changing nothing; a window opened with a tab of another, alone, in front, showing its Space, its page as it was, and refused for a tab there is none of, a private window opened so and a private window's tab; kept across a quit in the window it went to, and a window opened with a tab, kept as any.

**The core changed on purpose:** fifteen changes to the model, the handler and the window opened (a private window's tab moved, or a tab moved into one; a move to its own window moving it; a place of another row, or a Group there is none of, taken; its page brought with other logins; its Group kept; it arriving behind; the place not heeded, or dropped, or the end of the Sites read as the end of the tabs; a window opened with a tab not kept; a web view left not closed; a private window opened with a tab; and a window asked with a tab opened without it), against these tests: all caught.
- **Apple's shell** (`Packages/Tests/WTUITests/WindowMoveTests.swift`, two, against a scripted core, on the Mac and on the iPhone simulator): "Move Tab to New Window" offered where the window has another tab and is not private, and the window opened next that is not private asking for the tab in front, a private window opened between asking for none, and the one after for none; the command bar's command, where the window opens a window itself and has another tab, opening one that asks for the tab.
- **The app** (`Apps/WebTiger/UITests/WindowMoveTests.swift`, one, on the Mac, with the real core and WebKit): "Move Tab to New Window" from the File menu: two windows, the tab in front and its page the new one's only tab, the other tab the first window's, nothing loaded; in the window it went to, its only tab, the item grey.

**The shell changed on purpose:** seven changes to Apple's model, session and command bar (a window's only tab offered, a private window's tab offered, another tab moved, the next window not having the tab, every next window having it, a private window having it, and the command bar's command opening no window), against the package's tests on the Mac: all caught. Three that only the app shows (the File menu's item moving nothing, opening no window, and never grey), against the Mac's UI test: all caught.

## 8. What is not verified

**Found by test, as it was built:**

- **Another window's row does not hear a drag of the row.** The system is handed a thing of the row as a file to come, offered to this app alone (045 §5b); within the window it began in, SwiftUI knows the thing, and the row's places take it; in another window it knows only what the system was handed, and the row's places there are never asked. A view of the system's in the other window hears the drag (095's, over the place for pages); the window's own places do not. Dragging between windows needs the drag to be offered beyond the window it began in, which would offer its kind beyond the app as well: against 045's "offered to this app alone", and the owner's to weigh. The core's part waits for it.

**Not verified:**

- **The iPad, a phone and Android:** one window at a time (037); nothing of this is offered there.
- **Windows:** not started.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1).
- [x] The Mac (step 2), but for dragging between windows (§8).
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-05: `lint`, `core` (1172, and the strings tool's 24), `unit` (641 on the Mac), `build`, the Mac's UI suite (100), `ios` (617 on the iPhone simulator), the iPhone's UI suite (83), `android` (754 and 43 on the JVM) and `android-device` (273 on the emulator).
