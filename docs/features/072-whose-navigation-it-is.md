# 072 — Whose navigation it is (W4)

| | |
|---|---|
| **Status** | **Built, in the core and on both engines.** The engines were measured first (§5), and what was found is kept as tests. Which document a link is held against is since [073](073-the-frame-a-link-is-in.md)'s: the one that has it, as the engine says, where this had the page. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: privacy. It comes of the owner's word that cookies must not leak across sites, on any system; and it comes before the last step of link cleaning ([068](068-link-cleaning.md) §5, step 4), which needs the same answer |
| **Contract** | 1.59: `WebViewLoad.as_a_page` (§4) |
| **Builds on** | [018](018-link-in-new-tab.md): a link of a page opened in a tab of its own, which the core loads. [022](022-picture-menu.md): a picture opened the same way. [068](068-link-cleaning.md): which links lead to another site, and its last step. [070](070-third-party-cookies.md): the test site's two names, which are two sites to an engine |
| **Last updated** | 2026-11-28 |

## 1. User story

I am signed in at my bank. The bank has marked the cookie it knows me by so that it goes only with visits that begin at the bank itself (`SameSite=Strict`): a link on somebody else's page must not arrive at the bank as me.

When I click such a link, the engine sees to it: the navigation is the page's, and the cookie stays behind. When I press and hold the link and choose "Open in New Tab", it is WebTiger that loads the address, in a new tab, and it loaded it the way it loads what I type: **with that cookie.** I want the tab I asked for to arrive as what it is: a visit that another site's page sent me on.

## 2. What is in it, and what is not

**In:** a link of a page that WebTiger itself loads, when it leads to another site than the page's, is loaded as a navigation that came from another site. Today that is a link opened in a tab of its own (018: by the link's menu on an iPhone and on Android, and by ⌘-click on Apple's systems) and a picture opened the same way (022). The way it is done is the way the last step of link cleaning will send a tab to a link's clean address.

**Not in, each with why:**

- **A link from another app** (031). It comes from outside the browser, and every browser loads it as the person's own (D4).
- **What a person types, a Site's home, a tab that comes back, a search:** the person's own, as before.
- **A window a page opens by itself** (006), and a link that is clicked: the engine's own navigations, which are the page's already. On a Mac the menu's "Open Link in New Tab" is one of these (018).
- **A link within one site.** Opened in a tab of its own it is loaded as before: a visit that begins at the site itself carries the site's cookies, whoever loads it (D5).
- **A file a menu saves** (022). It is fetched for the person, by the engine or by the system: looked at in §8, and not changed here.

## 3. The rule

**A load is the person's own, or a page's.** The core says which with each load it asks a shell for.

- **The person's own:** as before. The engine is handed the address, as when one is typed.
- **A page's:** the web view is sent there the way a page sends it: by a script, run in the document the web view has. For a tab that has just been made, that is the empty document every web view begins with, which is of no site. To the engine, and so to the site, this is a navigation that another site's document began: the cookies a site keeps for visits begun at itself stay behind, and the request says that it came from another site.

**When the core says "a page's":** for a link of a page (or a picture) that is opened in a tab of its own and leads to another site than the page's. (As first built. Since [073](073-the-frame-a-link-is-in.md): than the site of the document that has the link, as the shell says whose that is; and for every link in a frame, and every link the shell could say nothing of.) Another site is one of another name, as 068 has it (by what somebody registered: `news.example.com` and `www.example.com` are one site), **or of another scheme**: a page that came in the clear is not of the site its secure pages are of, which is how the engines have it for these cookies. A page of no site leads to another site wherever it leads.

**Whatever Guard's switches say** (D3). This is not one of Guard's protections, which a person turns off for a page that breaks. It is what the web's own rules say such a visit is.

**What a person sees:** nothing new. The tab opens where it opened and shows what it showed, but for a site that withholds something from a visit sent by another site: there the person is, for that one page, not signed in, as they are when the link is clicked.

### 3.1 What the engines do, as measured

Measured on 2026-11-28 with the test site's two names and a cookie of each kind kept at one of them (`/keep-kinds`, `/arrived`, `/sends-elsewhere`), on WebKit (this Mac, and the iPhone simulator) and on the System WebView (the emulator). **The three agree on every row.** What the site was asked with, by its own record:

| How the page at the site was asked for | `SameSite=Strict` cookie | `Lax`, and one that says nothing | `Sec-Fetch-Site` | `Referer` | The web view's history after |
|---|---|---|---|---|---|
| The address handed to the engine (what the shell did for every load) | **sent** | sent | `none` | none | one page |
| A link of another site's page, clicked | not sent | sent | `cross-site` | the page's site, and no more of its address | the page, behind |
| A link within the site, clicked | sent | sent | `same-origin` | the page's address | the page, behind |
| **A script's `location.assign` in the empty document of a web view just made** | **not sent** | sent | `cross-site` | none | **one page: no empty page behind it** |
| A script's `location.assign` in another site's page | not sent | sent | `cross-site` | the page's site | the page, behind |
| A script's `location.assign` in a page of the site itself | sent | sent | `same-origin` | the page's address | the page, behind |

