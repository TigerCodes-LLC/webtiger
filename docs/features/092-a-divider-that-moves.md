# 092 — A divider that moves (W5, after 091)

| | |
|---|---|
| **Status** | **Built, on every system that is built here.** The line between the two pages of a split is dragged, and the pages are as wide as it leaves them; how the width is shared is the split's, and is kept; a double-click puts it back in the middle; a screen reader has it as a slider. |
| **Phase** | W5 of [000](000-master-plan.md) §9, split view's: "a divider that moves", put off by [084](084-split-view.md) D3 ("half and half first") |
| **Contract** | **1.82** (§4): each page's share of the width, said and set; the store's version 23 |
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

**1.82, as built.**

- **`Pane.share`**: the page's share of the width, in thousandths. Nought from a core before 1.82: a shell draws each page an even share.
- **`SetSplitShares { tab_id, shares }`**: the shares asked for the split a tab is of, one for each page in the order they are drawn, in any unit (a shell sends the widths it drew). The core makes them a thousand between them, keeps each within its bounds, and answers `Ack`, or a code of §3.5.
- **The store** (version 23) keeps each tab's share of its split's width beside which split it is of (`tab.split_share`); nought, which every tab kept before says, is an even share.

**As built:**

- **Shares asked for are made a thousand** as near as can be: each is rounded half up, kept at least a fifth (and at most what leaves the others a fifth each), and what rounding leaves over or short of a thousand is taken from, or given to, the pages from the last. Shares as large as a share can be are taken as they are (they are added in 64 bits).
- **A split's shares are part of the split**, so that an undo that brings back an ended split brings back its shares too, and nothing else about undo changed.
- **No request is answered with the shares:** the window is told them in its next snapshot, as it is told everything.

## 5. In what order

1. **The core:** the share, kept with the split and with the session; the request; the snapshot.
2. **The shells:** the Mac and the iPad (the line dragged, a double-click, a screen reader's steps); Android (the same, on a tablet's width).
3. **The gate.**

## 5a. The shells, as built

**The line is taken hold of over the pages:** a place wider than the line (9 points on Apple's systems, 24 dp on Android, where a finger needs more), centred on it, drawn over both pages. On a Mac the pointer over it is the system's column-resize pointer.

**Dragged,** it is drawn under the pointer, within the bounds of §3.2: no page narrower than 320 points (dp), and none narrower than a fifth of the width, the core's bound, which the shell keeps to as it draws so that the line does not jump back when it is let go. Let go, the shell asks the core once, with the widths the pages were left at, and goes on drawing them until the core's snapshot says the shares; from then on it draws those.

**A page's width includes its frame** (the two points round the page in use, 084 D9): a share is of the whole of a page's place. (A first try on Apple's systems set the width inside the frame's room, and drew even shares four points out; the pictures that were there already showed it.)

**Double-clicked** (tapped twice on a touch screen), the shell asks for an even share for each page.

**To a screen reader it is a slider,** the systems' own kind of thing to move a step at a time: named "Divider between the pages", its value how the width is shared ("65 to 35", the last what is left of a hundred, so that the two make the whole as they are said), and a step a twentieth of the width (Apple's slider's step; on Android, the platform's own step for a range that names none). Set, it asks the core for the first page's share and what is left for the other. (A first try on the Mac gave the line a label, a value and an adjustable action and no kind: Apple's audit said it had no role, and a test could read no value from it.)

