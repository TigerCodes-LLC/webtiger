# 073 — The frame a link is in (W4)

| | |
|---|---|
| **Status** | **Built, in the core and on both engines.** The engines were measured first (§3.1), and what was found is kept as tests; it changed the rule that had been designed (D3). The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: privacy. It closes the gap [072](072-whose-navigation-it-is.md) left, and comes of the same word of the owner's: cookies must not leak across sites, on any system |
| **Contract** | 1.60: `LinkOpenRequested.from` and `LinkOpenRequested.framed` (§4) |
| **Builds on** | [072](072-whose-navigation-it-is.md): a load is the person's own or a page's, and which it is for a link opened in a tab. [018](018-link-in-new-tab.md), [022](022-picture-menu.md): how a person asks for a link, or a picture, in a tab of its own. [052](052-what-keeps-a-tab-awake.md): a script of the adapter's in every frame, which says what it sees to the adapter |
| **Last updated** | 2026-11-28 |

## 1. User story

My bank's page has somebody else's frame in it: an advertisement, a widget. A link in that frame leads to the bank itself, to an address that does something. If I click it, the engine knows the click came from the frame, which is another site's: the cookie the bank keeps for visits begun at itself stays behind.

If I pressed and held it and chose "Open in New Tab", WebTiger asked only which page the link was pressed in, saw the bank's page and a link to the bank, and loaded it as the bank's own: with that cookie. It should ask whose document the link is in.

## 2. What is in it, and what is not

**In:** when a person asks for a link (or a picture) in a tab of its own, the shell says with it whose document has the link, as the engine says it: that document's origin, and whether it is a frame's. The core holds the link against that, and no longer against the page it has for the tab. A link in a frame is loaded as a page's (072), whatever the frame; so is a link whose document the shell did not say.

**And, since it is the same knowledge:** on a Mac, a link in a frame that is clicked with ⌘ held opens in a tab of its own, as one in the page does, wherever it would have taken the frame. Before, such a click on a link that stays in its frame was followed there as though ⌘ were not held: 018 took only links that take the whole page somewhere.

**Not in:**

- **Anything else of 072.** Which other loads are the person's own does not change; nor how a page's load is begun.
- **Link cleaning** ([068](068-link-cleaning.md)) still asks which page a link was pressed in. A frame's link to the page's own site is not cleaned; it was not before.
- **The Mac's menu.** Its "Open Link in New Tab" is WebKit's own navigation (018, 006), which the engine already begins as the document's that has the link.

## 3. The rule

**A link opened in a tab of its own is held against the document that has it.** Where it leads to another site than that document's, by name or by scheme, its load is a page's; within that document's site it is the person's own (072 §3, with "the page" read as "the document the link is in"). It is the engine's word for the document, at the moment of the press, and not the page the core has for the tab: a page may have gone elsewhere since.

**A link in a frame is a page's, whatever the frame.** Of a click in a frame an engine asks about more than the frame: WebKit asks about every document the frame is in, the System WebView about the frame's alone (§3.1). A shell is told whose document a link is in, and not what that document is in. So the core takes the side on which a link opened in a tab **never carries more than a click on it would**, on either engine: a frame's link arrives as a visit another site sent.

**Not known is another site.** A link whose document the shell did not say is loaded as a page's. A frame that keeps the shell from knowing gets no more than a frame that is known; and the shell never guesses the page's.

**What a person sees:** nothing new, but for a site that withholds something from a visit sent by another site. There a link in a frame, or one the shell could say nothing of, opened in a tab of its own, arrives for that one page not signed in.

### 3.1 What the engines do, as measured

Measured on 2026-11-28 with the test site's two names, a cookie of each kind kept at one of them, and a page that holds a frame whose page is one link (`/holds-a-link`, `/framed-link`): on WebKit (this Mac, and the iPhone simulator) by a click made in the frame as a person's is, and on the System WebView (the emulator) by a touch. What the site was asked with, by its own record:

| A link in a frame, clicked | WebKit | The System WebView |
|---|---|---|
| Another site's frame in a site's own page; the link takes the whole page to the page's site | Without the `SameSite=Strict` cookie; `Sec-Fetch-Site: cross-site`; `Referer` the frame's site | The same |
| A site's own frame in another site's page; the link takes the whole page to the frame's site | **Without** that cookie, though the request says `same-origin` | **With** it; `same-origin` |
| A frame of the page's own site | With it | With it |
| Another site's frame; the link stays in the frame | A frame's load: with neither that cookie nor the `Lax` one | A frame's load: with no cookie |

**The engines agree on the case this is for, and not on the second.** Whichever rule the core had that looked at the frame's site would carry more than a click does on one engine or the other, unless a shell could say what a frame is in; hence "whatever the frame".