And of each: the adapter hears and reports a script's navigation as it does any load (started, committed, history, title, finished). The empty document says of itself `about:blank`, of no origin (`null`), on both engines; a script can be run in it before anything was loaded.

**Two things the measuring found besides:**

- **The header of Global Privacy Control** ([069](069-global-privacy-control.md)) goes only with a load the shell hands to its engine. A page's load goes without it, as a clicked link always has. The page's scripts read the signal all the same (held by the same tests).
- **On the System WebView, a page that a script sent on with nobody having touched it is not one `canGoBack` counts:** after such a navigation the page's history has two entries and the WebView says it cannot go back. This is the engine's rule against pages that trap the Back button. It does not touch what is built here (a tab just made has nothing behind it). It matters to link cleaning's last step, which is to send a page on after a touch: it is to be measured there, with a touch.

## 4. The contract

**1.59.**

- **`WebViewLoad.as_a_page`** (a flag): the load is a page's, not the person's own. The shell sends the web view to the address by a script in the document it has, and does not hand the engine the address. A shell that cannot (the script could not be run) loads nothing and answers with an error (D2). A shell that does not know the flag loads as it always did.

Nothing else changes: how the load goes arrives as it does for any load.

**What a shell answers when it cannot:** `webview.bad_address` for an address that is not the web's (`http`, `https`), which is never assigned by a script, since a script's or a document's own address assigned so would be run; `net.failed` when the script did not run, or the engine would not take the address; `webview.unknown` for a web view there is none of. The tab then shows that its page did not load.

## 5. In what order it was built

1. **Measured** (§3.1). The measurements are kept as tests in each adapter's suite.
2. **The core** says `as_a_page` for a link opened in a tab that leads to another site (`Whose` in `wt-app/src/app.rs`; `leads_elsewhere` in the model).
3. **Each adapter** loads such an address by script: WebKit's with the address as the script's argument, in the adapter's own world (`WebKitPageLoad.swift`); the System WebView's with the address quoted into the script as a string (`WebViewPage.loadAsAPage`), behind the seam the engine's logic is tested through.
4. **Link cleaning's last step** (068) is then to be built on the same: a link pressed in a page that leads to another site with something to take out is stopped, and the page is sent to the clean address as a page sends it. Not built.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation, and what is built.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | By a script in the document the web view has | It needs nothing of a page: no window opened by the page that had the link, no setting that lets pages open windows, and a tab that opens behind as before. One way serves a new tab and, later, the same tab. No engine gives a shell a way to hand it an address and say whose the load is | The page that had the link opens the window (`window.open`): the engine blocks it without a gesture unless pages may open windows by themselves, and the core opens such a window in front. Or left as it was, which is what browsers built on these web views are understood to do |
| D2 | When the script cannot be run, nothing is loaded, and the load is said to have failed | To load it the other way would be to do, now and then, the very thing this is here to stop | Fall back to the browser's own load: never a failed page, and now and then the cookie goes |
| D3 | Not under Guard's switches | It is the web's own rule for such a visit, not a protection that breaks pages and is turned off for them. A person cannot turn off what a click does either | Under the switch, with the rest |
| D4 | A link from another app stays the person's own | It is what browsers do, and what a person expects of a link in a letter: to arrive signed in | A page's: safer against a link sent in a message, and the person is not signed in where they follow such a link |
| D5 | Only when the link leads to another site than the page's, by name or by scheme | Within a site the cookies go whoever begins the visit: a tab opened from a page of the site should arrive signed in, as a click does. It left one gap, said in §8, which 073 has closed: the core knew the page, and not the frame a link was in | Always: simpler, with no gap, and a site that marks its session cookie this way has its own links arrive signed out when they are opened in a new tab, which no other browser does to it |
| D6 | No `Referer` goes with a new tab's load, as before | The browser's own load never sent one; the empty document has no address to send. It tells the site less | The page's address, as a click sends it: some sites expect it |

## 7. Tests

