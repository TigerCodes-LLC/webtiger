# 095 — A tab dragged to a side of the window (W5, after 094)

| | |
|---|---|
| **Status** | **Built, on a Mac.** A tab of the window's row let go along the left or the right side of the place for pages is shown beside the page in front, at that side, and is the one in use; of a split of two in a window with room for three, it is the third page. A touch screen has it with its dragging (D7). |
| **Phase** | W5 of [000](000-master-plan.md) §9, split view's: "dragging a tab to a side", put off by [084](084-split-view.md) ("Dragging a tab to a side of the window, and dropping a link on one: each shell's own, and W5's later work on drag and drop") |
| **Contract** | 1.84: a tab put beside the pages the tab in front is shown with, first or last (§4) |
| **Builds on** | [084](084-split-view.md): pages side by side. [092](092-a-divider-that-moves.md) and [093](093-three-pages.md): how the width is shared, and three pages. [045](045-moving-in-the-row.md) §5b: a tab dragged on the Mac, what the drag carries, and where it may be dropped. [044](044-undo-for-the-tree.md): what is done to the row is undone. [094](094-keys-for-split-view.md) D3: left and right as the pages are drawn |
| **Last updated** | 2026-12-05 |

## 1. User story

I am reading a page and want another of my tabs beside it. I take that tab from the row and let it go at the side of the page where I want it: the two are side by side, and the one I brought is the one I am in.

## 2. What is in it, and what is not

**In:**

- **A tab of the window's row dragged over the place for pages** shows a band along its left side and one along its right. Let go in a band, the tab is shown beside the page in front, on that side, and is the one in use.
- **Of a split of two,** in a window with room for three, the tab dragged is its third page, at the end it was let go at.
- **Undone** as a split that was made.
- **On a Mac,** where a tab is dragged (045 §5b).

**Not in, each with why:**

- **A touch screen (an iPad, Android):** nothing is dragged on one yet. On the iPhone's simulator a test's hand picks a thing up and never drops it, and Android's dragging is not started (045 §9). They have this with their dragging.
- **A link, or a file, dragged from a page to a side:** a drag that carries an address is one of the tree's other drops (045), and would be the first drag to carry out of a page what a person visited. Later, with those.
- **A page put between two others, or in the place of one:** the two ends only (D1). "Split View" puts a third page after the page in use (093), which is in the middle where the page in use is the first.
- **A page of the split dragged to its other end:** nothing changes the order of a split's pages yet, and a tab of a split is offered no band (D4).
- **A Group dragged to a side:** a Group is no page.
- **Windows:** not started.

## 3. The rule

### 3.1 Where a tab is let go

While a tab of this window's row is dragged over the place for pages, **a band along its left side and one along its right** take it, each a quarter of that place's width. The half between them takes nothing: a tab moved along the row that strays onto the page is not made a split by it.

**Left and right are as the pages are drawn** (094 D3): in a window whose language reads from the right, the pages are drawn from the right, and the band on the left is the end of them.

### 3.2 What is offered

The bands are there only where a tab let go in one would be taken:

- **the tab is not the tab in front, and is of no split** (D4);
- **the split the tab in front is of, if any, has fewer than three pages** (093 D1);
- **the window has room for one more page** (084, 093): a page more each as wide as the narrowest page is, with a line between.

Elsewhere nothing is marked and nothing is dropped, as in the row (045 §5b: "a row that does not take a drop says so by not taking it").

**While a tab is held over a band,** the band is drawn in the accent colour, faintly, over the page under it: where the tab will be.

### 3.3 What is asked, and what the core does

The shell names the tab let go, the tab in front, and the end: first or last of the pages, as they are drawn. **What that means is the core's** (§4):

- **The tab in front of no split:** the two are made a split, the one let go first or last, half and half.
- **Of a split of two:** the one let go is its third page, first or last, and the split is shared evenly anew (093 D3).
- **The one let go is in front:** the page in use (D2).
- **Undone** as a split that was made: "Undo Split View" (044, 084).
- **Refused,** changing nothing, as "Split View" with a tab named is: a tab there is none of, the tab in front itself, a tab of another row, a split of three, and a tab of a split. The shell offers none of these a band; the core refuses them all the same.

