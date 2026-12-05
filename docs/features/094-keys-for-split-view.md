# 094 — Keys for split view (W5, after 093)

| | |
|---|---|
| **Status** | **Built, on every system that is built here.** ⌘\ (Ctrl+\ on Android) makes a split of the tab in front, or ends the split it is of; ⌥⌘← and ⌥⌘→ (Ctrl+Alt+Left and Ctrl+Alt+Right) make the page on the left or on the right of the one in use the one in use, as the pages are drawn. The Mac's View menu and the command bar have the same. |
| **Phase** | W5 of [000](000-master-plan.md) §9, split view's keys, put off by [084](084-split-view.md) ("Neither has a key yet") and by [093](093-three-pages.md) D9 ("Menus and keys for split view are put off together") |
| **Contract** | Nothing new (§4): each key asks what a press or a command already asks |
| **Builds on** | [084](084-split-view.md): pages side by side, one in use, the keyboard following it on a Mac (D13). [093](093-three-pages.md): three pages. [035](035-tabs-by-key.md) and [036](036-androids-keys.md): the window's keys on the Mac and on Android |
| **Last updated** | 2026-12-05 |

## 1. User story

I read with two pages side by side and write in a third. My hands are on the keyboard: I want to go to the page beside the one I am in, and to make a split or end one, without the mouse.

## 2. What is in it, and what is not

**In:**

- **A key for "Split View" and "Close Split",** the one command with two names (084): it makes a split of the tab in front, or ends the split it is of.
- **A key for the page on the left, and one for the page on the right,** in a split that is shown: that page is the one in use, and the keyboard goes with it.
- **The same in the Mac's View menu and the command bar,** where it can be done.
- **On a Mac, an iPad with a keyboard, and Android with a keyboard.**

**Not in, each with why:**

- **A key for an even share each:** a double-click on a line does it (092 D3, 093 D7), and a key that is seldom wanted is a key to learn for little.
- **A key for a third page:** "Split View" in the command bar gives a split of two its third page (093 D9); the key is the menu item's, which ends a split.
- **A key to move a line:** a screen reader steps it (092 D5); a key of the window's for it is a W10 question, with the rest of keyboard access.
- **Windows:** not started.

## 3. The rule

### 3.1 The keys

| Mac and iPad | Android | What |
|---|---|---|
| ⌘\ | Ctrl+\ | "Split View": a split of the tab in front and an empty tab beside it, where there is room (084); "Close Split" where the tab in front is of a split |
| ⌥⌘← | Ctrl+Alt+Left | The page on the left of the one in use is the one in use |
| ⌥⌘→ | Ctrl+Alt+Right | The page on the right of the one in use is the one in use |

**Left and right are as the pages are drawn**: the page on the left is the one drawn on the left, whichever way the window's language reads. At either end there is no page beside, and the key does nothing; it does not go round to the other end.

**The keys act on a split that is shown.** In a window too narrow for its split, which shows the page in use alone (084, 093 D6), the keys for the pages beside do nothing; "Close Split" still ends the split.

**A key that does nothing is no mistake** (035 D2): nothing is said, and in the Mac's menu the item is grey.

### 3.2 What a key asks

What a press or a command asks already: the page beside is made the one in use as a press in it makes it (084: the core is asked to bring its tab in front); "Split View" and "Close Split" ask what the menu item asks. On a Mac the keyboard follows the page in use (084 D13), so what is typed next goes to the page the key went to.

### 3.3 Menus and the command bar

- **The Mac's View menu:** "Split View" (or "Close Split") with ⌘\, and after it "Page on the Left" (⌥⌘←) and "Page on the Right" (⌥⌘→), each grey where it can do nothing. An iPad with a keyboard has the same keys, as it has the window's other keys, on buttons nobody sees (035).
- **The command bar:** "Page on the Left" (`split.left`) and "Page on the Right" (`split.right`), each where there is such a page.

## 4. The contract

Nothing new: the core is asked to bring a tab in front (`ActivateTab`), to make a split (`SplitTab`) or to end one (`EndSplit`), as before.

## 5. In what order

