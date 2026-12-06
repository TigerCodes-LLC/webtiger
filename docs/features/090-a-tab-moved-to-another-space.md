# 090 — A tab moved to another Space (W2, after 089)

| | |
|---|---|
| **Status** | **Built, on every system that is built here.** "Move to Space…" in a tab's own menu (on a Mac in the File menu, for the tab in front) opens a page that lists the other Spaces and says which have other logins; a Space pressed is where the tab goes. With the same logins its page goes with it; with other logins it arrives asleep at its address, and loads when it is looked at, under the logins of the Space it is now in. |
| **Phase** | W2 of [000](000-master-plan.md) §9; 000 §5.6's "Moving a Site between Spaces with different logins reloads it under the new ones, and says so" |
| **Contract** | **1.80** (§4): a tab moved to another Space |
| **Builds on** | [024](024-several-spaces.md): a tab is in the Space it was opened in, and in no other. [039](039-sites.md), [041](041-groups.md), [042](042-favourites.md): Sites, with their Groups and Favourites. [045](045-moving-in-the-row.md): a tab moved within its row. [053](053-a-tab-sleeps-by-itself.md): a tab asleep at its address. [084](084-split-view.md): tabs shown side by side |
| **Last updated** | 2026-12-01 |

## 1. User story

A link from a friend opened in "Home", and it is about work. I open the tab's menu, choose "Move to Space…", and then "Work". The tab is gone from Home's row and is the last of Work's. Work has its own logins: the page said so, under Work's name, and when I go to Work and look at the tab, its page loads there, as whoever I am at work.

## 2. What is in it, and what is not

**In:**

- **A tab is moved to another Space,** in its window: out of the row it is in, and to the end of the other Space's. A tab that is no Site goes among the tabs; a Site goes among the Sites, as a Site.
- **Where the two Spaces have the same logins, its page goes with it,** alive, as it is.
- **Where they have other logins, its page does not:** the web view is closed, and the tab arrives asleep at the address it showed. It loads when it is next looked at, under the logins of the Space it is now in. **The page that asks which Space says so** under each Space that has other logins, before the choice is made.
- **The window stays where it is.** The row the tab left shows the tab that a closed tab would have left in front; an empty tab, where it was the only one.

**Not in, each with why:**

- **A Site's Group, and its place among the Favourites.** A Group is its Space's; a Favourite is one of its row's few. A Site moved is a Site in no Group, and no Favourite: it can be put in either where it now is.
- **Undo.** The line of things to undo is a Space's ([044](044-undo-for-the-tree.md)); a move between two is neither's. Moved back by hand, the tab is back.
- **Moving a whole Group,** or several tabs at once.
- **Dragging a tab onto a Space.** There is no place to drop it yet: the list of Spaces is a sheet.
- **A private window:** nothing leaves it for a Space, and nothing of a Space is moved into it.
- **Moving to another window.** A tab goes to the same window's row of the other Space. (Since designed: [097](097-a-tab-moved-to-another-window.md).)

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

At the end of the other Space's row in the same window: a tab after the last tab, a Site after the last Site that is in no Group. Where the window has not shown that Space in this run, its row is made first, as when the window is shown it; the tab is then its last. It is not brought in front there: the tab that was in front of that Space still is. **But one case, as built:** where that row's only tab is the empty one it was left with when its last tab was closed or moved away, the tab takes that one's place, as a tab that is brought back does ([033](033-a-closed-tab-comes-back.md)), and is then the row's only tab and the one in front. (Moved there and back, a tab would otherwise leave an empty tab behind it each time.) An empty tab a person opened, and the one a new Space begins with, stay. In front of a Space that is not shown, it sleeps on until the Space is.

### 3.4 What the window shows

The Space it showed. In the row the tab left, what closing it would have left in front: the tab it was shown beside, else the tab that opened it, else the next, else the one before; and an empty tab where the row would have none.

### 3.5 What is refused

