# 077 — HTTPS first: a page's own navigations (W4)

| | |
|---|---|
| **Status** | **Built, in the core and on both engines, on the recommendations of §6; the gate has passed.** The last step of HTTPS first ([075](075-https-first.md) §5, step 4): a link that is pressed, what a script does, a form that asks for a page and an address a server sends a load on to are tried at their secure address first, and where that cannot be had the tab offers the address in the clear, as it does for one that was typed. WebKit's own setting for this was measured first and cannot be used (§3.1); what each engine says of a navigation was measured (§3.2), and each is served where it asks the shell (§3.3). In each app, with the real core and the real engine, a link in the clear that is pressed is tried securely and offered, and gone on, the page that had it is behind the site's. The measuring and the building found two faults in what was there before, both mended: one in the core (075), one in Android's adapter (§3.3). The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "HTTPS first". 000 §5.9: "HTTPS first, with a fallback that asks" |
| **Contract** | 1.64 (§4): the fast path's `wt_nav_secure_first`, whether a navigation is to be tried at its secure address first; and `SecureFirstRequested`, what an adapter reports of one it refused for that |
| **Builds on** | [075](075-https-first.md): which addresses are tried securely first, the offer when the secure one cannot be had, going on in the clear, and the host remembered for the run. [072](072-whose-navigation-it-is.md): a load the core begins as a page's. [074](074-a-pressed-link-cleaned.md): what each engine does when a navigation is refused where the shell is asked, and the page sent elsewhere. [007](007-outside-links.md): an adapter that refuses a navigation on the core's word and tells the core of it |
| **Last updated** | 2026-11-29 |

## 1. User story

I type an address and WebTiger tries the secure one first; where there is none it asks me before going on in the clear (075). But most of where I go I do not type: I press a link. A link to `http://old.example.com/` in a page takes me there in the clear today, with nothing asked and nothing tried, and so does a page whose script sends me on, and a site that answers securely and then sends me back to the clear.

I want those tried securely first too, and to be asked in the same words when there is no secure address to be had.

## 2. What is in it, and what is not

**In:** a navigation of a page's own, in the main frame, to an address that 075 would try securely first had the core been asked to load it: a link that is pressed, what a script does, a form that asks for a page, and an address a server sends a load on to. The navigation is not made as written. The core loads the secure address in its place, as it loads any address that is tried so, and everything 075 built follows: the offer, going on, the host remembered for the run.

**Not in, each with where it goes:**

- **A form that sends what was typed into it** (a `POST`): it goes as written. The core cannot send it again at another address: the engine has what is to be sent, and the core does not. That a form is about to send something in the clear is a warning of its own, and not this.
- **A step back or forward, a page loaded again, a tab that wakes:** the engine's own list, at the addresses it holds (075 D12). A page in that list that came in the clear came so by the person's choice, or was there before.
- **A frame.** A frame in the clear inside a secure page is refused by the engines themselves; inside a page in the clear, it is that page's.
- **What a page fetches** that is not a page: the engines' own rules for mixed content.
- **Under Guard's switches:** no, as 075 is not (075 D7).

## 3. The rule