**Where there is no line:** a window with no split, and one with no room for one (a phone's, and a phone on its side).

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

**The core** (`Core/crates/wt-app/tests/split_shares.rs`, seven, through the contract against the scripted engine): a split is made half and half; the shares asked for come to a thousand, each at least a fifth, in any unit, rounded half up with what is over taken from the last, and asked of either tab of the split; nothing else changes, nothing is asked of the shell, and a share is nothing to undo; what is refused (no such tab, a tab of no split, not one share for each page, no share above nought) changes nothing; a split's shares are kept across a quit, and a split kept before there were shares is half and half; an ended split brought back by an undo has its shares, and one made anew is half and half; a private window's split has shares as any. **The model** (one, in `model.rs`): the shares of more pages than a split shows now come to a thousand too, each at least the least share or as much as there is. **The store** (one): a tab's share is kept, and a store from before (version 22) has none, and can keep one.

**The core changed on purpose** (24 changes to the shares' arithmetic, the model's split, the request and the store, each against those tests): all caught. One was not at first: what rounding leaves short of a thousand, which two pages never are (two shares rounded half up come to a thousand, or a thousand and one); the model's test of more pages was written for it.

**Apple's shell** (`Packages/Tests/WTUITests/SplitDividerTests.swift`, four, against a scripted core, on the Mac and on the iPhone simulator): the pages are drawn as wide as their shares, half and half for a core that says none, never narrower than 320 points or a fifth of the width, and where a dragged line is; what the line asks when let go (the widths, rounded), double-clicked (an even share each) and moved by a screen reader; nothing asked with no split, or with widths that are not the pages'; and the shares said in hundredths that make the whole.

**Android's shell** (`Android/app/src/test/…/ui/SplitDividerTest.kt`, six, the window drawn over a scripted core at a large tablet's width): the pages drawn as wide as their shares, within their bounds and where a dragged line is; a drag asks the core once when it is let go, the line is drawn there until the core says the shares, and then as it says them; a double tap asks for half and half; a screen reader hears the line's name and shares and moves it; no line with no split, nor on a phone.

**Pictures:** a split whose line was moved, sharing the width 650 to 350, on every system, light and dark, in a window a thousand points (dp) wide, where each page can have its share; on Android also at a phone's width, where the page in use is shown alone. The pictures of half and half are as they were: unchanged to the pixel on Apple's systems once the width was set outside the frame's room. Every new one was looked at.

**The app** (`Apps/WebTiger/UITests/SplitTests.swift`, one more, on the Mac, with the real core and WebKit): a split made from the command bar, its second page loaded; the line is a slider named "Divider between the pages", at a half; Apple's audit passes; dragged to the right with the pointer, the first page is wider and the second narrower, and the slider says the larger share, as the core then says it; double-clicked, half and half again; and nothing was loaded for any of it. The older split test passes with the line in. (A first try dragged with a held press, which is a touch screen's: on a Mac it made no drag at all. A Mac test drags with a held click, as the app's drag tests already did.)

**The shells changed on purpose:** 14 changes to Apple's model and drawing, against the package's tests on the Mac: 12 caught; the two that drew the pages half and half whatever the shares were not, for the pictures' tolerance does not see a frame moved over white pages. Those two, and four more that only the app can show (a drag that asks nothing, a double-click that asks nothing, the line put at the window's edge, a slider with no name), against the Mac's UI test: all six caught, the test measuring the pages. 19 changes to Android's model, drawing, gestures and what the line says, against the JVM's tests: all caught; four were not at first (a share asked with no split, or for widths that are not the pages', widths not rounded, and a core that says no shares heard as "0 to 100"), and the test that holds them was written for them.

## 8. What is not verified

- **A finger on the line,** on an iPad or an Android tablet: the iPad is outside the gate, and the Android emulator here is a phone, which shows no split. Android's line is tested on the JVM at a tablet's width; Apple's touch screens share the Mac's code, which is tested on the Mac.
- **A screen reader moving the line:** Apple's audit passes and Android's semantics are tested; nobody has listened to it with VoiceOver or TalkBack.
- **A trackpad's own gestures** (a force click, a swipe with two fingers) on the line: nothing was tried but a click held and moved.
- **Windows:** not started.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.82, the store's version 23.
- [x] The shells (step 2): Apple's and Android's.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-04: `lint`, `core` (1143, and the strings tool's 24), `unit` (625 on the Mac), `build`, the Mac's UI suite (94), `ios` (602 on the iPhone simulator), the iPhone's UI suite (83), `android` (741 and 43 on the JVM) and `android-device` (273 on the emulator).
