# 093 — Three pages (W5, after 092)

| | |
|---|---|
| **Status** | **Built, on every system that is built here.** "Split View", asked again of a split of two in a window with room for three, gives it a third page after the page in use; the three are drawn side by side with a line between each two, each dragged on its own and named for the pages it is between; a page that leaves a split of three leaves two, which share the width as they shared it. |
| **Phase** | W5 of [000](000-master-plan.md) §9, split view's: "three pages", put off by [084](084-split-view.md) D2 ("two first; the model allows more"). The plan's §6.2: "two pages side by side, three on a wide window" |
| **Contract** | **1.83** (§4): a split of two given a third page. Nothing else of the contract or the store changes |
| **Builds on** | [084](084-split-view.md): two pages of a row shown side by side, where each has 320 points. [092](092-a-divider-that-moves.md): the line between them dragged, and how the width is shared kept with the split |
| **Last updated** | 2026-12-05 |

## 1. User story

On a wide screen I read a paper with my notes beside it, and I want its references open too. With the paper and the notes side by side, I ask for Split View again: a third page opens beside the one I am in, with the keyboard in its address field. Each line between the pages is dragged on its own. When I close one of the three, the other two are as they were beside each other.

## 2. What is in it, and what is not

**In:**

- **A split of two is given a third page** where the window has room for three: "Split View", asked again, opens an empty tab beside the page in use, after it; a tab chosen while typing in that empty tab is shown in its place (084 D8), as for a split of two.
- **Three pages are drawn side by side,** each as wide as its share, with a line between each two, and each line dragged on its own (092).
- **A page that leaves a split of three** leaves a split of two, the two sharing the width as they shared it between them.
- **Undo** takes the third page away again, as it ends a split that was made.

**Not in, each with why:**

- **Four pages, or more:** the plan says three on a wide window; at 320 points a page, four want 1,283 points before a sidebar.
- **Two of three pages,** in a window with room for two and not three: such a window shows the page in use alone, as a window with no room for two does (D6).
- **An item of the Mac's View menu for a third page:** the item stays one, "Split View" or "Close Split" (084), and a third page is asked for from the command bar (D9). Keys and menus for split view are put off together (000 §9: "a key").
- **Pages above and below each other:** side by side only, as in 084.
- **A phone:** it shows no split (084 D5).
- **Windows:** not started.

## 3. The rule

### 3.1 A third page

A split of two is given a third page as a tab of no split is given a second (084 §3.1): "Split View" opens an empty tab beside the tab in front, which is then the tab in front, with the keyboard in its address field; or a tab of the row that is of no split is put beside it. The new page is drawn **after the page in use**: between the two there were, where the first is in use, and last where the second is. In the row, the empty tab is opened after the tab in front, among the tabs that are no Sites, as for a split of two. Three are the most: a split of three is given no fourth.

### 3.2 How the width is shared

A split given a third page is **shared evenly anew**: a third each (333, 333 and 334 thousandths, the last taking what is over), as a split that is made is half and half. Each page has at least a fifth (092 D2). Each line is dragged on its own, and changes the two pages either side of it and no other. A double-click on either line puts every page back to an even share.

### 3.3 A page that leaves

A tab that leaves a split of three (closed, moved to another Space or window, a Site closed, tidied into the Archive) leaves a split of two, the other two **sharing the width as they shared it between them**, made a thousand: of 500, 300 and 200, with the middle one closed, 714 and 286. When the tab that leaves was the one in use, **the page drawn after it** comes in front; where it was the last, the one before it. (Of two, the other: 084 D7.)

A tab chosen while typing in a split's empty tab (084 D8) is shown in the empty tab's place, whichever of the three that is. One that is of another split comes in front with its own pages, and the empty tab goes: the split it was of goes on with two.

### 3.4 Where there is room

A split of three is drawn where the window has room for three pages of 320 points with a line between each two (962 points); otherwise the window shows the page in use alone, and nothing is ended (084 §3.4). "Split View" is offered for a third page where there is room for three.

### 3.5 In sight, and asleep

As in 084 §3.2: all three are in sight while they are shown; none sleeps for being out of use; a split brought back wakes all its pages. A device's limit of live tabs (054) is at least three wherever a split is shown: a phone shows none, and a tablet's limit is six.

### 3.6 Undo

Giving a split a third page is undone as making a split is (044): the split is as it was before, its two pages with their shares, and the empty tab stays, as a tab that has come since. An undo names it as it names a split made ("Undo Split View").

### 3.7 What is refused