`tab.unknown`; `space.unknown`; `tab.private` (a private window's tab).

## 4. The contract

**1.80, as built.**

- **`MoveTabToSpace { tab_id, space_id }`** → `Ack`, or a code of §3.5. The models have changed when the request's function returns; what it waits for is the shell closing the web view (other logins), and the loading of a sleeping tab that came in front in the row the tab left.
- `SpacesPage` already says which Spaces share logins (`SpaceSummary.logins`): a shell knows from it which Spaces to mark.
- Nothing new is asked of a shell: a web view that does not come is closed with `WebViewDestroy`, as a closed tab's is.

**As built, beyond §3:**

- **A tab's time out of sight ([049](049-tidying-temporary-tabs.md)) begins again where it arrives.** A tab that was out of sight for a day in a Space that tidies after a month is not tidied at once by a Space that tidies after twelve hours.
- **A download that waited for an answer in a page that did not come is stopped,** as when its tab is closed: there is nobody to ask. With the same logins it waits on, with its page.
- **A page that came with its tab is under Guard as its new Space says** ([067](067-guards-switches.md)): the switches are told which web view is whose with the change.
- **An empty tab arrives empty,** whatever the logins: it has nowhere to wake.
- **The state kept for a tab ([051](051-a-tabs-kept-state.md)) is dropped with the page,** with other logins: a tab that was asleep already arrives asleep at the same address, and wakes there anew.

## 5. In what order

1. **The core:** the model's move, with the page or without it; the request; the scripted engine.
2. **The shells:** "Move to Space…" in a tab's menu, and the page it opens, with the Spaces and what other logins mean.
3. **The gate,** over both (they were built on one day, and one gate was run over the two).

## 5a. The shells, as built

**The command** is "Move to Space…": on a touch screen and on Android in a tab's own menu (a long press), after "Move to Group"; on a Mac in the File menu, after "Move to Group", for the tab in front. Any tab of a Space's has it, an empty one too. A private window's tabs do not: on a Mac the command is grey there.

**It opens a page, and not a menu of Spaces** (D9 as built). The Spaces are asked of the core as the page opens, so that it lists what there is now; a menu would be drawn from what was listed when the list of Spaces was last open, or from nothing. And a page has room for the sentence that a menu's item has not.

**The page** has a heading, "Move to Space"; one sentence, "The tab leaves this Space and goes to the end of the one you choose."; a row for every Space but the one the tab is in, in the core's order, each with its colour's mark, its icon and its name, and, **under a Space whose logins are not those of the Space the tab is in, "Other logins: its page loads again there."**; and "Cancel". With no other Space it says "There is no other Space yet." A Space pressed sends `MoveTabToSpace`; done, the page closes. Refused, it stays, and says why above "Cancel": "That Space isn't there any more.", "That tab isn't there any more.", or, for anything else, "The tab couldn't be moved."

**Which Spaces have other logins** is worked out from what the core listed (`SpaceSummary.logins`), by one function in each shell, which is tested. Where the list does not have the Space the tab is in, every Space is said to have other logins: the safe thing to say of logins nothing is known of.

**An answer that comes late** (the page was put away and opened for another tab meanwhile) neither closes that other page nor is said on it.

**The phone's switcher makes way for the page** ([047](047-the-phones-switcher.md)), as it does for the page of a Group: on Apple's systems the switcher is a sheet, and a page of the window's own cannot be shown over it. On Android the page is drawn over the switcher, as every page of the window's is.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | With the same logins the page goes with the tab, alive | Nothing about the page has changed: loading it again would lose what was typed in it, for no reason | Always arrive asleep: one path, and a page lost |
| D2 | With other logins the tab arrives asleep at its address, and loads when looked at | The plan's "reloads it under the new ones". Asleep, because the window does not show it: a page nobody looks at is not loaded | Load it at once, behind: a page fetched under new logins before anyone asked to see it |
| D3 | Its way back and forward is left behind with other logins | Pages reached while signed in as somebody else are not this Space's to go back to | Keep it: a "back" that leads to a page of another account's |
| D4 | The page says "Other logins: its page loads again there." under each such Space, before the choice | The plan's "and says so"; said before, it can still be declined | Say it after, in a notice that goes away |
| D5 | The window stays on the Space it shows | The person was looking at this Space; the tab was the thing sent away | Follow the tab: the window jumps to another Space on a menu's press |
| D6 | A Site arrives as a Site in no Group, and no Favourite | Groups and Favourites are the other Space's own | Make a Group of the same name there; keep it a Favourite while there is room |
| D7 | It lands last in its part of the row, and not in front | The least surprise in a row nobody is looking at | First; or in front |
| D8 | No undo in the first cut | The undo line is a Space's | A line of the window's |
| D9 | In a tab's own menu, under "Move to Group"; as built it opens a page that lists the Spaces (§5a) | It is the same kind of thing, for the same tab | A menu of the Spaces within the menu: no room for the sentence, and an old list; the command bar; dragging |

## 7. Tests

**The core** (`Core/crates/wt-app/tests/space_move.rs`, thirteen, through the contract against the scripted engine): with the same logins the page goes with the tab, nothing is closed or loaded, a download that waits in it waits on, and the window stays; with other logins the web view is closed and no other, the download that waited is stopped, the tab is asleep where it was and loads there anew under the other Space's logins, from no kept state and with no way back, and a late word from the closed web view changes nothing; a Site arrives as a Site, in no Group and no Favourite, awake with the same logins and asleep at its home with others, before the other Space's tabs; a tab shown beside another leaves that showing; what is refused (no such tab, no such Space, a private window's row as a Space, a private window's tab) changes nothing and asks nothing of the shell, and a tab moved where it is stays; a Space the window has not shown has its kept tabs with the moved one last, and it is there after a quit; the tab that comes in front in the row that was left is woken; a tab's time out of sight begins again; an empty tab arrives empty; Guard is as the new Space says; a tab takes the place of the empty tab a row was left with, and is in front there, while the empty tab a new Space began with stays; in front of a Space that is not shown it is not loaded until the Space is; and an empty tab a row was left with stays once the person has gone somewhere in it.

**Changed on purpose** (28 changes to the model's move and the request, each against those tests): all caught. Four were not at first: a state kept under the other logins (the test's state was dropped from the store by another line, which was then the only one needed: the two were made one); a Site's Group kept (the tests did not look at a tab's Group); a tab's time carried over (the Space it left had no time, so there was none to carry); and a tab with a page taken for the empty one a row was left with (no test had put a page in one).