A page that comes into sight and is asleep is woken, as for any split (084).

## 4. The contract

**1.84:** `PutBeside`, a Request:

```proto
// Since 1.84. A tab put beside the pages the tab in front is shown with
// (095): a tab of the row let go at a side of them. Of no split, the two
// are made one, the tab put beside first or last, half and half; of a split
// of two, the tab is its third page, first or last, and the split is shared
// evenly anew. The tab put beside comes in front, and an undo takes it out
// of the split as it takes a split made. Answered with SplitMade; or
// "tab.unknown" (its field says which), "split.same_tab" (the tab in front
// itself), "split.another_row", "split.full" (the split has three pages)
// and "split.already" (the tab to be put beside is of a split), as SplitTab
// is.
message PutBeside {
  uint64 tab_id = 1;
  uint64 front_tab_id = 2;
  bool first = 3;
}
```

Nothing new is kept: a split is kept as it is (084), whichever way it was made.

## 5. In what order

1. **The core:** `PutBeside`, and its tests through the contract.
2. **Apple's shell, on the Mac:** the bands, what each asks, and the tests.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A band at either side of the place for pages, each a quarter of its width; the half between takes nothing | A drop at a side is what is meant to make a split; a tab moved along the row that strays onto the page is not | Halves, so that the whole page takes a drop; a band between each two pages too, to put one in the middle |
| D2 | The tab let go is the one in use | It is what was reached for, as the empty tab that "Split View" opens is the one in use (084) | The page in front stays in use, and the one let go is beside it |
| D3 | Of a split of two with room for three, the tab let go is its third page at that end | Three are the most (093 D1), and the pages there are stay | It takes the place of the page at that end, which is a tab by itself again |
| D4 | No band for the tab in front, a tab of a split, a split of three, or a window with no room | A band where nothing would be taken is a promise broken | A tab of another split leaves it for this one |
| D5 | Undone as a split made: "Undo Split View" | One thing done, one thing undone, in the words there are | Words of its own ("Undo Put Beside") |
| D6 | Left and right as the pages are drawn | As the keys (094 D3) | First and last in the split's order, which is the other way round where the language reads from the right |
| D7 | The Mac first; touch screens with their dragging | A tab is dragged on the Mac alone (045) | Wait for every system |

## 7. Tests

- **The core** (`Core/crates/wt-app/tests/put_beside.rs`, seven, through the contract against the scripted engine): a tab put beside a tab of no split, first and last, half and half, in front, and nothing loaded for it; beside a split of two, first and last, the split the one it was and shared evenly anew, and last after the last page where the page in use is the first; refused for a tab there is none of (each field), the tab in front itself, a tab of another row, a tab of a split, and a split of three, each changing nothing; a tab put beside that is asleep woken, and no other; undone, of no split and of a split of two, whose shares come back as they were; kept across a quit; in a private window.
- **Apple's shell** (`Packages/Tests/WTUITests/PutBesideTests.swift`, three, against a scripted core, on the Mac and on the iPhone simulator): which tabs are offered the bands (a tab of no split, beside the tab in front of no split or of a split of two; not the tab in front, a tab of a split, or a tab the row has not; none before the window is open, where it has no room for one more page, beside a split of three, or in a short window); which band a point is in (a quarter of the width along either side; none in the half between, nor where there is no place); and what the core is asked for a tab let go in each: the tab, the tab in front, and first or last, from the left and from the right, and nothing for a tab that would not be taken.
- **The app** (`Apps/WebTiger/UITests/PutBesideTests.swift`, one, on the Mac, with the real core and WebKit): of three tabs, the last in front, the first let go in the middle of the page: nothing; let go along the page's right side: two pages, it on the right and in use (the address field is its own), and both tabs of the split; the second let go along the left side of the two: three pages, it first and in use, and the two there were as they were; "Undo Split View": it is in front by itself, of no split, and the two there were are a split still. Nothing is loaded for any of it.
- **Dragging, 045's tests** (since this): `DraggingModelTests` on the Mac, one more: a drag SwiftUI did not ask for anew holds the thing whose place it began over, and not a place it comes over next; over the end of a part, or in no window, none is known to begin; and it is over a moment after the button is up, and not at once. `DraggingTests`, one more: of two tabs each let go on the address field, which takes none, nothing moves, and the first, dropped on the button for a new tab, is the last (§8).

