# 095 — A tab dragged to a side of the window (W5, after 094)

| | |
|---|---|
| **Status** | **Being built: the core is (step 1); Apple's shell is next.** |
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
- **Apple's shell,** against a scripted core: which tabs are offered a band and where the window has room; which end each band is, from the left and from the right; what is asked of the core.
- **The app** (on the Mac, with the real core and WebKit): a tab dragged from the row to the band on the right of the page: two pages, the one dragged on the right and in use (the address field is its own); another dragged to the band on the left: three pages, it first; let go in the middle of the page: nothing; undone.

**The core changed on purpose:** twenty-six changes to the model's part and the dispatcher's (each refusal left out, or said as another; a split of three let through, or a fourth page given; the split looked for being the tab put beside's and not the tab in front's; in a split of two, first or last put second, or the two swapped; in a new split, the two swapped, the tab always first, or the width not shared half and half; a third page keeping the shares there were, or made a split of its own; the tab in front left in front; the answer naming the tab that was in front, by the model or by the dispatcher, or no split; a tab in front there is none of not refused by its field, or by the other; nothing kept to undo, or undone as another thing; and a tab that is asleep not woken), against these tests: all caught.

## 8. What is not verified

Written as it is built.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1).
- [ ] Apple's shell, on the Mac (step 2).
- [ ] The gate.
