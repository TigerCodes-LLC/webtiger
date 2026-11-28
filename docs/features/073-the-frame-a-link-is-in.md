# 073 — The frame a link is in (W4)

| | |
|---|---|
| **Status** | **Designed; not built.** The engines are to be measured first (§5, step 1): what is said below of what they do is what is expected, and is marked so until it has been seen. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: privacy. It closes the gap [072](072-whose-navigation-it-is.md) §8 leaves, and comes of the same word of the owner's: cookies must not leak across sites, on any system |
| **Contract** | Designed: 1.60, `LinkOpenRequested.from` (§4) |
| **Builds on** | [072](072-whose-navigation-it-is.md): a load is the person's own or a page's, and which it is for a link opened in a tab. [018](018-link-in-new-tab.md), [022](022-picture-menu.md): how a person asks for a link, or a picture, in a tab of its own. [052](052-what-keeps-a-tab-awake.md): a script of the adapter's in every frame, which says what it sees to the adapter |
| **Last updated** | 2026-11-28 |

## 1. User story

My bank's page has somebody else's frame in it: an advertisement, a widget. A link in that frame leads to the bank itself, to an address that does something. If I click it, the engine knows the click came from the frame, which is another site's: the cookie the bank keeps for visits begun at itself stays behind.

If I press and hold it and choose "Open in New Tab", WebTiger asks only which page the link was pressed in, sees the bank's page and a link to the bank, and loads it as the bank's own: with that cookie. It should ask whose document the link is in.

## 2. What is in it, and what is not

**In:** when a person asks for a link (or a picture) in a tab of its own, the shell says with it whose document has the link: the frame's, where it is in a frame. The core holds the link against that, and no longer against the page. A link whose document is not known is loaded as a page's (072): as a visit another site sent.

**And, since it is the same knowledge:** on a Mac, a link in a frame that is clicked with ⌘ held opens in a tab of its own, as one in the page does. As the adapter is written, such a click is followed in the frame as though ⌘ were not held: 018 took only links that take the whole page somewhere. (Read from the code; to be seen in step 1.)

**Not in:** anything else of 072. Which loads are the person's own does not change; nor how a page's load is begun.

## 3. The rule

**A link opened in a tab of its own is held against the document that has it.** Where it leads to another site than that document's, by name or by scheme, its load is a page's; within that document's site it is the person's own (072 §3, with "the page" read as "the document the link is in").

**The shell says whose document it is** with the request for the tab, as that document's origin. It says nothing when it does not know, and it never guesses the page's.

**Not known is another site.** A link whose document the shell did not say is loaded as a page's. It is the safe side: a frame that keeps the shell from knowing gets no more than a frame that is known.

**What each shell can know, and how** (expected; to be measured, step 1):

| Where the person asks | What says whose document the link is in |
|---|---|
| Mac: a click with ⌘ held | WebKit says which frame a navigation came from, with its origin, when it asks whether the navigation may go |
| iPhone: the link's menu | WebKit names only the link's address to the menu. A script of the adapter's, in every frame, in the adapter's own world, says when a touch begins on a link, and where the link leads; WebKit says which frame a script's word came from. The menu's link is held against the last such word: it must be of the same address, and fresh |
| Android: the link's menu | The WebView names only the link's address. A script of the adapter's, in every frame, says when a touch begins on a link; the WebView says which frame's origin a script's word came from, and a page cannot say it for another. The pressed link is held against the last such word: of the same address, and said after the touch that became the press began |

**Why a touch's beginning, and not the menu's own event:** a menu is opened by the system, at its own time, and the page's event for it (where an engine has one) arrives beside it, not before. A touch begins before the press is long.

**What a frame can do against it, and what comes of each:**

