# 092 — A divider that moves (W5, after 091)

| | |
|---|---|
| **Status** | **Designed, not built.** |
| **Phase** | W5 of [000](000-master-plan.md) §9, split view's: "a divider that moves", put off by [084](084-split-view.md) D3 ("half and half first") |
| **Contract** | To come (§4): each page's share of the width, said and set |
| **Builds on** | [084](084-split-view.md): two pages of a row shown side by side, half and half, on a Mac, an iPad and an Android tablet; there is room for a split where each page would be at least 320 points wide (D12) |
| **Last updated** | 2026-12-04 |

## 1. User story

A long document on the left and a chat on the right, half and half: the chat needs a third, and the document the rest. I drag the line between them to the right. When I come back to the two of them, after another tab, or the next morning, they are as I left them. A double-click on the line puts it back in the middle.

## 2. What is in it, and what is not

**In:**

- **The line between the two pages of a split is dragged,** sideways, and the pages are as wide as it leaves them.
- **Where it is, is the split's,** and is kept: it is the same whenever the split is shown again, in this run and after a quit.
- **A double-click on the line** (a double tap on a touch screen) puts it back in the middle.
- **A screen reader** has the line as one thing it can move, a step at a time, and says how the width is shared.

**Not in, each with why:**

- **A key that moves the line.** A screen reader's own steps move it. Keys for split view are put off together (000 §9: "a key").
- **Three pages,** and so a second line: 084 D2's, still put off. The contract is made so that it can say three.
- **A phone:** it shows no split (084 D5), and so no line.
- **Undo:** the line is dragged back. The line of things to undo is the row's arrangement (044), and the width of a page is no part of it.
- **A share for each window:** a split is of a row, and a row is of one window; it has one share.

## 3. The rule

### 3.1 The share

A split's **share** is how much of the width each of its pages has, in thousandths, in the order they are drawn: two numbers that make a thousand. A split that is made has half and half. A split that ends forgets its share; made again, it is half and half. A split that is ended and brought back by undo ([044](044-undo-for-the-tree.md)) comes back as it was, with its share.

### 3.2 Its bounds

**The core** keeps each page's share at least a fifth (200 thousandths): a share asked for beyond that is the nearest it can be. **The shell**, drawing, keeps each page at least 320 points wide (084 D12) while the window has room for the split at all: in a window too narrow for the share as it is, the line is drawn as near to it as that allows, and the share is not changed by that. Made wider again, the window draws the share as it is kept.

### 3.3 Dragging

While the line is being dragged the shell draws it under the pointer, within the bounds of §3.2, and the pages with it. Let go, the shell asks the core for the share the line was left at: the core's answer, in the window's next snapshot, is what is drawn from then on. The core is asked once for a drag, and not for every step of it.

### 3.4 What it changes

Nothing but the widths: no page is loaded, no tab is brought in front, and the page in use stays the one in use. A web view is told its new size as it is told any other.

### 3.5 What is refused

`tab.unknown`; `split.none` (the tab is of no split); `split.shares` (not one number for each page, or numbers that are no shares at all: none of them more than nought). Refused, the share is what it was.

## 4. The contract

To come, within v1:

- **`Pane.share`**: the page's share of the width, in thousandths.
- **`SetSplitShares { tab_id, shares }`**: the shares asked for the split a tab is of, one for each page in the order they are drawn, in any unit (a shell may send the widths it drew, in points). The core makes them a thousand between them, keeps each within its bounds, and answers `Ack`, or a code of §3.5.
- **The store** keeps a split's share with the tabs of the session, as it keeps which split each tab is of (084): a version of its own.

## 5. In what order

1. **The core:** the share, kept with the split and with the session; the request; the snapshot.
2. **The shells:** the Mac and the iPad (the line dragged, a double-click, a screen reader's steps); Android (the same, on a tablet's width).
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The share is the split's, and is kept with the session; a split made anew is half and half | A split is two things the person put side by side; how wide each is, is part of that | One share for every split; kept for the run only |
| D2 | Each page at least a fifth of the width (the core), and at least 320 points where it is drawn (the shell) | The core knows no widths and a shell knows no shares; each keeps what it can know | The core alone, in points it is told; or no bound |
| D3 | A double-click on the line puts it back in the middle | What a line that moves does in the systems' own split views | A command; nothing |
| D4 | The core is asked once, when the line is let go | A drag is sixty steps a second; the shell draws them, and the core keeps where it ended | The core asked at every step |
| D5 | A screen reader moves the line a twentieth at a time, and hears the two shares | One thing to move, in steps a person can count | Not to be moved but by dragging |
| D6 | No undo | Dragged back, it is back; the undo line is the row's arrangement | An undo of its own |

## 7. Tests

With each step.

## 8. What is not verified

Written as it is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core (step 1).
- [ ] The shells (step 2).
- [ ] The gate.