**The core changed on purpose:** twenty-six changes to the model's part and the dispatcher's (each refusal left out, or said as another; a split of three let through, or a fourth page given; the split looked for being the tab put beside's and not the tab in front's; in a split of two, first or last put second, or the two swapped; in a new split, the two swapped, the tab always first, or the width not shared half and half; a third page keeping the shares there were, or made a split of its own; the tab in front left in front; the answer naming the tab that was in front, by the model or by the dispatcher, or no split; a tab in front there is none of not refused by its field, or by the other; nothing kept to undo, or undone as another thing; and a tab that is asleep not woken), against these tests: all caught.

**The shell changed on purpose:** eighteen changes to Apple's model (the bands offered to a tab where the window has no room, to the tab in front, to a tab of a split, and to a tab the row has not; the bands a third of the width, either taking its edge, the two swapped, or the middle the right band; the way the language reads not heeded, first and last swapped, the tab in front not named, a tab that would not be taken asked for, and nothing asked; and, of a drag of the row, the thing held not taken from the place it began over, a drag begun over the end of a part, a place it comes over changing what it holds, and a drag never over), against the package's tests on the Mac: all caught. Seven that only the app can show (the place for pages never listening, every tab put on the right, the two sides swapped, the middle taking a tab, the band read from how far down, the pages taking no tab, and the thing held not taken from the place a drag began over), against the Mac's UI tests of a tab dragged to a side and of a tab dragged again: all caught (the fourth written again, as the first try did not compile).

## 8. What is not verified

**Found by test, as it was built:**

- **A web view takes a dragged tab for itself.** SwiftUI hands a thing of the row on to the system as a file to come (the kinds a drag of the row carries are a promised file's), and a web view of WebKit's takes such a file: a tab held over a page was the page's. Nor do the window's own drop places, SwiftUI's, hear a drag over a view of the system's at all, a web view or another. So the place for pages has a view of the system's laid over it, which takes no press, and listens for a drag of the row only while one goes on: a file another app hands on, let go over a page, is still the page's.
- **Nothing tells the thing dragged that its drag is over,** wherever it was let go and whatever took it. While a drag of the row goes on the button is looked at, every 50 ms, and the drag is over four looks after it is let go: a drop is done as the button is let go, and the place for pages must still be listening then.
- **SwiftUI does not always ask for the thing dragged anew.** For a drag that was let go where nothing took it, SwiftUI keeps what it was given, and hands it on again the next time that thing is dragged, without asking. The app took the thing last picked up for the thing dragged: of two tabs each let go on nothing, the first dragged onto "New Tab" moved the other (a fault of [045](045-moving-in-the-row.md)'s, found here). A drag begins over the thing dragged, which is a place of the row; so where SwiftUI does not ask, the thing a drag holds is now the thing of the place it began over.

**Not verified:**

- **The band as it is drawn:** a band is drawn only while a tab is held over it, which no picture holds and the app's test cannot stop to look at. The test sees what a tab let go does, not the band.
- **A window whose language reads from the right:** which end a band is, is the model's, tested both ways. A drop's place is read by the view of the system's laid over the place, from its left, as such a view reads every point; the band is drawn on its side as drawn (a probe on 2026-12-05: in a view drawn from the right, SwiftUI gives a part's frame from the left, and turns an offset the other way). A drop in such a window is not tried, as no test runs the app in such a language.
- **A tab of another window:** a band takes a tab of its own window's row only, as a place of the row does (045 §5b, the drag names its window); no test drags from one window to another.
- **The iPad and Android:** nothing is dragged on a touch screen yet (D7).
- **Windows:** not started.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1).
- [x] Apple's shell, on the Mac (step 2).
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-05: `lint`, `core` (1159, and the strings tool's 24), `unit` (637 on the Mac), `build`, the Mac's UI suite (98), `ios` (613 on the iPhone simulator), the iPhone's UI suite (83), `android` (754 and 43 on the JVM) and `android-device` (273 on the emulator).
