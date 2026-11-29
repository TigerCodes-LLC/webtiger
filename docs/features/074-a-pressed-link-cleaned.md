# 074 — A pressed link, cleaned (W4)

| | |
|---|---|
| **Status** | **Built, in the core and on both engines.** It is the last step of link cleaning ([068](068-link-cleaning.md) §5, step 4). The engines were measured first (§3.1), and the measuring changed the design: the two engines are served two ways (§3.2). The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "link cleaning". 000 §5.9: "Tracking parameters are removed from navigations in the core" |
| **Contract** | 1.61: one function more on the fast path, `wt_nav_clean` (§4). Nothing of the messages changes |
| **Builds on** | [068](068-link-cleaning.md): the rule, the list, and when an address is cleaned. [072](072-whose-navigation-it-is.md): how an adapter sends a web view somewhere as a page sends it, and what the engines then send. [064](064-guards-request-engine.md), [067](067-guards-switches.md): the fast path, and Guard's switches, which the fast path already reads |
| **Last updated** | 2026-11-28 |

## 1. User story

A newsletter's page, or a search's, has a link to a shop, and the link ends in a tail that says who I am to the advertiser and which campaign sent me. When I open that link in a new tab, WebTiger takes the tail off (068). When I simply press it, which is what I do nearly every time, the tail goes with me: the engine follows the link by itself, and the core never loads it.

I want the link I press to arrive without its tail too.

## 2. What is in it, and what is not

**In:** a link somebody presses in a page, which takes the whole page to another site, and whose address has something the core's list names (068 §3), is not followed as it is written. The page goes to the address without it, as the page's own navigation.

**Not in, each with why:**

- **What a page's script does by itself** (it sends the page on with no link pressed), **a form**, and **a redirect** on the way: these are not links, an engine tells a shell less about them, and stopping one in the middle is where pages break (D2).
- **A link that stays within its site,** as everywhere in 068.
- **A link that takes only a frame somewhere.**
- **A link that opens a window of its own** (`target="_blank"`): the engine's window (006). Looked at in §8.
- **A link that says it is a download** is left as it is (D5).
- **Unwrapping a link that goes through a counting server:** not this (068 §2).

## 3. The rule

**When.** A navigation is cleaned when all of these hold:

- a person pressed a link, and the engine says so (it is not a script's doing, a form, a redirect, or the browser's own load);
- it would take the whole page (the top frame) somewhere;
- it leads to another site than the page it is pressed in (068: by what somebody registered);
- its address has a part the list names;
- Guard is on for that page (068 D4): its site's switch, its Space's, everywhere's.

**What then.** The page goes to the clean address, by a navigation that is the page's own and not the browser's. To the engine, and so to the site, it is the same visit the click would have been, to an address without the tail:

- **the same cookies:** the ones a site lets a visit from another site carry, and not the ones it keeps for visits begun at itself;
- **the page behind it,** to go back to;
- **where it came from** (`Referer`): what the click would have carried, and nothing where the link said nothing was to be carried (D4);
- **the page asked once,** and not twice, whether it may be left.

The site is never asked for the address with its tail.

**What a person sees.** The address they arrive at is the clean one, in the address field and in history, and Back goes to the page that had the link. Nothing says that something was taken out (068 D5). The address with its tail is never shown.

**When it cannot be done,** the link goes as it was written. Cleaning is a protection, and one that fails must not break the page.

Never: the clean address handed to the engine as the browser's own load. That would send the cookies a site keeps for itself with a visit another site's link began (072).

### 3.1 What the engines do, as measured

Measured on 2026-11-28 with the test site's two names, a cookie of each kind kept at one of them, and a page of links with tails (`/tailed-links`, `/reached`): on WebKit (this Mac) with the mouse's own events, and on the System WebView (the emulator) with a touch.

**A link's own navigation refused, and the page sent on by a script** (072's way):

| | WebKit | The System WebView |
|---|---|---|
| What the site is asked for | The clean address, once; never the one with the tail | The same |
| With what | What the click carries: the cookies a visit from another site may, `Sec-Fetch-Site: cross-site`, `Referer` the page's site | The same |
| The page behind it | There, to go back to | There, and the WebView will go back: a person touched the link. (With no touch it will not: 072) |
| The page asked whether it may be left | Once: a navigation refused where the shell is asked had not yet asked it | **Twice:** the WebView has asked the page before it asks the shell |
| The page sent on while the shell's answer is still awaited | It goes, and the link's own navigation, refused afterwards, comes to nothing | Not to be had: the WebView wants its answer at once |

**What an engine says of a navigation, where the shell is asked:**