**Which navigations.** One the engine asks the shell about, of the main frame, that is new (not a step in the engine's list, not a reload, not a state restored), that asks for a page (`GET`), and whose address is one 075 tries securely first: `http`, with no port written, at a name of the public web, whose host the person has not gone on to in the clear in these logins since the app started. In fake mode, also the one host a suite has for this (075 D13).

**What happens.** The adapter asks the core, on the fast path, as it already asks whether the navigation may be made at all. Where the core says "securely first", the adapter refuses the navigation in the web view and tells the core of it, with the address. The core then loads that address in the web view's tab as it loads a link's address (075): the secure address is what the shell is asked to load, as a page's load (072; 075 D10), and the tab holds the address in the clear for the offer.

**Nothing is said to have ended** by the refusal where nothing of the web view's own was under way: the page is where it was until the secure address arrives. Where a load was under way (a server sent it on to an address in the clear), that load ends as one that was replaced, and not as one that was refused.

**A secure address that sends the load back to the clear, at the host that was tried.** The tab is loading `https://old.example.com/…` in place of `http://old.example.com/…`, and the site answers by sending the load on to `http://old.example.com/…`: it has no secure page to offer. Tried securely again, it would send the load back again, without end. So the core does not load it: **the tab offers the address in the clear**, as it does when the secure address cannot be reached (075 §3), and the person goes on or does not.

**The same, from a page that has come.** A page that came of a secure address tried in place of one in the clear, and that then sends the tab to the clear at that host with nobody pressing anything (its script does), is the site saying the same thing a moment later: offered, at the address it sends the tab to. A person who presses a link there to the clear is tried securely, as any link is. Once another page has come, nothing of this is held.

**Sent on to the clear at another host:** that host is tried securely first, as any navigation to it would be.

**It fails as written.** A core that does not answer, an address that is no text: the navigation is made as the page asked. A protection that fails must not break the page.

**What a person sees.** A link in the clear to a site with a secure address: the secure address in the field, and the site. To a site without one: the page 075 drew, with its one button; and behind it, to go back to, the page the link was in.

### 3.1 WebKit's own setting, measured (2026-11-29)

WebKit has a setting for this, for each navigation (`preferredHTTPSNavigationPolicy`, with three ways of trying securely first: fall back by itself, ask, or fail). It was measured before anything else, on this Mac (macOS 27), with a web view of the measuring's own and the test site's three names, by a load and by a link, since it would have been the engine's own way, with nothing to refuse and nothing to begin again.

| The setting | What WebKit did with an address in the clear at the test site |
|---|---|
| As requested | Loaded it as written |
| Fall back by itself | Loaded it as written, and **asked the site nothing securely first** |
| Ask before falling back | **Went nowhere:** the site was asked for nothing, in the clear or securely; the web view came to rest at `about:blank`; and the app was told of no failure |
| Fail | The same |

(One case apart: a link from a page of the site to the same name was followed as written under every setting.)

**So it cannot be used here.** Where it refuses, it tells the app nothing to act on: no failure, and no address to offer. And nothing it does can be held to the test site: the site is at a port of this device, and WebKit asked it for nothing securely under any setting. What it does at a site of the public web was not looked at: no test fetches from one.

### 3.2 What each engine says where it asks the shell, as measured (2026-11-29)

On WebKit (this Mac, macOS 27) with a web view of the measuring's own, and on the System WebView (the emulator, WebView 133) through its adapter; with a page of the test site that goes to another of the site's names in the clear four ways (`/goes-in-the-clear`), and an address that sends a load on to it (`/to-the-clear`).

| | WebKit | The System WebView |
|---|---|---|
| A link that is pressed | Asked: a link, `GET` | Asked: a person's doing, `GET` |
| A script that sends the page on | Asked: neither a link nor a form, `GET` | Asked: after a touch a person's doing, as a link is; with nobody touching, not |
| A form that asks for a page | Asked: a form, `GET`, at the address with what the form asks | Asked, at the same address |
| A form that sends what is in it | Asked: a form, `POST` | **Not asked** |
| An address a server sends a load on to | Asked again, at that address, `GET` | Asked, and said to be a server's doing |
| A step back or forward | Asked: a step in its list | Not asked |
| A page loaded again | Asked: a reload | Not asked |
| A state restored (051) | Asked: **a step in its list,** as a step back is | Not looked at; a step back is not asked about |
| The shell's own load | Asked: neither a link nor a form | Not asked |

**So "new, and asking for a page" (§3) can be told on both.** It is all the System WebView asks about. On WebKit it is a link, a form, or neither, with `GET`: a step in the list, which a restored state is too, and a reload say what they are. The shell's own loads are asked about on WebKit like a script's; the core answers "no" for every address it loads itself, since it goes by the same rule when it begins a load.

**A navigation refused, and its secure address loaded at once in its place** (which at the test site cannot be had: it speaks no TLS):

| | WebKit | The System WebView |
|---|---|---|
| With nothing under way: a link, a script, a form | Nothing is said of the refusal. The secure load starts, and fails as a secure connection that could not be made, at the secure address. The page is where it was, with its list as it was | The adapter says a navigation was refused, in the words it has for any refusal. The secure load starts and fails the same way; the WebView then commits its own page about the failure, at the secure address (075 §3), with the page the link was in behind it |
| At an address a server sent a load on to | The load that was under way ends as interrupted, at the address in the clear; and that is said **before** the secure load is said to start | The same order: the refusal, at the address in the clear; then the secure load's start, its failure, and the WebView's own page |

**The core can follow both.** What ends first is the load that was replaced, at another address than the one the core has asked for by then: which the core now knows not to take for the end of its own load (075, mended on the way here).

### 3.3 How each engine is served

- **WebKit:** where it asks about a navigation, after the navigation has been allowed and a pressed link has been cleaned (074: the address the page is then sent on to comes round, and is asked about as itself). Asked of this web view's own main frame, for a link, a form or neither, with `GET`. Where the core says "securely first", the core is told and the navigation refused; nothing else is said. Where a load was under way, WebKit ends it as interrupted, and the adapter says so as it says of any load that was stopped: after the core was told.
- **The System WebView:** where it asks about a navigation (`shouldOverrideUrlLoading`), which is only for what is new and asks for a page. The core is told, and then the refusal is said in the words the adapter has for any refusal: the core, which has asked for the secure address by then, knows that end for what it is (§4). A person's doing is what the WebView says is one, and no server's sending a load on.
- **A window a page opened** on an address in the clear is asked about in its own name, on both, and is there for the core to load the secure address in. The core does not close it for the refusal, as it closes a window whose only navigation was refused for good (006).

**A fault in Android's adapter, found by its app's test and mended.** A navigation that the WebView was refused says a little more afterwards: progress of 10, then of 100. It has been seen to say 100 twice. The adapter expected it once; said the second time after the WebView had asked about the navigation begun in the refused one's place, it was taken for that navigation's end, and the core was told the secure load had been stopped when it had not begun. One run of the app's test in three lost the offer so. Progress of 100 is now no navigation's end while the WebView has said nothing of that navigation since it asked about it: not that its page started, finished or failed.

## 4. The contract

**1.64.**

- **The fast path, `wt_nav_secure_first(core, web_view, url, …)`:** whether a navigation a web view is about to make is to be tried at its secure address first: `WT_SECURE_FIRST_YES` or `WT_SECURE_FIRST_NO`. From any thread. Asked after `wt_nav_check` has allowed the navigation, of the main frame's new navigations that ask for a page. It reads the address only where it is in the clear, and then which hosts the person has gone on to in the web view's logins; a web view the core has not heard of has none. On any error the answer is no.
- **`SecureFirstRequested { url, user_gesture }`** (what an adapter reports of a web view): the core said "securely first" of a navigation to `url`, and the adapter refused it. The core loads it, or offers it (§3). `user_gesture`: a person pressed for it.
- Nothing else. The offer, going on, and the host remembered are 075's (1.62).

**What whoever answers the fast path is told:** the hosts gone on to in the clear, in each login set, with what it is already told of Guard's switches and whose web view is whose (067); and fake mode's host. A host that is gone on to is told **before** the shell is asked to load it: an engine asks about that load too.

**What the engine says of a navigation the shell refused for this** is not the end of anything of the tab's. Where the core has asked for the secure address, a load said to have ended, stopped, at another address is the one that made way for it (075). Where the tab offers and nothing was asked for, the tab holds the address that was refused, and a load said to have ended there is the refusal.

**Why a question of its own,** and not a fourth answer of `wt_nav_check`: that one is answered from the address alone, without a lock and without memory of its own, on every navigation of every frame. This one reads what the core holds, and is asked of few.

## 5. In what order

1. **Measure. Done** (§3.2), on WebKit (the Mac) and the System WebView (the emulator); the iPhone simulator when the adapter's tests are written. With the test site: what the engine says of a navigation where it asks the shell, for a link, a script, a form that asks for a page and one that sends, an address a server sends a load on to, a step back, a reload and a state restored (which of these it asks about at all; what kind it says each is; whether it says `GET` from `POST`). And what follows a refusal: with nothing under way, and at an address a server sent the load on to, with a load of the core's begun at once in its place: what the engine reports, in what order, and what is left to go back to.
2. **The core. Built:** the question (over what 075 already holds: the hosts gone on to, and whose logins a web view is in, which whoever answers the fast path is already told for Guard, 067); what is done with `SecureFirstRequested`; the rule for a secure address that sends the load back. Through `FakeShell`.
3. **Each adapter. Built** (§3.3): it asks, refuses and reports, where it is asked about a navigation.
4. **The apps' tests. Built,** in fake mode with its host for this: a link in the clear to a site with no secure address is tried securely, the page says so and offers; gone on, the site is there in the clear and the page the link was in is behind it.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The adapter asks the core where the engine asks the shell, refuses the navigation, and the core loads the secure address | One rule, in the core, for every engine and every kind of navigation the engine asks about; and the core, which begins the load, knows what to offer when it fails | WebKit's own setting: measured, and tells the app nothing where it refuses (§3.1). The link's address put right at the click (as 074 does on Android): a pressed link only, and the core never learns that a secure address stands in for one in the clear |
| D2 | A question of its own on the fast path | §4 | A fourth answer of `wt_nav_check`: one call for the adapter, and a function that was answered from the address alone now reads the core's state on every navigation |
| D3 | New navigations only: not a step back or forward, a reload, or a state restored | The engine's list is the engine's, at the addresses it holds (075 D12); a navigation refused there loses the place in the list | Every navigation: a page that came in the clear before the app last started is then tried securely when stepped back to, and the list is cut at it |
| D4 | A form that sends what was typed goes as written | The core cannot send it again; refusing it loses what the person typed | Refuse it and say why: safer, and a form that worked yesterday does nothing today. For a warning of its own |
| D5 | A secure address that sends the load back to the clear at the same host is offered in the clear, not followed | Followed and tried again, it never ends; followed silently, a network that can answer for the secure port gets the plain one for the asking, which is what 075 D2 would not have | Follow it, and remember the host as one gone on to: nothing in the way, and nobody asked |
| D6 | Sent on to the clear at another host, that host is tried securely first | It is a navigation to it like any other | Follow a server's redirects as written: fewer loads begun again, and a secure site can hand a person to any address in the clear |
| D7 | The load begun in its place is a page's load | As 075 D10: it crosses schemes from the page it began in | The person's own: a link would then start a visit with the cookies of one |
| D8 | A page that came securely and sends the tab back to the clear by itself is offered; a person's press there is tried securely | A script that sends the tab back is the site's answer, as a server's redirect is, and tried again it comes back again; a press is a person asking, once | Offer both: a person who presses a link is told the site has no secure page when it has one. Try both: a page whose script sends the tab back loads for ever |

## 7. Tests

| Where | What |
|---|---|
| The rule (`wt-core`, 1) | A navigation in the clear at a name of the public web is to be tried securely, however it is written, and at the usual port written; in a web view the core does not know as well. Not: one that is secure, at another port, at a host of this device or this network, or no address of the web at all. Fake mode's host, port and all, and no other host of this device. A host gone on to, in the web view's logins: as written from then; another host of the site, that host in other logins, and in a web view the core does not know: tried securely still |
| The core, through the contract (`wt-app/tests/https_first_pages.rs`, 9) | A page's navigation in the clear that the shell refused is loaded at its secure address, as a page's load, pressed or not, and while it is on its way the field says the page that is there. Where the secure address cannot be had the tab offers; gone on, the address in the clear is a page's load; and a navigation to the host that is gone on to, should the shell report one all the same, is loaded as written. What the engine says of the refused navigation's end, as a load that was stopped or in an adapter's words for a refusal, is not the end of the load in its place; and a load that later ends there is its own. **A secure address that sends the tab back to the clear is offered and not followed,** and what the engine then says of the load that ended there changes nothing; sent on to another host, that host is tried securely. **A page that came securely and sends the tab back by itself is offered,** at where it sends the tab, and gone on it is that address; a press there is tried securely; once another page has come nothing is held; and to another host by itself is tried securely. A window a page opened on an address in the clear is kept, and loads securely, however the refusal is said; and a window whose navigation is refused for good is closed as ever. Nothing is done for what is no address of the web (a script, a letter, a file, a socket) or for a web view no tab has. Whoever answers the fast path is told a host gone on to before its load is asked for. **The fast path says no to every address the core loads itself,** typed in nine ways and gone on to |
| Through the C ABI (`wt-ffi`, 4) | Yes for an address in the clear at a name of the public web, in a web view the core knows and one it does not, and for fake mode's host; no for what is secure, at a port, of this device, or nothing. The person goes on, and from the next question that host is as written in that web view's logins, and no other host is, nor that host in a web view the core does not know. Outside fake mode no host of this device is tried securely. It fails as written: an address that is no text or is nowhere, no core, a core that has stopped; and with nowhere to write, nothing is written. From eight threads while a host is gone on to: yes or no each time, and never yes again after no. The header declares it, and its two answers have Rust's values |
| The Swift client and Android's, against the real core (1 each) | The answer through each client's own call, for a long address and one in other letters, and nothing from a core that has stopped |
| The WebKit adapter (`WebKitSecureFirstTests`, 5; on the Mac and the iPhone simulator) | **What is asked about:** a link, a script that sends the page on and a form that asks for a page, each at where it goes; an address a server sends a load on to, there (and the shell's own load before it); not a form that sends what is in it, which goes; not a step back, a page again, a step forward, or a state restored; not a frame's navigation. **Where the core says "securely first":** the navigation is refused, the core told its address and whether a person pressed, nothing else is said, the page is where it was, and the site is asked for nothing in the clear; the core's load of the secure address is then asked for securely, fails as a secure connection that could not be made, and leaves the web view's list as it was. A form that sends goes as written whatever the core would say. At an address a server sent a load on to, the core is told first, and then the load that was under way ends as stopped, at the address in the clear, and not as a refusal. A window a page opens on such an address is asked about in its own name, refused there, and is there for the secure load |
| The System WebView's adapter (`SystemWebViewSecureFirstTest`, 4; on the emulator) | The same, with a finger: what the WebView asks about, and what it does not (a form that sends, a step back, a page again, a step forward, the shell's own load); the refusal, with the core told first and then the refusal said; the secure load that follows, its failure, the WebView's own page about it, and the page the link was in behind; a server's sending on said as nobody's press; a form that sends going as written |
| Android's tracker (`PageTrackerTest`, 3) | As observed: what a refused navigation still has to say (progress of 10, and of 100 twice), heard after the WebView has asked about the navigation begun in its place, is not that one's end; the same when all of it was said before; and an allowed navigation that comes to no page ends when the engine says it finished, and not at progress of 100 before that |
| The apps (1 in each UI suite; and Android's app test, longer by this) | §5, step 4: a link in the clear, pressed, is tried securely and not in the clear; the page says the site has no secure connection and offers by the one button; gone on, the site's page arrives in the clear, asked for once, marked not secure; and Back goes to the page that had the link. On Android this is in the test 075 has, before the person goes on: a host can be gone on to once in a run there |
| The test site | A page that goes to another of the site's names in the clear four ways (`/goes-in-the-clear`), and an address that sends a load on to it (`/to-the-clear`) |
| Broken on purpose | §7.1 |

### 7.1 Broken a part at a time

**The core: 28 parts, 27 caught.** The rule (fake mode's host for everyone, or for nobody; a host gone on to forgotten, or taken the wrong way round, or of any logins; every address of the web); what the fast path is told (the hosts, fake mode's host, and told after the load is asked for); the model (a secure address on its way not seen, or seen at any host; a page that came of one not seen, seen though a person pressed, seen at any host; never held, or held for ever; the offer not said; the refusal forgotten by a tab that offers, or not taken for another's end; a window closed on its way); the app (not a page's load; loaded though offered; what is no address of the web loaded); the fast path (the answer inverted; failing yes; whatever the web view; the wrong value). **The one not caught** is a core that stops between the fast path's two looks answering yes: only a core stopping at that moment reaches it.

At the first run four were not caught, and two tests were made to say more: an engine says a secure load has started before a server can send it anywhere, which the test of a site that sends the tab back had left out, so that another rule covered for the one it was about; and a file's address and a socket's are no addresses of the web to load.

**The WebKit adapter: 12 parts, 12 caught,** with its five tests run against each on the Mac: the core never asked; a form that sends asked about; a step in the web view's list asked about; a link, a script's doing or a form not asked about; the core not told; told, and the navigation not refused; always, or never, a person's doing; a frame asked about; and the wrong address told.

**Android's tracker:** with its mended line taken out of force, two of its three new tests fail.

## 8. What is not verified

- **A form that sends what was typed into it goes in the clear,** as written, with nothing said (D4).
- **A state restored on the System WebView:** not looked at. A step back is not asked about there, and the adapter asks about nothing the WebView does not.
- **What WebKit's own setting does at a site of the public web,** at the usual ports: not looked at (§3.1). If it serves there, it serves beside this and not in its place: where it refuses, the app is still told nothing.
- **On the System WebView a page is asked twice whether it may be left** when a navigation is refused where the shell is asked and the page sent on (074 §3.1). Here that is so for every navigation that is tried securely first, of a page that asks at all. The recommendation is to accept it: catching the click earlier, as 074 does, serves a pressed link only.
- **A site of the public web.** Every test is against the test site, by fake mode's one name for it. No test fetches from anywhere else.
- **A window a page opens, on Android:** tested in the core and on WebKit; the System WebView's adapter was not run with one.
- **The System WebView's adapter was not broken a part at a time** on the emulator: its tracker's mended line was, on the JVM (§7.1).
- **Why the WebView says progress of 100 twice after a refusal** is not known: it was seen, in one run of three, and the adapter no longer goes by how often it is said.
- **A device.** What ran on the emulator and the iPhone simulator is not thereby tested on a phone.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] WebKit's own setting, measured (§3.1).
- [x] The engines, measured (§3.2).
- [x] The core.
- [x] The adapters.
- [x] The apps' tests.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-29: `lint`, `core` (929, and the strings tool's 24), `unit` (486 on the Mac), `build`, the Mac's UI suite (76), `ios` (467 on the iPhone simulator), the iPhone's UI suite (65), `android` (571 and 41 on the JVM) and `android-device` (249 on the emulator).