**Apple's shell** (`Packages/Tests/WTUITests/SpaceMovingTests.swift`, ten, against a scripted core, on the Mac and on the iPhone simulator): the page opens for the tab asked about and asks for the Spaces anew each time; the menu bar's command is for the tab in front; a Space pressed sends the tab the page was opened for to that Space, and the page closes; a refusal is said by a code the page has words for, however the core says no (an error answered, an error thrown, an answer that is neither), and the page stays; a private window opens no page and asks the core nothing; with no page open nothing is moved; the choices are every other Space, each with whether its logins are others; a refusal's words; and, against a core whose answer the test holds back, a late refusal is not said on a page opened for another tab, and a late yes does not close it.

**Android's shell** (`Android/app/src/test/…/ui/SpaceMovingTest.kt`, ten, the window drawn over a scripted core): a tab's menu has the command, and it opens the page, which lists the other Spaces and says "Other logins: its page loads again there." under the one whose logins are others and under no other; a Space pressed is where the tab goes, and the page closes; an empty tab has the command too; each refusal's words, and the page stays; "Cancel" and the system's Back put the page away with nothing moved, and the Spaces are asked for anew when it opens again; the only Space has nowhere to send a tab; a private window's tab has no such command, and its model asks nothing; a late answer changes nothing on another tab's page; the choices; the codes. **Through the real core** (`ThroughTheCoreTest`, one): the page's model moves a tab to a Space with the same logins, and the device's page is not closed and none is made; then on to a Space with other logins, and its page is closed, the tab sleeps there, and looked at it has a page made for it at the same address with the other login set; and a Space that is not there is refused by the core's code.