| | WebKit | The System WebView |
|---|---|---|
| That a link was pressed | Yes: a link, a form and a script's own doing are each said for what they are | **No:** a link, a form and a script's navigation after a touch are all "a person's doing"; a link nobody touched is not |
| What `Referer` it was to carry | Yes: the header is there, and absent for a link that says none is to be carried | **No:** it says nothing of the headers |
| A link to another site that says it is a download | Not a download: it is followed like any link | The same |

**A script that sends the page on with no `Referer`:** an anchor the script makes, marked that nothing is to be said, and clicks, goes as a link does, with the same cookies, and says nothing of where it came from. On both.

**A link's address put right at the click itself, on the System WebView:** a script in the page hears the click before the engine acts on it, asks the adapter and waits for the answer (as the storage shim of [071](071-a-third-partys-storage-on-android.md) asks), and gives the link the clean address for that click. The engine then follows the link itself: the WebView asks the shell about the clean address alone, once; the cookies are the click's; **a link that says nothing is to be carried carries nothing**, and a plain one the page's site; the WebView will go back; a link within the site, and a button whose script sends the page on, go as written; the page's own scripts do not find the question by its name; and the link says again what the page wrote, afterwards.

### 3.2 How each engine is served

The measuring leaves one way for each:

- **WebKit:** where the shell is asked about the navigation. The core is asked (the fast path); when it answers with a clean address, the page is sent on by a script in the adapter's own world, with what the link's navigation was to carry of where it came from (which WebKit says), and the link's own navigation is then refused. If the script could not be run, the navigation is allowed as written. Only for what WebKit says is a pressed link.
- **The System WebView:** at the click. The adapter's script, in the page's own document, hears a click on a link that the engine made and that no script of the page's has stopped, asks the adapter, which asks the core (the fast path), and gives the link the clean address for that click; then puts back what the page wrote. The link's navigation is the link's own, with all the link says. If nobody answers, the link is as written. Refusing the navigation and sending the page on is not used here: the page would be asked twice whether it may be left, the WebView does not say what a link was to carry, and it cannot tell a link from a script's doing.

**What the System WebView's way costs:** the link's address is another's for the length of a click, where a script of the page's that looks at that moment could see it. And the script shares the page's world (as 071's and 073's do): a page can keep it from hearing, and then its links go as written.

## 4. The contract

**1.61.** No message changes: the core's models hear of the clean navigation as they hear of any navigation a page makes.

**The fast path** has one function more, beside the navigation check, which an adapter asks about a pressed link:

- **`wt_nav_clean`**: given the navigation (its address, the web view, that it is the top frame's and a person's doing) and the address of the page it is pressed in, it writes where the link is to lead instead, into room the caller gives, and how long that is; nothing, when the link is to be followed as it is written, and nothing when the clean address would not fit the room. On any error nothing is written: the link goes as it is.

It reads what the fast path already has: Guard's switches, and which web view is whose (067). The list and the rule stay the core's (068 D7): no shell has them.

