# 077 — HTTPS first: a page's own navigations (W4)

| | |
|---|---|
| **Status** | **Designed, and the engines measured; nothing built.** The last step of HTTPS first ([075](075-https-first.md) §5, step 4). WebKit's own setting for trying a secure address first was measured before anything was designed, and cannot be used (§3.1). What each engine says of a navigation where it asks the shell, and what follows one that is refused with a secure load begun in its place, are measured on both (§3.2), and the design stands as it was written. The measuring found a fault in what 075 had built, which is mended there. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "HTTPS first". 000 §5.9: "HTTPS first, with a fallback that asks" |
| **Contract** | Designed (§4), and not in the contract yet: one question more on the fast path, and one thing more an adapter reports |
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

## 4. The contract

**Designed.**

- **The fast path, `wt_nav_secure_first(core, web_view, url, …)`:** whether a navigation a web view is about to make is to be tried at its secure address first. From any thread. Asked after `wt_nav_check` has allowed the navigation, of the main frame's new navigations that ask for a page. It reads the address only where it is in the clear, and then which hosts the person has gone on to in the web view's logins. On any error the answer is no.
- **`SecureFirstRequested { url, user_gesture }`** (what an adapter reports of a web view): the core said "securely first" of a navigation to `url`, and the adapter refused it. The core loads it, or offers it (§3).
- Nothing else. The offer, going on, and the host remembered are 075's (1.62).

**Why a question of its own,** and not a fourth answer of `wt_nav_check`: that one is answered from the address alone, without a lock and without memory of its own, on every navigation of every frame. This one reads what the core holds, and is asked of few.

## 5. In what order

1. **Measure. Done** (§3.2), on WebKit (the Mac) and the System WebView (the emulator); the iPhone simulator when the adapter's tests are written. With the test site: what the engine says of a navigation where it asks the shell, for a link, a script, a form that asks for a page and one that sends, an address a server sends a load on to, a step back, a reload and a state restored (which of these it asks about at all; what kind it says each is; whether it says `GET` from `POST`). And what follows a refusal: with nothing under way, and at an address a server sent the load on to, with a load of the core's begun at once in its place: what the engine reports, in what order, and what is left to go back to.
2. **The core:** the question (over what 075 already holds: the hosts gone on to, and whose logins a web view is in, which whoever answers the fast path is already told for Guard, 067); what is done with `SecureFirstRequested`; the rule for a secure address that sends the load back. Through `FakeShell`.
3. **Each adapter** asks, refuses and reports, where it is asked about a navigation.
4. **The apps' tests,** in fake mode with its host for this: a link in the clear to a site with no secure address is tried securely, the page says so and offers; gone on, the site is there in the clear and the page the link was in is behind it.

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

## 7. Tests

To be written with each step. The measuring of step 1 is kept as tests in each adapter's suite, as 074's was.

## 8. What is not verified

- **Everything but §3.1 and §3.2.** Nothing is built. The measuring was done with probes that are not kept; what each adapter is held to comes with its tests (step 3).
- **WebKit on the iPhone simulator** was not measured for §3.2.
- **A state restored on the System WebView:** not looked at. A step back is not asked about there.
- **What WebKit's own setting does at a site of the public web,** at the usual ports: not looked at (§3.1). If it serves there, it serves beside this and not in its place: where it refuses, the app is still told nothing.
- **On the System WebView a page is asked twice whether it may be left** when a navigation is refused where the shell is asked and the page sent on (074 §3.1). Here that would be so for every navigation that is tried securely first, of a page that asks at all. The recommendation is to accept it: catching the click earlier, as 074 does, serves a pressed link only.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] WebKit's own setting, measured (§3.1).
- [x] The engines, measured (§3.2).
- [ ] The core.
- [ ] The adapters.
- [ ] The apps' tests.
- [ ] The gate.
