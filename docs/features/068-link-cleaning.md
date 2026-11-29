# 068 — Link cleaning (W4)

| | |
|---|---|
| **Status** | **Its first three steps are built and tested, on the recommendations of §6:** the rule; its use where the core itself loads an address (a link from another app; a link of a page opened in a tab of its own, when it leads to another site); and **"Copy Clean Link"**, in a link's menu on every system, which copies what the core says the link is without what follows a click. The owner's word of 2026-11-24 was to use what is suggested where something waits on a choice, and to go on: they are built on, and stay the owner's to change. **The last step, a link pressed in a page that takes the same tab to another site, which is where most such links are pressed, is built in [074](074-a-pressed-link-cleaned.md).** It needed each engine's adapter |
| **Phase** | W4 of [000](000-master-plan.md) §9: "link cleaning". 000 §5.9: "Tracking parameters are removed from navigations in the core; 'Copy clean link'" |
| **Contract** | 1.58: `CleanLink`, answered with `CleanedLink` (§4), for copying a link clean. None for the first two steps. The last step's is 074's: 1.61, a function of the fast path's |
| **Builds on** | [031](031-links-from-other-apps.md): an address handed in from another app. [018](018-link-in-new-tab.md): a link of a page opened in a tab, and a link's menu, with where "Copy Link" copies to. [022](022-picture-menu.md): what the Mac's adapter knows of a right-click. `wt-core`: addresses, and which site one is of. [067](067-guards-switches.md): Guard's switches, which cleaning is under, and copying clean is not |
| **Last updated** | 2026-11-28 |

## 1. User story

Somebody sends me a link. After the address there is a tail of letters that is there so that the site, and whoever sent me there, can tell it was me who clicked. I want the page, and not the tail.

## 2. What is in it, and what is not

**In:** the parts of an address that exist to follow a click from one site to another are taken out before the address is loaded, where the core is the one that loads it; and, in a later step, where a page sends the tab to another site. A link can be copied clean.

**Not in, each with where it goes:**

- **Rules from the public lists** that take parts out of addresses: with the lists ([064](064-guards-request-engine.md) D6). Here the core has a short list of its own.
- **Addresses within one site.** What a site puts in its own addresses for its own pages is its business, and may be needed.
- **What a page fetches** (pictures, scripts): Guard's rules, not this.
- **Shortened links and redirectors** ("unwrapping" a link that goes through a counting server): another thing, with other risks.

## 3. The rule

**What is taken out.** The parts of an address's query (after the `?`) whose names are on the core's list: names that the big advertising and mailing systems add to the links they hand out, which carry who clicked and from what campaign, and which no page needs to show itself. The list is short and of names everybody knows (D1). Nothing else of the address is touched: its other parts stay, in their order, as they were written; a query left empty goes with its `?`.

**The list, as built** (a name is one of these whatever its case):

| Whose | Names |
|---|---|
| A family many systems use | every name that begins `utm_` |
| Google's | `gclid`, `gclsrc`, `dclid`, `gbraid`, `wbraid`, `_gl` |
| Meta's | `fbclid`, `igshid` |
| Microsoft's, X's, TikTok's, LinkedIn's, Yandex's | `msclkid`, `twclid`, `ttclid`, `li_fat_id`, `yclid` |
| The mailing systems' (Mailchimp's, HubSpot's, Marketo's) | `mc_eid`, `mc_cid`, `_hsenc`, `_hsmi`, `mkt_tok` |

**When.** Only when the address is arrived at from elsewhere:

- from outside the browser: a link pressed in another app (031);
- from another site: a link of a page opened in a new tab (018) that leads to another site than the page's;
- (a later step) from another site in the same tab: a link pressed in a page that leads to another site.

Never within one site; and never an address a person typed or pasted, which is theirs as they gave it (D3).

**Under Guard's switches** (067): where Guard is off for the page that has the link (or, from outside, off everywhere), nothing is cleaned. Cleaning is one of Guard's protections, and "turn it off here" turns it off.

**As built, where the design did not say:**

- **An address from another app** comes from no page, so no site's switch is its: it is under the switch of the Space the window shows, and everywhere's. The site of the page that happens to be in front has no say.
- **A link of a page** is under that page's switches: its site's, its Space's, everywhere's. A page of no site (an empty tab cannot have a link; a page made by a script can) leads to another site wherever it leads.
- **Fake mode's list of addresses** (063) is opened as addresses from another app are, and so is cleaned as they are.

**What a person sees.** The address they arrive at is the clean one, in the address field and in history. Nothing says that something was taken out.

**Copy clean link.** Where a link's address can be copied in a menu WebTiger draws or adds to (018, 022), it can be copied clean, by an item of its own under "Copy Link": "Copy Clean Link". What is copied is the link's address without the parts of the list.