Each client has it as a question that is answered at once, from any thread: Swift's `cleanedLink(_:inPage:webViewID:)`, Kotlin's `cleanedLink(url, pageUrl, webViewId)`, which give room for the link and a little more. A core that has nothing to say (a test's own, a stopped one) says nothing, and the link is as written.

## 5. In what order it was built

1. **Measured** (§3.1), on WebKit (the Mac) and the System WebView (the emulator). What each engine does by itself is kept as a test in its adapter's suite, and WebKit's runs on the iPhone simulator too.
2. **The core:** the rule (`GuardSwitches::cleaned_link` in `wt-core`), and the fast path's function over it (`wt_nav_clean` in `wt-ffi`), with each client's question.
3. **Each adapter** asks it: WebKit's where it is asked about a navigation (`WebKitPressedLinks.swift`), the System WebView's at the click (`CleanLinks.kt`) (§3.2).
4. **The apps' tests:** a link with a tail, pressed, arrives without it; Back goes to the page that had it; within the site it arrives as written.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The core answers on the fast path, with the clean address; the adapter stops the navigation and sends the page on | It is a question about a navigation, asked where an engine waits for the answer, which is what the fast path is for; and what follows is the page's navigation, which the models hear of as they hear of any | The adapter reports the link and the core asks for a load back: the core's own load, with a wait in the middle of a click, for what is not the person's own load |
| D2 | Only a link a person pressed that takes the whole page to another site | It is what the engines say plainly, and the common case. A script's own navigation, a form and a redirect are told to a shell with less, and stopping them breaks more | Every navigation of the top frame: more is cleaned, and more is broken |
| D3 | Sent on as the page's navigation (072) | It is the same visit the click was: the same cookies, the page behind it | The browser's own load of the clean address: the cookies a site keeps for itself go with a visit another site began |
| D4 | It carries where it came from as the click would have: on WebKit by what WebKit says the click was to carry; on the System WebView because the link itself is followed | A link can say that nothing is to be carried, and a script's navigation does not read the link. To carry what the page asked to be kept back would be to tell the site more than the click did | Always as the page's own navigations carry it: simpler, and a link that asked for nothing to be said has its page's site said |
| D5 | A link that says it is a download is left as it is | What it does is not to take the page anywhere | Cleaned: the download would have to be begun some other way |
| D6 | When it cannot be done, the link goes as it was written | A protection that fails must not break the page | Refuse first: a click that now and then does nothing |
| D8 | Each engine its own way (§3.2): WebKit where it asks about a navigation, the System WebView at the click | It is what each engine can do without the page being asked twice whether it may be left, and with the link's own word on what is carried kept. The rule is one, and the core's | One way for both, refusing the navigation and sending the page on: the same code path, and on the System WebView the page asked twice, nothing known of what a link was to carry, and scripts' navigations and forms taken for links |
| D7 | Under Guard's switch for the page that has the link | 068 D4: it is one of Guard's protections, and a page it breaks is mended by the same switch | A switch of its own |

## 7. Tests

| Where | What |
|---|---|
| The rule (`wt-core`, 2) | A pressed link to another site is cleaned, the rest of it as written and a query left empty gone; one with nothing to take out, one within the page's site (by any of its hosts, either scheme), and what is no address of the web are as written; a page of no site leads to another site wherever it leads. Cleaned only where Guard is on for the page, by the nearest switch that says anything (all eighteen ways the three can stand); by the page's switch and not the switch of where the link leads; a web view that is not known under everywhere's |
| The core, through its C functions (`wt-ffi`, 4) | The clean address is written, and nothing past it; nothing for no tail, the page's own site, no address of the web, and a navigation that is not both the top frame's and a person's doing; room for exactly the clean address is room enough, and a byte less is none: nothing is cut short. **It fails as written:** no navigation, no room, an address that is NULL with a length or is not text, a core there is none of, a stopped one, nowhere to say how much was written: nothing is written, and 0 is said. **Guard's switches** are heeded from the very next question: off everywhere, for the Space, for the site, and on for a site in a Space that is off. **From eight threads while a switch is turned:** every answer is the whole clean address or nothing |
| The real core through each client | Swift (`NativeCoreTests`, 1; `ScriptedCoreTests`, 1) and Kotlin (`NativeCoreTest`, 1; `CoreLibraryTest`, 1; `ScriptedCoreTest`, 1): the answer comes back as the address it is; a long address, and letters that are more than a byte each; nothing for what is as written and from a stopped core; the library writes into the room it is given or not at all |
| WebKit as it is (`WebKitPressedLinkTests`, 1 of its 6, on the Mac and the iPhone simulator) | What WebKit says of a navigation where the shell is asked: a pressed link, a form and a script's own doing each for what it is, and what each was to say of where it came from (the page's site; nothing; the whole address), which is what the site then hears. And a link's navigation refused there had asked the page nothing, and the site was asked for nothing |
| WebKit's adapter (`WebKitPressedLinkTests`, 5, with a core whose answers the test scripts) | A pressed link the core cleans arrives at the clean address as the click would have: asked for once and never with its tail, with the cookies a visit from another site may carry, `cross-site`, saying the page's site; the core asked about the link as written, in its page and web view; the page behind it, gone back to; nothing reported as failed, and the address with its tail never committed. It says nothing of where it came from for a link that says so, and the whole address for one that says that. Only a pressed link of the page is asked about: one within the site is, and a button's script, a form, a link that opens a window, a link that says download and (on the Mac) a link in a frame are not, and go as written. When the page cannot be sent on (the core answers with what the engine does not take for an address, a script, a document, words, nothing) the link goes as written and nothing of the answer is run. And where the page was sent on to is not asked about again |
| The System WebView as it is (`SystemWebViewPressedLinkTest`, 1 of its 7, on the emulator) | Where an app is asked about a navigation, the WebView says "a person's doing, the top frame's, no redirect" of a link, a link that says nothing is to be carried, a button's script and a form alike, with nothing of the headers; and refused there, each had already asked the page whether it may be left |
| Android's adapter, on the emulator (`SystemWebViewPressedLinkTest`, 6) | The same as WebKit's, by a touch: clean, once, as the click it is, the core asked, the page behind it and gone back to. The link's own word on where it came from is kept. Only a pressed link of the page is asked about: not a button's script, a form, a click a script makes, a link that opens a window, one that says download, or one in a frame. What the core says that is no address of the web is no answer. A link that does not take the page away (a file to be saved) is fetched clean and says again what the page wrote. A page's own scripts find nothing by the question's name |
| Android's adapter, on the JVM (`CleanLinksTest`, 5) | The question is answered with an address of the web or nothing; what is no link to ask about (nothing, a link too long) is not asked about; a question that fails leaves the link as written; the engine asks the core, with the page and the web view, hands on only an address of the web, and nothing with no core; what the script must have in it |
| The apps, with the real core and the real engine (`PressedLinkTests`, 1 on the Mac and on the iPhone; `AppPressedLinkTest`, 1 on the emulator) | A site keeps a cookie of each kind. A link to it in another site's page, with a tail, is pressed: the page arrives at the address without it, with the cookies a visit from another site may carry and by the site's own record as from another site; the address field shows the clean address (Apple); Back goes to the page that had the link; and a link within the site, with the same tail, arrives as written |