1. **Apple's shell:** the page on either side of the one in use, as drawn; the menu's items and keys; the command bar's two commands.
2. **Android's shell:** the keys, and the command bar's two commands.
3. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | ⌘\ (Ctrl+\ on Android) for "Split View" and "Close Split" | A backslash is a line between two halves, and code editors split with it; no key of WebTiger's has it | ⌥⌘S; ⌃⇧= |
| D2 | ⌥⌘← and ⌥⌘→ (Ctrl+Alt+Left and Ctrl+Alt+Right on Android) for the page on the left and on the right | The arrows say which way. On a Mac ⌥⌘ with an arrow is no key of a text field's and none of WebTiger's. On Android Ctrl and Alt with an arrow type nothing on any keyboard, as they may with a letter (036) | ⌥⌘← and ⌥⌘→ for the tab before and after, as some browsers have them; ⌃Tab going through the pages of a split first |
| D3 | Left and right as drawn | A key that says left goes left, in any language | Before and after in the split's order, which is the other way round in a language read from the right |
| D4 | No going round at the ends | Three pages are few: the end is a place to stop, and a key held down asks once (036) | From the last to the first |
| D5 | The keys for the pages beside act on a split that is shown | What is not on the screen is not beside anything | They act on the split however narrow the window, bringing a page in front that then fills it |
| D6 | No key for an even share each, a third page, or a line | Each has its way already (092 D3 and 093 D7, 093 D9, 092 D5); keys are few | ⌥⌘= for an even share each |

## 7. Tests

**Apple's shell** (`Packages/Tests/WTUITests/SplitKeysTests.swift`, three, against a scripted core, on the Mac and on the iPhone simulator): the page on the left and on the right of the one in use, in a split of two and of three; none at either end; none where the window has no room to show the split, or is short; none of pages that are no split of the tab in front; and the other way round where the language reads from the right. What each asks of the core, and nothing asked where there is no such page. The command bar's "Page on the Left" and "Page on the Right" where there is such a page, their words, and what each asks, from the left and from the right. (`SplitModelTests.swift`'s test of the command bar now looks at "Split View" and "Close Split" alone.)

**Android's shell** (`Android/app/src/test/…/ui/SplitKeysTest.kt`, six, on the JVM): the same of the model and the command bar; which key asks for what (Ctrl+\ for "Split View", Ctrl+Alt+Left and Ctrl+Alt+Right for the pages beside; none of them by itself, with Shift or with the system's own key; Ctrl+Alt with Up, Down or a letter still nothing; Alt and an arrow still back and forward); and the window, drawn over a scripted core 1,000 dp wide, answering each key as the activity hands it on: the page on either side of the middle one, nothing at an end, "Close Split" and then "Split View", and nothing beside where there is no split. Drawn from the right, the last page is leftmost, and the keys and the command bar go as the pages are drawn. (`KeysTest.kt` no longer expects Ctrl+Alt+Left to be nobody's.)

**The app** (`Apps/WebTiger/UITests/SplitTests.swift`, one more, on the Mac, with the real core and WebKit): with no split, "Page on the Left" and "Page on the Right" are grey in the View menu. ⌘\ makes a split of the page there is and an empty tab beside it, in which an address typed loads; "Page on the Left" can be chosen and "Page on the Right" is grey. ⌥⌘← makes the first page the one in use (the address field is its own), and the two items are the other way round; ⌥⌘← again does nothing; ⌥⌘→ makes the second page the one in use again; nothing is loaded for any of it. ⌘\ ends the split, with both tabs kept and neither of a split, and both items grey; and ⌘\ makes one again, an empty tab beside the page in front.

**The shells changed on purpose:** ten changes to Apple's model and command bar (left and right swapped; the way the language reads not heeded; the page in use its own neighbour; an end going round to the other; a split that is not shown having pages beside it; nothing asked of the core; and the command bar's two commands offered always, swapped, misnamed, or forgetting the way the language reads), against the package's tests on the Mac: all caught. Five that only the app can show (⌘\ moved to another key, "Close Split" grey, "Page on the Left" grey nowhere, ⌥⌘← going right, and ⌥⌘→ moved to another key), against the Mac's UI test: all caught (the third written again, as the first try left a name unused and did not build). Thirteen to Android's keys, model, window and command bar, against the JVM tests: all caught. None was made to the iPad's buttons nobody sees, which no test here presses, nor to the menu's reading of the window's direction (§8).

## 8. What is not verified

- **The iPad's keys:** the iPad is outside the gate, and nothing here has pressed ⌘\, ⌥⌘← or ⌥⌘→ on one. They are on its buttons nobody sees, as the window's other keys are (035), and each asks what the Mac's menu item asks.
- **The Mac's menu in a language read from the right:** which page is on which side is the model's to say, and is tested from the right as well; the menu reads the window's direction as the items that move a tab along the row do (045), and no test runs the app in such a language.
- **Android's keys on a device:** the emulator here is a phone, which shows no split, and the device suite presses no key. The keys are tested on the JVM, handed to the window as the activity hands them on.
- **Windows:** not started.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Apple's shell (step 1).
- [x] Android's shell (step 2).
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-05: `lint`, `core` (1152, and the strings tool's 24), `unit` (633 on the Mac), `build`, the Mac's UI suite (96), `ios` (610 on the iPhone simulator), the iPhone's UI suite (83), `android` (754 and 43 on the JVM) and `android-device` (273 on the emulator).