**What each engine tells a shell,** as seen:

- **WebKit, of a navigation:** the frame it came from, with that frame's origin and whether it is the page's own. A click with ⌘ held on a frame's link is asked about like any navigation, whether the link would take the page or only the frame.
- **WebKit, of a word a script of the adapter's posts:** the frame it was posted in, the same way. A document somebody wrote with no address of the web has no origin: WebKit gives an empty one.
- **The System WebView, of such a word:** the origin of the frame it was posted in, and whether that is the page's own.
- **Neither tells a menu** which frame its link is in: an iPhone's menu and Android's pressed link are named by address alone.
- **A touch's beginning is told to a script before a link's menu is asked for,** on both: the apps' tests would otherwise find the page's own link opened as nobody's.

### 3.2 How each shell knows

| Where the person asks | What says whose document the link is in |
|---|---|
| Mac: a click with ⌘ held | WebKit, with the navigation: the frame the click came from |
| iPhone: the link's menu | A script of the adapter's, in every frame, in a world of the adapter's own, hears a touch begin and says where the link it began on leads (and says so with no address when it began on none). WebKit says which frame the script spoke in. The adapter sees for itself when a finger comes down on the web view, and from then counts nothing said before. The menu's link is known when the last thing said was of that very address |
| Android: the link's menu, and a picture's | A script of the adapter's, in every frame, hears a touch begin and says the address of the link and of the picture it began on. The WebView says whose frame the script spoke in. The adapter sees for itself when a finger comes down, and from then counts nothing said before. What was pressed is known when the last thing said was of that very address: a link by where it leads, a picture that is no link by its own |

**Why a touch's beginning, and not the menu's own event:** a menu is opened by the system, at its own time, and the page's event for it (where an engine has one) arrives beside it, not before. A touch begins before the press is long.

**What a frame can do against it, and what comes of each:**

- **Say nothing.** On an iPhone it cannot: the script is in a world the page's scripts do not reach. On Android the script shares the page's world, and a page can keep it from learning what an event was on. The link's document is then not known, and the load is a page's. Nothing gained.
- **Say another address** than the one pressed: what was said is not of the pressed link, which the engine names. Not known. Nothing gained.
- **Have a word of the page's own stand in for its silence:** the page said, of a touch a moment ago, that a link of this very address is the page's. Nothing said before the finger came down counts, and the adapter sees the finger come down for itself; a frame that is silent then leaves nothing to count.
- **Say it is the page:** it cannot. The engine says which frame a word came from. On Android a page's own scripts cannot post in the script's name either: the script takes the name out of the page before any of them runs.
- **And if it is heard, as it is:** it is a frame, and its link is a page's.

## 4. The contract

**1.60.**