- **Whatever site the link leads to,** the page's own among them: what is copied is for somewhere else.
- **Whatever Guard's switches say:** it is asked for by name (D9).
- **Always offered** where "Copy Link" is, whether or not the link has anything to take out (D8). A link with nothing of the kind is copied as it is.
- **The core cleans, the shell copies.** The shell asks the core for the clean address when the item is chosen, and puts the answer where "Copy Link" puts the link (018: the system's clipboard; in fake mode and in every test, one of the app's own).
- **An address that is none of the web's** (a link that writes a letter) has nothing the list names: it is copied as it is.

**As built, on each system:**

| | Mac | iPhone and iPad | Android |
|---|---|---|---|
| The item | The adapter's own, put under WebKit's "Copy Link" in WebKit's menu (by WebKit's name for that item, `WKMenuItemIdentifierCopyLink`), where the adapter's script named a link of the web under the click (022) | The fourth of the shell's menu for a link, under "Copy Link" | The fourth of the window's menu for a link, under "Copy Link" |
| For which links | A link of the web. A link that is none (one that writes a letter) has WebKit's "Copy Link" alone, which for it is the same thing | Every link WebKit names | Every link the window shows a menu for: the WebView names links of the web |

- **Chosen, the item asks the core at once** (`CleanLink`), and the menu goes; what the core answers is copied when it comes, a moment later, to where "Copy Link" copies. No shell has the list, or any rule of its own for what is taken out.
- **When the core does not answer with an address** (it refuses, it has stopped, its answer is something else), **nothing is copied**: an item called "Copy Clean Link" does not copy the link as it is.
- **What is copied when something was taken out is the address as the core writes one.** A link's address as an engine hands it over is already written that way, and the tests' are copied to the letter but for what is taken out. An address with nothing to take out is answered exactly as it was given, without being written again.
- **Nothing is loaded, shown or kept** by asking: no tab, no visit, no word to the site.
- **On the Mac, where WebKit's menu has no item that copies a link, there is none that copies it clean.** WebKit's name for its item is not a declared constant: should WebKit change it, the item is missing, and the app's test says so.

## 4. The contract

Nothing for the first two steps (the core cleans what it loads).

**For copying a link clean: 1.58.**

- **`CleanLink { url }`** (a request, 63)**:** a link's address, as the page has it. Answered with **`CleanedLink { url }`** (20): the address without the parts the core's list names, or as it was given, to the letter, when there is nothing of the kind or it is no address of the web. Never refused: text that is no address at all is answered as it was given. Both addresses are a person's: neither is logged.
- It asks about an address and nothing else: no window, no tab and no page is named, and Guard's switches are not read. The core loads nothing and keeps nothing.