**On the emulator** (`AppSpacesTest`, at the end of the test that makes the suite's Spaces, with the real core and the System WebView): Office has logins of its own and its tab says nobody is signed in; from the tab's menu the page opens and says of Home and of Project that their logins are others; moved to Project, the tab leaves Office with an empty tab, the window stays, and the site is not asked again until the tab is pressed in Project, where it is asked once and the tab says who is signed in there. Moved on to Home, whose logins are Project's, the page says nothing of other logins under Home, and in Home the tab shows its page, for which the site is not asked again. Android's accessibility checks pass over the menu and the page. (They are ended before the strip is scrolled to a second tab: a tab left half out of sight at a scrolling row's edge is narrower than a finger, and the check says so of it.)

**Pictures** (three states on each system, light and dark; every one looked at): the page with the catalogue's Spaces, one of which shares the tab's logins and two of which do not, one with a name as long as a name can be; the same refused; and with no other Space.

**The app** (`Apps/WebTiger/UITests/SpaceMoveTests.swift`, two, on the Mac and on the iPhone simulator, with the real core and WebKit): Home is signed in to the test's site and Work has logins of its own; a tab of Home's that says who is signed in is moved to Work: the page says Work has other logins, and does not offer Home; the tab leaves Home's row and the window stays on Home; the site is not asked again until the tab is pressed in Work, where it loads once and says nobody is signed in. And Project shares Home's logins: Home's only tab is moved to it, the page says nothing of other logins, Home is left with an empty tab, and in Project the tab shows the page it had, for which the site was asked once and not again. Apple's accessibility audit passes over the page. And on the iPhone (`SwitcherTests`, one more): a row's menu in the switcher has the command; chosen, the page is shown and the switcher is gone from under it; with one Space the page says there is no other; "Cancel" puts it away, and nothing was loaded. **Without the change that has the switcher make way, that test fails** (run once so, on the iPhone simulator: the page never comes).

**The shells changed on purpose:** 27 changes to Apple's model and to what its page offers, each against the package's tests on the Mac: all caught. 33 changes to Android's model, its page and the command in a tab's menu, each against the JVM's tests: all caught; one was not at first (a refusal said by whatever code the core gave: the codes the test used had no words anywhere, so the page said the same either way; it now uses one that has words of its own on another page). And six changes that only the app's own tests can see (the line of other logins under every Space, and under none; a row that moves to another Space, and one that moves nothing; the page listing from another Space than the tab's; the menu bar's command opening nothing), each against the Mac's two UI tests: all caught.

## 8. What is not verified

- **On an Android device, one path only, on the emulator.** A device test may not make a Space (the suite's tests share one core, and nothing takes a Space's number back), so the move is driven at the end of the one test that makes the suite's Spaces, among those: a tab's menu and the page, one move to other logins and one to the same. A refusal, "Cancel", Back and an empty tab are the JVM's tests'. No phone.
- **That the command is grey in a Mac's private window, and absent from a private window's tab's menu on a touch screen,** is held by the model's test of what it reads (`canMoveToSpace`), and on Android by a test of the menu; no test of Apple's looks at the menu itself there.
- **That a refusal is drawn on Apple's page in the app.** The model's tests hold what the page reads, and the pictures what it looks like; no test of the app presses a Space that has gone meanwhile.
- **A real device,** of any system; **an iPad**; a page that is playing sound or holds a camera as it is moved with the same logins (the page is not touched, and nothing was seen to go wrong; nothing was looked for either).
- **A press on two Spaces in the time one answer takes** moves the tab twice: the second request goes too. Nothing stops it, and nothing was seen to need to.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): contract 1.80.
- [x] The shells (step 2): Apple's and Android's.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-01: `lint`, `core` (1124, and the strings tool's 24), `unit` (616 on the Mac), `build`, the Mac's UI suite (92), `ios` (593 on the iPhone simulator), the iPhone's UI suite (82), `android` (725 and 43 on the JVM) and `android-device` (273 on the emulator).