- **Say nothing** (on Android the script runs in the page's own world, and a page can break it): the link's document is not known, and the load is a page's. Nothing gained.
- **Say another address** than the one pressed: the word does not match the pressed link, which the engine names. Not known. Nothing gained.
- **Have a word of the page's own stand in for its silence:** the page said, of a touch a moment ago, that a link of this very address is the page's. On Android a word counts only when it came after the touch that became the press began, which the adapter sees for itself; a frame that is silent then leaves nothing to count. On an iPhone the adapter does not see the touch begin, and a word counts for a short time only (§8).
- **Say it is the page:** it cannot. The engine says which frame a word came from.

## 4. The contract

**Designed: 1.60.**

- **`LinkOpenRequested.from`** (a string; a person's, and marked so): the origin of the document the link is in, as `https://example.com`, with a port where it is not the scheme's own. Empty when the shell does not know. The core holds the link against it, and against nothing when it is empty: the load is then a page's.

A shell that does not know the field says nothing, and its links are loaded as a page's.

## 5. In what order

1. **Measure,** on WebKit (Mac, iPhone simulator) and the System WebView (emulator), with the test site's two names: what goes with a link in a frame of another site that is clicked and takes the whole page to the page's own site (expected: without the cookie the site keeps for itself), and with one in a frame of the site itself in another site's page (expected: with it); whether a touch's beginning is told to a script before a link's menu is asked for, on each; whether the engine names the frame a script's word came from, and a navigation; and what a ⌘-click in a frame is to WebKit.
2. **The core:** the link is held against `from`.
3. **Each adapter** says `from`.
4. **The apps' tests,** with a frame of another site in the page.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The shell says the document's origin, and the core decides | The core decides; and it is what an engine holds a click against | The shell says only "in a frame of another site": less crosses the contract, and the rule is in three shells |
| D2 | Not known is another site | A frame that hides is not rewarded; and what is lost when a word goes astray is one page that arrives signed out, once | Not known is the page's, as 072 has it: nothing changes for a shell that says nothing, and the gap stays wherever a word can be kept back |
| D3 | A script in every frame says when a touch begins on a link | Neither engine tells a menu which frame its link is in; both tell which frame a script's word came from | Ask the page's own document what is under the finger: it needs where the finger is, which the iPhone's menu is not told, and trusts the page to say what its frames hold |
| D4 | ⌘-click in a frame opens a tab, on a Mac | It is what the key means everywhere else in the app, and in other browsers; and the adapter now knows whose the link is | Left as it is: followed in the frame |
| D5 | The word is the addresses under the finger (the link's, the picture's) and nothing else | What a script sends is from a page's world, on Android: the less it says the less there is to doubt. Whose it is, the engine says. A picture opened in a tab of its own (022) is held against its document as a link is | Also the words, and where the finger is |

## 7. Tests

To be written with each step. Foreseen:

| Where | What |
|---|---|
| The engines as they are | Step 1's measurements, kept as tests |
| The core, through the contract | A link is held against `from` and not against the page: in a frame of another site, a link to the page's own site is a page's; in a frame of the link's own site, in another site's page, the person's own; with nothing said, a page's, wherever it leads |
| Each adapter | A link in the page says the page's origin; one in a frame, the frame's; a frame whose script is broken, or that says another address, nothing; a word from before the touch counts for nothing |
| The apps | In a page that holds another site's frame, the frame's link to the page's own site, opened in a tab of its own, arrives without the cookie that site keeps for itself; the page's own link to its own site arrives with it |

## 8. What is not verified

- **Everything of §3 that is said of the engines** is expected, and not yet seen.
- **On an iPhone the adapter does not see a touch begin** but through the script: a word is fresh for a short time, and within it a frame that is silent could have a word of the page's own, of a link of the same address touched a moment before, counted for it. The address is then one the page itself offers the person. Whether a recogniser of the shell's own can say when the touch began, without getting in WebKit's way, is to be tried.
- **A link opened from the keyboard,** or by an assistive tool, begins with no touch: its document is not known, and it is loaded as a page's.
- **The choices of §6** are recommendations; the owner has not looked at them.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The engines measured, and what is found written here.
- [ ] The core.
- [ ] The adapters.
- [ ] The apps' tests.
- [ ] The gate.