**Broken on purpose,** a part at a time, and the tests run: 42 parts, 41 caught. The core, 11 (a link within the page's site cleaned too; Guard's switch not asked, or read the wrong way round; by host and not by site; what is no address of the web cleaned; what the navigation is said to be not looked at, or either half of it enough; an address too long for the room cut short; nothing said to be written only when something was; the page, and whose the web view is, not read). Android on the JVM, 8 (an answer that is no address of the web reaching the page; a link too long asked about; a question that fails thrown at the page; the engine handing on what is no address, or not saying which page the link is in; the client giving no room, not saying a person pressed it, or reading all its room whether written or not). The WebView's page on the emulator, 9 (nothing asking at a click; the page not said; the question's name left in the page; a click a script makes, a link that opens a window, one that says download, and a frame's, asked about; the link keeping the address it was given; the script taking any answer for an address). WebKit's adapter and the client on the Mac, 14, of which 13 (nothing sent on; the link refused though the page could not be sent on; where it came from always said as the page's site, or said where the click said nothing; a script's doing and a form, a link in a frame, one that opens a window and one that says download taken for a pressed link of the page; where the page was sent on to asked about again; what the engine takes for no address followed all the same; the page not said; the client giving no room, or not saying a person pressed it).

**One part no test can tell apart:** on WebKit, the pressed link's own navigation allowed, and not refused, once the page has been sent on. By then WebKit has dropped it for the one the adapter began (§3.1: sent on while the answer is awaited, the link's own navigation comes to nothing): what the site is asked, and what the adapter reports, are the same either way. It is refused all the same: that is what was meant.

## 8. What is not verified, and what is not done

- **A link in a frame, a link that opens a window of its own, and what a page's script or a form does** go as written, on both engines (D2). On the System WebView a link whose page says, for all its links, that they open elsewhere (`<base target>`) is not known to be such a link, and is given its clean address in the window it opens.
- **What a page loses, on WebKit.** The page is sent on by a link the adapter's script makes, which carries what WebKit said the pressed link's navigation was to carry of where it came from, and nothing else the link said: a link that asks that another address be told of the click (`ping`) does not have it told. On the System WebView the link itself is followed, and loses nothing.
- **What the System WebView's way costs.** The link's address is another's for the length of a click, where a script of the page's that looks at that moment could see it; and the script shares the page's world, so a page can keep it from hearing, and then its links go as written. On a WebView too old to be given a script nothing is cleaned at a click.
- **Where Guard is off** nothing is cleaned: held in the core, through its C functions. No app has a switch for Guard to turn yet, so no app's test turns one.
- **A page that counts on its tail.** As in 068 §8: Guard's switch for the page that has the link is the way round it.
- **On a phone and a tablet** nothing of this was run: the System WebView on the emulator, WebKit on this Mac and on the iPhone simulator.
- **The choices of §6** are recommendations; the owner has not looked at them.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The engines measured, and what was found written here (§3.1) and kept as tests.
- [x] The core.
- [x] The adapters, WebKit's and the System WebView's.
- [x] The apps' tests, on the Mac, the iPhone simulator and the emulator.
- [x] Broken on purpose, and the tests run: 42 parts, 41 caught, and the one that is not is one no test can tell apart (§7).
- [x] The gate over it: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-28: `lint`, `core` (855, and the strings tool's 24), `unit` (448 on the Mac), `build`, the Mac's UI suite (73), `ios` (429 on the iPhone simulator), the iPhone's UI suite (62), `android` (565 and 40 on the JVM) and `android-device` (242 on the emulator).