`split.full` (the tab's split has three pages); `split.already` (the tab named to be put beside it is of a split); and, as before, `tab.unknown`, `split.same_tab` and `split.another_row`.

## 4. The contract

1.83, within v1:

- **`SplitTab`**: `tab_id` may be of a split of two. The tab put beside it (the one named, or an empty tab opened for it) is the split's third page, drawn after `tab_id`, and the split is shared evenly anew. Refused with `split.full` where the split has three pages; `split.already` is then said only of a `beside_tab_id` that is of a split.
- **Nothing else:** a snapshot says three pages as it says two (`panes`, each with its share); the store keeps three as it keeps two (`tab.split`, `tab.split_place`, `tab.split_share`), and a split of three that was kept comes back as three.

## 5. In what order

1. **The core:** a third page, its place and its shares; a page that leaves a split of three; which page comes in front; undo; the request.
2. **The shells:** the Mac and the iPad ("Split View" for a third page, three pages drawn, two lines, a screen reader's names); Android (the same, at a tablet's width).
3. **The gate.**

## 5a. The shells, as built

- **Where "Split View" is offered.** In the command bar of a split of two where the window has room for three pages of 320 points and the two lines between them (962), as it is offered for a second page where there is room for two; never for a split of three. The Mac's View menu keeps its one item, "Split View" or "Close Split" (D9). The window draws a split of three where it has room for three, and the page in use alone where it has not (D6); nothing is ended.
- **The widths.** Each page as wide as its share, none narrower than 320 points (dp) nor than a fifth of the width. A page that would be is drawn at that, and the width it takes is given up by the pages from the last, as many as have any to give: of 500, 300 and 200 in a window 1,100 wide, 458, 320 and 320.
- **The lines.** One between each two pages, each taken hold of over them as the one line of two pages is (092: 9 points on Apple's systems, 24 dp on Android). A line dragged moves the two pages either side of it, within the same bounds, and no other (D7); the core is asked once, when it is let go. A double-click (a double tap) on either line asks for an even share each.
- **A screen reader.** Each line is a slider (092 D5), named for the pages it is between where there are three ("Divider between pages 1 and 2", "Divider between pages 2 and 3"; of two, "Divider between the pages", as before: D8). Its value is the two shares either side of it in hundredths ("45 to 30"), and it is where the pages before it end. Stepped, a twentieth of the width a step, it asks for its two pages to share what they had between them so, the third page as it was; stepped past the next line, all of the two goes to the one before it, and past the line before, to the one after it, and the core keeps each page to its bounds.
- **The catalogue:** a state of three pages side by side ("Three pages side by side"), the page in use and two out of use sharing the width 450, 300 and 250.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Three at most | The plan's own number (§6.2: "three on a wide window"); a fourth page of 320 points wants 1,283 points before a sidebar | Four; as many as the window has room for |
| D2 | "Split View", asked again, gives a split of two a third page, drawn after the page in use | One command that does one thing: a page beside this one. After the page in use is where a link's new tab goes too | A command of its own ("Add a Page"); the new page always last |
| D3 | A split given a third page is shared evenly anew | As a split made is half and half: the person has not yet said how wide the new page should be | The new page takes a third, and the others keep their proportions in the rest |
| D4 | A page that leaves a split of three leaves the other two sharing the width as they shared it between them | What the person made of the two is kept | Half and half anew |
| D5 | When the page in use leaves, the page drawn after it comes in front; where it was the last, the one before it | The page nearest where the person was looking, and one rule for every place | The page that was in use before it |
| D6 | A window with room for two pages and not three shows a split of three as a window with no room shows a split: the page in use alone | One rule for a window too narrow. Nothing is ended, and the other pages are a press away in the row | The page in use and the page beside it |
| D7 | Each line moves only the two pages either side of it; a double-click on either puts every page back to an even share | A line is between two pages. The middle of three is a third each | Dragging one line moves the other with it; a double-click evens only the two pages either side |
| D8 | A screen reader tells the lines apart by the pages they are between ("Divider between pages 1 and 2"), and hears the two shares either side of each | Two things with one name cannot be told apart | One thing for the whole split, with every share in its value |
| D9 | The Mac's View menu keeps its one item; a third page is asked for from the command bar | Menus and keys for split view are put off together, and the item's two names say what it does in a split | Two items, "Split View" and "Close Split", each grey where it can do nothing |

## 7. Tests

**The core** (`Core/crates/wt-app/tests/split_three.rs`, nine, through the contract against the scripted engine): "Split View" asked of a tab of a split of two gives it a third page after the page in use, in front, a third each (333, 333 and 334), in a private window too; a tab of the row put beside instead; a fourth page refused (`split.full`) and a tab of another split (`split.already`), each changing nothing; a page that leaves a split of three (closed, moved to another Space, a Site closed) leaves two sharing as they shared (of 500, 300 and 200 with the middle one closed, 714 and 286); the page in use leaving brings the page after it, or the one before where it was the last; a tab chosen while typing in the empty third page takes its place; undo takes the third page away and brings the shares back, and the empty tab stays; a split of three kept across a quit; and all three pages of a split that is shown in sight, none asleep for being out of use. The older tests of splits now refuse `split.already` only of a tab to be put beside, and the test of a store meddled with cuts a split of four to three.

**The core changed on purpose** (17 changes to how many pages a split has, where the third goes and how it is shared, a page that leaves, which comes in front, and what is refused, each against the tests of splits): all caught.

**Apple's shell** (`Packages/Tests/WTUITests/SplitDividerTests.swift`, three more, and `SplitModelTests.swift`, one more, against a scripted core, on the Mac and on the iPhone simulator): three pages drawn as wide as their shares, none narrower than 320 points or a fifth of the width, the width given up from the last page that has some, and where each line is drawn; a dragged line moving its two pages only, within their bounds; what a line asks when a screen reader steps it, within its two pages and past either neighbour, and a double-click; each line's name and the two shares it says; "Split View" offered for a split of two where there is room for three, and not without it, nor for a split of three, by the model and in the command bar. And one in `CatalogueSnapshotTests.swift`: the catalogue's state of three pages is what a core would say of three.

**Android's shell** (`Android/app/src/test/…/ui/SplitDividerTest.kt`, three more, `SplitTest.kt`, one more, and `CatalogueSnapshotTest.kt`, three more, the window drawn over a scripted core at a large tablet's width): three pages drawn as wide as their shares and within their bounds, each line where its pages meet; the second line dragged, the first page as it was, and then the first, the third as it was; each line's name, shares and place to a screen reader, and what each asks when it is stepped and tapped twice; "Split View" offered for a third page where there is room for three; the catalogue's state of three pages, and its pictures.

**Pictures:** three pages side by side, sharing the width 450, 300 and 250, on every system, light and dark, in a window 1,400 points (dp) wide; on Android also at a phone's width, where the page in use is shown alone. The pictures of two pages are as they were. Every new one was looked at.

**The app** (`Apps/WebTiger/UITests/SplitTests.swift`, one more, on the Mac, with the real core and WebKit): a split made from the command bar and its second page loaded; "Split View" again from the command bar: an empty third page after the page in use, in use, its tab of the split, and an address typed there loads in it; two lines, "Divider between pages 1 and 2" and "Divider between pages 2 and 3", at a third and two thirds, each where its pages meet; Apple's audit passes; the second line dragged to the left: the second page narrower and the third wider, as the core then says, the first page and its line as they were; the first line double-clicked: a third each again; nothing loaded for any of it; and the middle page closed: two pages and one line, "Divider between the pages", at 499 thousandths, as the two shared. The older split tests pass.

**The shells changed on purpose:** 20 changes to Apple's model and drawing, against the package's tests on the Mac: 19 caught. The one that was not drew the catalogue's state of three pages as two, which the pictures' tolerance does not see (a frame and a line moved over pages with nothing on them); the check of the state was written for it, and catches it. Six more that only the app can show (one line drawn of the two, both lines put where the first is, a drag of the second line that moves the first, a double-click that asks nothing, a line with no name, and a line that says it is where the first is), against the Mac's UI test: all six caught. 25 changes to Android's model, drawing, gestures and what each line says, against the JVM's tests: all caught; there too the state of three drawn as two was caught by the check of the state, and not by the pictures. Writing the changes showed what the tests did not yet hold, and tests were written for it before the changes ran: a line stepped past its neighbour, either way; the width given up by the last page that has some; where each line is drawn; and, on Android, a drag of the second line that starts from the first page's width, which pages as wide as each other hide.

## 8. What is not verified

- **A finger on either line,** on an iPad or an Android tablet: the iPad is outside the gate, and the Android emulator here is a phone, which shows no split. Android's lines are tested on the JVM at a tablet's width; Apple's touch screens share the Mac's code, which is tested on the Mac.
- **A screen reader stepping a line:** what a step asks is tested in each shell's model, and on Android through the line's own semantics; on Apple's systems a step comes to the model through the system's own slider, which no test here steps. Nobody has listened to the lines with VoiceOver or TalkBack.
- **A split of three on an iPad:** nothing here has drawn one there; the iPad is outside the gate, and its window shares the Mac's code.
- **Windows:** not started.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.83; no change to the store.
- [x] The shells (step 2): Apple's and Android's.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-05: `lint`, `core` (1152, and the strings tool's 24), `unit` (630 on the Mac), `build`, the Mac's UI suite (95), `ios` (607 on the iPhone simulator), the iPhone's UI suite (83), `android` (748 and 43 on the JVM) and `android-device` (273 on the emulator). `ios` ran twice: the first time a test of the WebKit adapter that 093 does not touch waited its minute for a page's title and failed, early in the run on a simulator just started; alone it passed three times, the first in 41 seconds, and the gate went on from `ios` on the same commit.