- **`LinkOpenRequested.from`** (a string; a person's, and marked so): the origin of the document the link is in, as `https://example.com`, with a port where it is not the scheme's own. The engine's word, never the page's. Empty when the shell does not know. The core holds the link against it; an empty one, or one that is no origin of the web, is nobody's, and the load is a page's.
- **`LinkOpenRequested.framed`** (a flag): that document is a frame's, and not the page's own. The load is then a page's.

A shell that does not know the fields says nothing, and its links are loaded as a page's.

## 5. In what order it was built

1. **Measured** (§3.1). The measurements are kept as tests in each adapter's suite.
2. **The core** holds the link against what the shell says (`leads_elsewhere` in `wt-app/src/app.rs`); the page it has for the tab is no longer asked.
3. **Each adapter** says it: WebKit's from the navigation for a click with ⌘ held, and for an iPhone's menu from its script and a recogniser that only sees a finger come down (`WebKitLinkDocuments.swift`); the System WebView's from its script and a touch listener that only sees the same (`PressedIn.kt`), carried with what was pressed to the menu and back.
4. **The apps' tests,** with a frame of another site in the page.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation, and what is built.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The shell says the document's origin and whether it is a frame's, and the core decides | The core decides; a shell says what its engine told it | The shell says only "the page's own, a frame's, or not known": less crosses the contract, and the core falls back on the page it has, which may have gone elsewhere since the press |
| D2 | Not known is another site | A frame that hides is not rewarded; and what is lost when a word goes astray is one page that arrives signed out, once | Not known is the page's, as 072 had it: nothing changes for a shell that says nothing, and the gap stays wherever a word can be kept back |
| D3 | A link in a frame is a page's, whatever the frame | The engines do not ask alike about a click in a frame (§3.1), and a shell is not told what a frame is in. This way a link opened in a tab never carries more than a click would, on either engine | A frame of the link's own site is the person's own: a site's own frames open their links signed in, as a click in them does; on WebKit the link of a site's frame in another site's page then carries a cookie a click would not, and so on both does a frame within a frame |
| D4 | A script in every frame says when a touch begins on a link | Neither engine tells a menu which frame its link is in; both tell which frame a script's word came from | Ask the page's own document what is under the finger: it needs where the finger is, which an iPhone's menu is not told, and trusts the page to say what its frames hold |
| D5 | The adapter sees for itself when a finger comes down, and counts nothing said before | So that what a page said of one touch is never taken for the next. It needs no clock, and no guess at how long a press takes | A word counts for a short time: simpler on an iPhone, where seeing the finger needs a recogniser on the web view, and within that time a silent frame could be stood in for |
| D6 | ⌘-click in a frame opens a tab, on a Mac | It is what the key means everywhere else in the app, and in other browsers; and the adapter now says whose the link is | Left as it was: a link that stays in its frame is followed there |
| D7 | The word is the addresses under the finger (the link's, and on Android the picture's) and nothing else | What a script sends is from a page's world, on Android: the less it says the less there is to doubt. Whose it is, the engine says. A picture opened in a tab of its own (022) is held against its document as a link is | Also the words, and where the finger is |

## 7. Tests

| Where | What |
|---|---|
| The core, through the contract (`wt-app/tests/whose_navigation.rs`, 8 through `FakeShell`: 3 of them new, and the 5 of 072 now from a shell that says the link is in the page's own document) | A link is held against the document the shell says has it, and not against the page: a document of the bank's makes the bank's link the person's own though the tab's page is the news, and a link to the news a page's; by site and not by host or port, and by scheme. A link in a frame is a page's whatever the frame: another site's frame whose link leads to the page's site, a site's own frame in another site's page, a frame of the page's own site. A link whose document is not known is a page's wherever it leads, within the page's own site too: nothing said, and what is no origin of the web (`null`, `about:blank`, a file's, a script's, a bare name, words); and its tab opens all the same |
| The engines as they are (`WebKitFramedLinkTests`, on the Mac and the iPhone simulator; `SystemWebViewFramedLinkTest`, on the emulator) | §3.1's first three rows, each engine's own way; and (WebKit) that a frame is named with its origin and whether it is the page's own, and a document of no origin with none |
| WebKit's adapter (`WebKitFramedLinkTests`: 6 on the Mac, 6 on the iPhone simulator, 4 of them the same) | What counts as said of a touch: of the very address, since the finger came down, by the last to speak, a document of no origin taking the last one's place; a link asked for in a tab says whose document has it, and nothing when nobody said. **On the Mac:** a click with ⌘ held on the page's own link and on a frame's is reported with each one's document, and nothing is followed; one on a link that stays in its frame asks for a tab (with ⇧, in front) and the frame goes nowhere, and with no key the link is followed in its frame. **On the iPhone simulator:** what the script says in a frame is held against the frame WebKit says it spoke in (the page's own document; another site's frame, with the same address); the menu's first item hands that to the core; a finger coming down drops what was said; a word of another address is not of this link; every web view the adapter makes has the recogniser, which keeps no touch from WebKit; and a page's own scripts find no such ear |
| Android's adapter, on the JVM (`PressedInTest`, 8; `LinksTest`, 2 more; `LinkMenuTest`, 1 more) | What counts as said of a touch, as above, for a link and for a picture; a script's word as it is read (two lines, whose document the WebView said, a document of no origin as the WebView says it) and what is not read (no line or too many, nothing named, an address too long); what the script must have in it. The engine tells whoever shows the menu whose document has what was pressed, and tells the core with a link, or a picture, opened in a tab; nothing when nobody said. The menu hands back what it was given, for a link and for a picture, and not what an earlier press had |
| Android's adapter, on the emulator (`SystemWebViewFramedLinkTest`, 4; `SystemWebViewLinkTest`'s presses now say the page's own document) | A long press on the page's own link is told with the page's document, and one in another site's frame, on a link to the same address, with the frame's; each is reported so. A frame whose page keeps the script from learning what was touched has nothing said of its link, though the page's own link to the same address was pressed a moment before. A page's own scripts find nothing by the ear's name |
| The apps, with the real core and the real engine (`WhoseNavigationTests.testALinkIsHeldAgainstTheDocumentThatHasIt`, on the Mac and on the iPhone; `AppFramedLinkTest`, on the emulator) | A site keeps a cookie of each kind, and its own page holds another site's frame whose link leads back to it, to the very address the page's own link does. The frame's link, opened in a tab of its own (⌘-click on the Mac, the menu on Android), arrives without the cookie the site keeps for itself, and by the site's own record as from another site; the page's own link, opened the same way (and on the iPhone, from its menu), arrives with it |

**Broken on purpose,** a part at a time, and the tests run: 47 parts, 47 caught. The core, 8 (a frame not looked at, or taken for the person's own; not known taken for the person's own; the link's own address taken for its document's; the scheme not looked at; by host and not by site; within and elsewhere the wrong way round; every link elsewhere). Android on the JVM, 17 (a finger coming down forgetting nothing; any word, any link or any picture said taken for what was pressed; the first to speak standing; a frame and the page the wrong way round, no document a frame's, the origin lost; a word that names nothing, one of more lines, and an address too long read; the core not told whose document, or that it is a frame's; the document dropped by the engine, by the menu, and from a link and a picture as they are opened). The WebView's page on the emulator, 7 (the finger not seen to come down, which the frame that keeps silent then shows; every word taken for the page's own; a frame's word not heard; a pressed link, and a pressed picture, told without its document; the ear's name left in the page; nothing listening at all: the last, and the link told without its document, the apps' own tests show arriving signed out). WebKit's adapter on the Mac, 10 (a click with ⌘ held saying nothing of the document; a link that stays in its frame followed, key or no key; the core not told whose document, or that it is a frame's; a frame and the page the wrong way round; a document of no origin said; the origin's port lost; a finger coming down forgetting nothing; any word taken for the link pressed; a document of no origin not taking the last one's place). On the iPhone simulator, 4 (whose frame spoke not heard; no web view watched for a finger; the finger seen and nothing done; the menu opening a link without its document), and through the iPhone app's own test, 1 (the menu not told whose document has the link: the page's own link then arrives signed out).

**A press that had been landing on a sliver** (found 2026-12-01, in a run of the whole device suite, with [089](089-clearing-a-spaces-data.md)). Android's test of this (`AppFramedLinkTest`) failed once: the tab its link had opened was pressed, and the window went on showing the page that held the link. Alone, it passed three times in three. Measured, then, rather than guessed: the strip of tabs on the emulator's phone is 565 px wide in sight, each tab was 505 px wide, and the tab the test pressed had 13 px of itself in sight the first time and 24 the second. The strip does not scroll to a tab that opens behind, so the press had always been landing on that sliver; with an earlier tab a few pixels wider there is no sliver, and the press lands on nothing. The test now scrolls to a tab before it presses it, as most of the suite's tests did already and as a person does; so do the two others that pressed a later tab without it (`AppWhoseNavigationTest`, and one of `AppWindowTest`'s). Nothing of the app changed. (Whether the strip should show a tab that opens behind is a question of the strip's, and is not answered here.)

## 8. What is not verified, and what is not done

- **A real finger in a frame, on an iPhone,** was not tried end to end. The iPhone's menu keeps a test waiting minutes (018 §8), so the app's test there presses one link: the page's own, which arrives signed in only if the touch was heard, held against the page's own document, and the finger seen to come down. What the script says in a frame, and which frame WebKit says it spoke in, is tested with real frames and a word posted in the script's world, not with a touch. A frame's link is a page's whether it is heard or not.
- **A link in a frame of the page's own site,** opened in a tab of its own, arrives without the cookie its site keeps for itself; clicked, it arrives with it (D3). So does every link the shell could say nothing of.
- **A press with no touch:** a mouse or a trackpad on an iPad or on Android, the keyboard, an assistive tool. Nothing says where it began; the link is nobody's, and is loaded as a page's.
- **An address the page gives its script otherwise than the engine gives it to the shell** (the two are compared to the letter) is not known. None was seen.
- **On Android the script shares the page's world.** A page can keep it from learning what was touched (tested: the link is then nobody's), and cannot post in its name. On a WebView too old to be given a script, every link opened in a tab is a page's.
- **The iPhone's recogniser** sees a finger come down and at once says it has failed to recognise anything. The iPhone's UI suite passes with it on the simulator; it was not tried on a device.
- **On a phone and a tablet** nothing of this was run: the System WebView on the emulator, WebKit on this Mac and on the iPhone simulator.
- **The choices of §6** are recommendations; the owner has not looked at them.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The engines measured, and what was found written here (§3.1) and kept as tests.
- [x] The core.
- [x] The adapters, WebKit's and the System WebView's.
- [x] The apps' tests, on the Mac, the iPhone simulator and the emulator.
- [x] Broken on purpose, and the tests run: 47 parts, 47 caught (§7).
- [x] The gate over it, and over 074 with it: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-28: `lint`, `core` (855, and the strings tool's 24), `unit` (448 on the Mac), `build`, the Mac's UI suite (73), `ios` (429 on the iPhone simulator), the iPhone's UI suite (62), `android` (565 and 40 on the JVM) and `android-device` (242 on the emulator).