(The design first foresaw the clean address told to a shell beside the link's own. A shell is not told of links by the core: it finds them in the page. So it asks.)

**For a page's own navigations:** 074 §4. What was foreseen here, an answer of the navigation check that says "go here instead", became a question of its own beside the check.

## 5. In what order

1. **The rule,** in `wt-core`: the list, and an address cleaned. **Built.**
2. **What the core loads by itself:** an address from another app; a link opened in a new tab that leads to another site. **Built.**
3. **Copy clean link:** the request; then each shell's menu: Android's and the iPhone's, which are the shell's own, and the Mac's, where the item stands under WebKit's "Copy Link". **Built.**
4. **A page's own navigation to another site: built,** for a link that is pressed, in [074](074-a-pressed-link-cleaned.md), each engine its own way as the measuring left it. How an adapter begins a navigation that is the page's, and not the person's own, is built and measured ([072](072-whose-navigation-it-is.md)): by a script in the page's document, which to both engines is the page's navigation (without the cookies a site keeps for visits begun at itself, and with the page behind it in the history). One thing found there is to be measured here first: on the System WebView a page that a script sent on with nobody having touched it is not one the WebView goes back to, and here a person has touched the link.

## 6. Decisions

**All of these are recommendations** (§ Status). The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A short list of the core's own, of the names the big systems use | The names are facts about those systems, known to everybody; a short list can be read and reasoned about; and it needs nobody's list (064 D6) | Other browsers' lists, or the public lists' rules for it: longer, and somebody else's work to take in |
| D2 | Only across sites, and from outside | A site's own addresses are its own; and the harm is in being followed from one site to another | Everywhere: a site that uses the same names for its own pages breaks |
| D3 | Never what a person typed or pasted | The address field never lies (the project's rule), and what a person gives is what they asked for. A pasted link can be copied clean first | Cleaned as well: most pasted links are other people's |
| D4 | Under Guard's switches | It is one of Guard's protections; a page broken by it is mended by the same switch | A switch of its own |
| D5 | Nothing says that an address was cleaned | It is the ordinary case, and a mark for it is noise. Guard's panel, when there is one, can count them | A mark in the address field |
| D6 | A page's own navigation is the last step | It needs each engine's adapter to stop a navigation and begin another, which is where pages break; the first steps need no engine | First: it is where most such links are pressed |
| D7 | Copying clean is a request to the core, made when the item is chosen | The rule and its list are the core's, and are not to be written again in a shell; and a shell finds a link in the page, where the core does not see it | The list in each shell: three copies to keep alike. The fast path, with the answer written where the caller says: a C function that hands back text, for a thing nobody waits on |
| D8 | Always offered where "Copy Link" is | The Mac's menu is built at once, by WebKit, and cannot wait for the core to say whether a link has a tail; a menu that is the same on every system is the one to have; and a person who wants a link without its tail need not know whether it has one. (As built, on the Mac for a link of the web only: §3) | Only where there is something to take out: the menu waits on a question, and on the Mac cannot |
| D9 | Not under Guard's switches | It is asked for by name. An item called "Copy Clean Link" that copies the tail where Guard is off would lie | Under the switch, like the cleaning nobody asked for |
| D10 | An item of its own, under "Copy Link", which stays | "Copy Link" is what a person knows, and now and then the tail is wanted (a link that signs somebody in) | "Copy Link" copies clean, and the tail cannot be had |

## 7. Tests

| Where | What |
|---|---|
| The rule (`wt-core`, +2) | **Taken out, and nothing else:** each name of the list alone, with the query then gone with its `?` and the fragment kept; the `utm_` family, whatever follows; any of them whatever its case; among other parts, the others staying in their order exactly as they were written (an encoded space, a plus, a part with no value, an empty value, a name twice); one with no value; one whose value has an `=` in it. **An address with nothing of the kind is as it is:** no query, an empty one, a name that only begins or ends like one or is the family's without its mark, the names in the path, in the fragment or as a value, and an address that is none of the web's |
| The core, through the contract (`link_cleaning`, 4) | **From another app:** what is loaded, what the address field shows and what history keeps are the address without what followed the click, the rest as written; an address with nothing of the kind is loaded to the letter. **A link opened in a tab:** cleaned when it leads to another site; within the site, by another of its hosts, as the site wrote it. **What a person typed** is loaded and shown as they gave it. **Where Guard is off:** off everywhere, neither is cleaned; off for the Space the window shows, an address from another app is not; off for the site of the page that has the link, its links are not, and an address from another app still is; on again, cleaned |
| Link cleaning broken, a part at a time | 15 parts, 15 caught, at the first run |
| Copying a link clean: the core, through the contract (`link_cleaning`, +2, 6 in all) | **Clean, whatever site it leads to and whatever Guard says:** a link to another site and one within the page's own; with no window at all; with a fragment, which stays, and a query left empty, which goes; with Guard off for the page's site and off everywhere. Asking loads nothing, shows nothing and keeps no visit. **As it was given:** an address of the web with nothing to take out, to the letter and not as the core would write it (capitals in its host, no path); the names in the path, in the fragment and as a value; a link that writes a letter, a script, a file and one of another scheme, each with a name of the list in it; an address with no scheme; words; nothing |
| The real core through each client | Swift (`NativeCoreTests`) and Kotlin (`NativeCoreTest`): the answer comes back as what it is, an address without what followed the click. Kotlin's list of the answers it knows has the new one (the test that reads the contract's own list) |
| Android's menu (`LinkMenuTest`, +2, 13 in all, against `ScriptedCore`) | The item is there, by its words, under "Copy Link" and above "Cancel", each on a line of its own; not for a picture that is no link; reachable in a window too short for the menu. **Chosen:** the core is asked about the link as the page has it (not the picture's address), what it answers is copied, whatever it is, and the menu goes. **When the core refuses, answers something else, or has stopped:** nothing is copied, and the menu goes all the same. "Copy Link" copies the link with all it has and asks nothing. The menu's pictures (4) were recorded again and looked at: the item is under "Copy Link" in each, and the fullest menu still fits |
| The app on the emulator (`AppWindowTest`, +1; real core, real WebView) | A link of the test site with what follows a click in it: its menu says where it leads, as it is; "Copy Clean Link" puts the address without it in the session's own clipboard; "Copy Link" the address as it is; a link with nothing to take out is copied clean as it is. The page stays, no tab opens, and the site is not asked for the link's page |
| The Apple adapter (`WebKitCleanLinkTests`, 3 on the Mac, 1 on the iPhone) | **Mac:** the item stands under WebKit's "Copy Link", by a name of its own, and WebKit's stays WebKit's; chosen, the shell is handed the link as the page has it; none where nothing was said of the click, where no link of the web was under it, where the shell has no words for it, and where WebKit's menu has no item that copies a link; and with a real web view and the mouse's own events, the item is handed the link of the click that opened the menu. **iPhone:** the shell's menu has the item last, under "Copy Link"; chosen, the shell is handed the link; "Copy Link" is not it |
| The session (`LinkMenuTests`, +3) | The menu's words have the item. The core is asked at once, about the link as it is, and what it answers is copied; "Copy Link" asks nothing. A core that refuses, answers something else, answers what is no address, or has stopped: nothing is copied. **With the real core,** as the app starts it in fake mode: the clean address is in the app's own clipboard, a link with nothing to take out and one that writes a letter are there as they are, and the system's clipboard is not touched |
| The apps (`MenuTests`, +1 on each; real core, real WebKit) | On the Mac the link's menu, which is WebKit's own, has the item under WebKit's "Copy Link"; on the iPhone the shell's menu has it under "Copy Link". Chosen, the menu goes, the page is where it was, no tab opens, and the site is not asked for the link's page |
| Copying a link clean broken, a part at a time | 32 parts, 32 caught, at the first run: the core's 5, Android's 11 on the JVM and 2 on the emulator, the Mac's menu 6, the session's 6, and the iPhone's menu 2 on the simulator |
| Every other test of the core | 825 before this, and all pass with it |