| Where | What |
|---|---|
| The core, through the contract (`wt-app/tests/whose_navigation.rs`, 5 through `FakeShell`) | A link opened in a tab, behind or in front, and a picture, are asked for as a page's when they lead to another site, and their pages come all the same; within the site (the page's own host, another host of its site) as the person's own; a page of the site that came in the clear is another site; it is the page that has the link that says, so from a tab a link opened the rule is that tab's page's; whatever Guard says (off everywhere, for the Space, for the page's site: nothing is cleaned, and the load is a page's still); what is typed, a link from another app, a new tab at an address and a search for words of a page are never a page's; and a tab a link opened is the person's own from then on: typed in, and closed and brought back |
| The engines as they are, and the adapter (`WebKitWhoseNavigationTests`, 5, on the Mac and the iPhone simulator; `SystemWebViewWhoseNavigationTest`, 5, on the emulator: the same five) | **As they are:** an address handed to the engine goes with the cookie a site keeps for itself, and says it came from nowhere; a link to another site goes without it and says where from, and one within the site with it. **The adapter:** a load that is a page's, in a web view just made, goes without that cookie, says `cross-site`, carries no `Referer` and no header of Global Privacy Control (which the page's scripts read all the same), leaves nothing behind it in the history (to the engine, to the page, and in what the adapter says), and is reported as the person's own load of the same page is; in a web view that has a page it is that page's (to another site without the cookie, the page behind it; within the page's site with it); and one that cannot be begun is not begun the other way: a script's address, a document's, a file's, an empty one and none at all are answered `webview.bad_address`, one the engine will not take `net.failed`, a web view there is none of `webview.unknown`, the site is asked for nothing, the web view goes nowhere and no script is run in it; after which the same load of an address of the web goes. On Android, besides, an address written to end the script's string is the address all the same, and what follows in it is never run |
| Android's engine, on the JVM (`SystemWebViewEngineTest`, 2) | A page's load is sent as a page sends it and never handed to the WebView as well, the person's own is handed over as before, and when the script cannot be run nothing is loaded either way; only an address of the web that the core's policy allows is sent so, and none before a core is attached |
| The apps, with the real core and the real engine (`WhoseNavigationTests`, 1 on the Mac and on the iPhone; `AppWhoseNavigationTest`, 1 on the emulator) | The site keeps a cookie of each kind; a link to it in another site's page, opened in a tab of its own (⌘-click on the Mac, the link's menu on the iPhone and on Android), arrives without the cookie the site keeps for itself, and by the site's own record as from another site; the same address typed arrives with it; and (on the Mac and on Android) a link within the site, opened the same way, arrives with it |

**Broken on purpose,** a part at a time, and the tests run: 26 parts, 26 caught. The core, 9 (no link, every link, or every load asked for as a page's; the person's own and a link's the wrong way round; the scheme not looked at; by host and not by site; within and elsewhere the wrong way round; only where Guard is on; a link as the person's own load). Android's engine on the JVM, 7 (a page's load handed to the WebView; every load sent as a page's; an address that is none of the web's assigned; the core's policy not asked; sent with no core attached; a script that cannot be run made up for by a load, or said to have run). The WebView's page on the emulator, 3 (the load handed to the WebView, which the app's own test then shows arriving with the cookie; the address written into the script as it is; a script that failed said to have run). WebKit's adapter on the Mac, 7 (a page's load handed to WebKit, before or after the script; every load sent as a page's; an address that is none of the web's assigned; a script that failed said to have run, or made up for by a load; the error's code lost).

**One part no test can tell apart:** WebKit's script is run in the adapter's own world and not the page's. A page cannot stand in the way of `location.assign` in either (the engine does not let a page put its own in its place), so a test sees no difference; the adapter's own world is where its scripts belong.

## 8. What is not verified, and what is not done

- **A link in a frame of another site, that leads to the site of the page the frame is in,** was taken for the site's own, and loaded with the cookie; clicked, it would go without. The core knew the page a link was pressed in, and not the frame. **Closed by [073](073-the-frame-a-link-is-in.md):** the adapters say whose document has the link, and a link in a frame is a page's.
- **A file a menu saves** (022) is fetched as the browser's own: where the engine fetches it (WebKit), with whatever cookies the engine sends its own loads; where the system fetches it (Android), with the cookies the adapter is given for the address, which do not say how they are marked. A site's `SameSite=Strict` cookie is expected to go with such a fetch. Not measured, and not changed here.
- **A tab that comes back** (after it was closed, after it slept, at the next start) is loaded as the person's own, wherever its first page came from: so is it in other browsers. A tab whose link's page never came has no address of its own (018), and nothing to come back to.
- **What a page reads of where it came from** (`document.referrer`) is empty in a tab a link opened, as it was before.
- **On a phone and a tablet** nothing of this was run: the System WebView on the emulator, WebKit on this Mac and on the iPhone simulator.
- **What other browsers do** is said from what is generally known of them, and was not measured here.
- **The choices of §6** are recommendations; the owner has not looked at them.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The engines measured, and what was found written here (§3.1) and kept as tests.
- [x] The core.
- [x] The adapters, WebKit's and the System WebView's.
- [x] The apps' tests, on the Mac, the iPhone simulator and the emulator.
- [x] The gate over it: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-28: `lint`, `core` (846, and the strings tool's 24), `unit` (434 on the Mac), `build`, the Mac's UI suite (71), `ios` (415 on the iPhone simulator), the iPhone's UI suite (60), `android` (549 and 37 on the JVM) and `android-device` (229 on the emulator).