## 8. What is not verified

- **The choices of §6** are the recommendations, used on the owner's word; the owner has not looked at them.
- **A link pressed in a page** was not cleaned by the first three steps: it is the engine's navigation, which the core does not load. It is since, in 074. What a page's script or a form does, a link in a frame, and a link that opens a window of its own are still as the page wrote them (074 §8).
- **The list** is of names that are widely known for what they are. It was written from that, and not checked name by name against each system's own documents here; a name that is wrong takes out something harmless or misses something. It has not been compared with any other browser's list.
- **A page that needs one of these to work.** A site that reads `gclid` on its own page to credit a sale will not see it: that is the point, and for some people's own work it is a loss. Guard's switch for the page that has the link is the way round it. Not tried on a real site.
- **The first two steps, in an app:** not seen. Nothing of a shell changed for them; the apps' own tests of links from other apps (031) and of links opened in tabs (018) run with them, with addresses that have nothing to take out.
- **What the apps copy is not read back from outside them on Apple's systems.** The app's own clipboard is not another process's to read on an iPhone, and a test that read a clipboard across processes on the Mac might raise a question of the system's. It is held in pieces: the menu's item hands on the link (the adapter's suite, with a real web view on the Mac); the session asks the core and copies its answer to the app's own clipboard (with the real core, in the package's tests); and the item is in the real app's menu, and choosing it harms nothing (the apps' tests). On Android the app's test reads the session's clipboard, in the app's own process: whole.
- **The system's clipboard** is where the app copies outside fake mode, by the same call as "Copy Link" (018). No test copies there, by the project's rule.
- **An address as the core writes it.** When something is taken out, what is copied is the core's writing of the address. The links of the tests are copied to the letter but for what is taken out. Where an engine and the core would write one address differently (some characters in a query are written by rules that differ in small ways) the copy is the core's writing: not searched for.
- **On the Mac the item depends on WebKit's name for its own item** that copies a link, and on the adapter's script having named the link (022). Seen on macOS 27.2. A link in a frame of another site, and a link whose menu WebKit opens some other way than a right-click, were not tried.
- **On an iPhone the menu's order** is as the shell gives it, and was seen so in the app on the simulator (iOS 27), with the link at the top of the page. Whether the system turns a menu round when it opens above the finger was not looked into.
- **Not on a phone.** Android's was run on the emulator (System WebView 133), the iPhone's on the simulator.
- **A real site's link** was not copied. No test fetches from anywhere but the test's own site.
- **Nothing says what was done.** The menu goes, and nothing shows that a link was copied, or that the core did not answer and nothing was. "Copy Link" says nothing either.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The rule.
- [x] What the core loads by itself.
- [x] Copy clean link: the request, the core, and the menu of each shell, with their tests.
- [ ] A page's own navigation.
- [x] The gate over the first two steps: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-25: `lint`, `core` (831, and the strings tool's 24), `unit` (407 on the Mac), `build`, the Mac's UI suite (67), `ios` (391 on the iPhone simulator), the iPhone's UI suite (56), `android` (542 and 34 on the JVM) and `android-device` (201 on the emulator).
- [x] The gate over copying a link clean: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-28: `lint`, `core` (841, and the strings tool's 24), `unit` (429 on the Mac), `build`, the Mac's UI suite (70), `ios` (410 on the iPhone simulator), the iPhone's UI suite (59), `android` (547 and 37 on the JVM) and `android-device` (223 on the emulator).
