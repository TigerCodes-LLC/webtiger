# 075 — HTTPS first (W4)

| | |
|---|---|
| **Status** | **Built for the loads the core begins (steps 1 to 3 of §5), on Apple's systems and on Android, and run in each app against its real engine.** A page's own navigations (step 4) are built since, as a feature of their own: [077](077-https-first-a-pages-navigations.md). The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "HTTPS first". 000 §5.9: "Top-level loads are upgraded; a plain-HTTP fallback asks" |
| **Contract** | 1.62 (§4): a tab's view says when its failed page offers the address in the clear; one request to go on |
| **Builds on** | `wt-core`: addresses, and which hosts are of this device or this network. [021](021-certificate-errors.md), [026](026-past-a-certificate.md): the failed page, the codes a load fails with, and a way past one kind of failure that a person chooses. [031](031-links-from-other-apps.md), [018](018-link-in-new-tab.md): the loads the core begins for an address somebody else wrote |
| **Last updated** | 2026-11-29 |

## 1. User story

An old link in a letter, or one I type from a printed page, begins `http://`. Followed as written, everything I send and everything I am shown crosses the network in the clear, though nearly every site today has a secure address too.

I want WebTiger to try the secure address first. Where the site has one I am simply there, securely. Where it has none, WebTiger says so and asks before it goes on in the clear: I decide, knowing.

## 2. What is in it, and what is not

**In (the first step):** an address the core loads that begins `http://` is tried at its `https://` address first:

- what a person types with `http://` written out (a name typed bare is `https://` already);
- a link from another app (031);
- a link, or a picture, of a page opened in a tab of its own (018, 022);
- a Site's home, and a tab that comes back by its address, where that address is such a one.

When the secure address cannot be had, the tab shows that, with a way to go on in the clear that the person chooses.

**Not in, each with where it goes:**

- **A page's own navigations:** a link that is pressed, a redirect, what a script does. They are the engine's, and upgrading them needs each adapter, as link cleaning's last step did ([074](074-a-pressed-link-cleaned.md)). The next step, with its own measuring.
- **What a page fetches** (pictures, scripts over `http://` in a secure page): the engines' own rules for mixed content.
- **Hosts of this device or this network:** `localhost`, an address written in numbers, a name of one word. They have no secure address to try, and are loaded as written.
- **An address with a port written out** (`http://example.com:8080`): the secure address of another port is nobody's to guess. As written.
- **A tab that wakes from the state its engine kept** (051): the engine comes back to the page as it was left, in the clear if it was in the clear. That is the engine's own navigation, and the next step's.

## 3. The rule

**Which addresses are upgraded.** One the core is about to load, of the scheme `http`, with no port written, whose host is a name of the public web (as the address field's own rules have it: a name that ends in a known suffix), and whose host the person has not already chosen to visit in the clear (below). Its secure address is the same address with `https` for `http`. Nothing else of it changes.

**What is loaded** is the secure address. The person's own load stays the person's own, and the address field shows what is being loaded: the secure address, never the one in the clear. A link's load is a page's load (072), whatever it was to be: a link that is tried securely first leads to another scheme than its document's (it had the document's scheme, or was a page's load already), and what the secure site keeps for visits begun at itself stays behind.

**When the secure address arrives,** that is all: the tab is at the secure address, as though it had been written so. A site that then sends the page back to its `http://` address by a redirect is followed there: that is the site's own navigation, and the next step's to look at.

**When it does not.** A load that was upgraded and fails in a way that says "no secure site here" does not show that failure as it is. The tab shows that the site has no secure connection to offer, and offers to go on without one:

- **failures that say so:** the site could not be reached at its secure port, it did not answer in time, a secure connection could not be made, or its certificate is not trusted, not valid today, or for another name (`net.connect`, `net.timeout`, `net.tls` and what is under it);
- **failures that do not:** no connection to the internet at all, a name that could not be found, a load that was stopped (`net.offline`, `net.dns`, `net.cancelled`), and anything else: they are shown as what they are. The plain address would fail the same way;
- **a failure at another host** than the one that was tried: the secure address answered, and sent the load on to somewhere that failed. That is the other place's failure, shown as it is. (An adapter that cannot say where a load failed is taken to speak of the address that was being loaded.)

The offer is the load's, until something comes of it: once a page has arrived, or the load was stopped, a failure that follows is whatever it is.

**Going on in the clear** is the person's choice, made in the failed page. The core then loads the address as it was written, as the kind of load it was to be (the person's own; or the link it was, a page's load or the document's own), and remembers the host, for the logins the tab is in, until the app is quit: that host's `http://` addresses are loaded as written from then on, in those logins, without asking again. Another host of the same site is asked about for itself; so is the same host in a Space with logins of its own, and in a private window, whose choice goes with the window. Nothing of it is kept in the store: a tab that comes back at a new start is tried securely again.

**An engine's own page about the failure** changes nothing. The System WebView shows a page of its own for a load that failed, and commits it at the address that failed; WebKit commits nothing. A commit that follows a failure with no load begun between is that page, and the tab offers what it offered. (Found by Android's app test: the core's first form took that commit for a page that had arrived, and the offer was gone before it was drawn.)

**Trying again** from the failed page is the core's load, from the address in the clear: its secure address is tried first once more, and where that fails again the offer is there again. (An engine told to reload would try the secure address as one that was asked for as such, and the offer would be gone.)

**A certificate that is not trusted, on an upgraded load,** is not offered to be gone past (026): the person asked for the plain address, and the plain address is what is offered. Asked for by its secure address, the same site shows its certificate's trouble as before.

**What a person sees:** for a site with a secure address, nothing but the secure address in the field. For one without, a page that says so, with one button; and after it, the site in the clear, marked as every page that came in the clear is.

**The failed page** (each shell's, drawn from what the core says): the heading every failed page has; "This site doesn’t offer a secure connection."; the button that tries again; and under it, in a frame of its own, what going on means, with the host's name ("If you go on, what you send to old.example.com and what it shows you can be read or changed by others on the network."), and the one button that goes on, which says what it does: "Go On to old.example.com (Not Secure)". One press, not two as past a certificate (026): there the page behind may be an impostor's, and here it is the site the person asked for, as they asked for it. The button is not the page's main one, and is not coloured as one.

**A load that replaces another** (found on 2026-11-29, while the next step was measured, and mended). An engine says that a load was stopped when another is begun in its place, and WebKit says so after the core has begun the other: the core begins a load before it asks the shell for it. The core took that for the end of the load it had just begun: an address typed while another page was still coming lost what the tab held for it, so that where its secure address then could not be had, the failure was shown as it was (with a certificate's way past it, where it was a certificate's), and not the offer; and the field went back to the page that was there while the new one was on its way. The tab now holds the address it asked the shell for, until the engine says a load has started there, a page has come, a load has failed, or the person stops what is under way; **a load that ends, stopped, at another address than that, while it is held, is the one that was replaced.** WebKit says where the stopped load was going (the adapter's suite holds it to that, and to the order); the System WebView says nothing of the first load at all, and its two loads are one to the core.

## 4. The contract

**1.62.**

- **`TabView.plain_fallback_host`** (a host; a person's, and marked so): with a failure shown, the host the tab would load in the clear if the person chose to, for the failed page's words. Empty when nothing of the kind is offered. The failure's code is then `net.https_unavailable`, which each shell is to have words for. (The design had the whole address here; a shell needs only the name to say, as it does for a certificate, 026, and what is loaded is the core's to know.)
- **`LoadInTheClear { tab_id }`** (a request): the person chose it, in a tab whose view offers it. The core loads the address, and remembers its host for the run, in the tab's logins. Answered with `Ack`; refused with `tab.unknown`, or `tab.no_fallback` for a tab that offers none, which changes nothing.
- **`TabCommand` with `RELOAD`**, in a tab that offers: the core's own load (§3), and no engine is told.
- **Fake mode** has a host of its own for this, and no option (§5, step 3).

Nothing for a shell's engine: the secure address is loaded as any address is.

## 5. In what order

1. **The core. Built.** Which addresses are upgraded; the load; the failure turned into the offer; the request, and the hosts remembered for the run. Through `FakeShell`, whose scripted engine fails a load with whatever code a test says; and which now answers as a site without a secure address does: a secure address of a site it has only in the clear cannot be connected to (`net.connect`), where before it was a name nobody knew.
2. **Each shell's failed page. Built**, on Apple's systems and on Android: the words (`error.net.https_unavailable`, `in_the_clear.warning`, `in_the_clear.proceed`), the frame and its button, beside what 026 put there; a state of the design catalogue, and its pictures.
3. **The apps' tests. Built.** The test site is at this device's own address, which is never upgraded. So fake mode has one host of this device that is: `https-first.localhost`, port and all (a name under `localhost` is this device to every system the shells run on). A rule of fake mode's and not an option a launch gives: on Android every test of a run shares the one core its process has, started by whichever test came first, and an option would be that test's alone or everybody's. No other test names that host. **Measured**, in each adapter's suite: the test site answers a secure hello in plain words and closes; WebKit (on the Mac and the iPhone simulator) and the System WebView (on the emulator) each say of that a secure connection that could not be made (`net.tls`), at once, of the address that was asked for; and the site, by that name, is there in the clear. So an app's test sees the offer, tries again, takes it, and arrives in the clear.
4. **A page's own navigations. Built,** as a step of its own: [077](077-https-first-a-pages-navigations.md).

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | First what the core loads; a page's own navigations after | The core's loads need no engine and can be built and tested whole; a page's navigations need each adapter to stop one and begin another, which 074 has just shown is a design of its own for each engine | All at once: the feature whole in one step, and a long one |
| D2 | It asks before going on in the clear | The plan says so (000 §5.9), and a person who is told can decide; going on silently teaches nothing and protects only against a network that does not interfere | Fall back silently, as some browsers do by default: no page in the way, and a network that blocks the secure port gets the plain one for the asking |
| D3 | The choice holds for the host until the app is quit | As a certificate gone past does (026): long enough not to nag, short enough that a site which gains a secure address is tried again | Kept for good, per site: never asked twice, and never tried again. Or for the one load only: asked at every link |
| D4 | Certificate trouble on an upgraded load offers the plain address, not a way past the certificate | The person asked for the plain address; a site with a broken secure address is, to them, a site without one. Offering both is two warnings for one click | Show the certificate's page as it is: more exact, and the plain site the person asked for is then two choices away |
| D5 | No clock of the core's on the secure attempt: the engine's own patience | A site whose secure port answers nothing keeps the person waiting as any dead site does; a clock that gives up early turns slow sites into "no secure site" | A few seconds, then the offer: quicker where a port is silently dropped, and wrong where a site is merely slow |
| D6 | Hosts of this device and network, and addresses with a port written, are never upgraded | They have no secure address anyone could guess, and are where people's own things live | Try everything: a router's page behind an offer every time |
| D7 | Not under Guard's switches | It breaks no page: where the secure address fails the person is asked, and where it works it is the same site. Guard's switch is for protections that break pages | Under the switch, with the rest |
| D8 | The choice is of a host, in the logins it was made in | As a certificate gone past is (026). What is chosen in a private window goes with the window, and leaves nothing for a window that is not private to show | Of the site, every host of it: asked less, and a choice made for one machine covers another. Or of every login set: a private window's choice then shows outside it |
| D9 | A failure at another host than the one tried is shown as it is | The secure address answered: the site has one. Offering the address in the clear there would say otherwise | Offer whenever an upgraded load fails: simpler, and wrong about such a site |
| D10 | A link tried securely first is a page's load | It crosses schemes from its document, and an engine holds a site's cookies for visits begun at itself back from such a load (072, 073): the core must not send more than a click would | As the load it was to be: a document in the clear would then start a visit of the secure site with those cookies |
| D11 | Trying again is the core's load | The person who presses it expects the same question again where the site still has no secure address | The engine's reload: the secure address fails as itself, and the way on in the clear is gone until the address is typed again |
| D12 | A tab that wakes from its kept state is not tried securely | The state is the engine's to restore, at the address it holds; telling the field another address than the one the engine is going to would be the field lying | Drop the state and load the secure address: the page's place and its list of pages are lost |
| D13 | Fake mode has a host of its own that is tried securely, and no option | Android's tests share one core, started by the first of them: an option of a launch cannot be one test's. A name no other test uses can | An option (`WEBTIGER_FAKE_…`), as fake mode's other needs have: every test of Android's run would then meet it, or none |

## 7. Tests

| Where | What |
|---|---|
| The rule (`wt-core`, 3) | Which addresses have a secure address to try: `http`, no port (the port every such address has is none written), a name of the public web, in whatever letters; nothing of the address changes but its scheme. Which do not: `https` already, a port written, `localhost`, numbers, one word, a name of no known suffix, what is no address of the web. And the same address over `https` for any address in the clear, port and all, which fake mode's own host uses |
| The core, through the contract (`wt-app/tests/https_first.rs`, 21) | Typed in the clear: the secure address is what is loaded, shown (and the address in the clear never is), and kept in history. What has no secure address to try is loaded as written. A new tab, an address from another app, a link opened in a tab: each tried securely first. Each failure that says "no secure site" becomes the offer, with the host, and no way past a certificate; each that does not is shown as it is, and so is a failure at a host the secure address sent the load on to; an adapter that says no address is taken to speak of the load. An engine's own page about the failure, committed at the address that failed, leaves the offer where it is. Once a page has arrived, or the load was stopped, a failure is its own. Going on loads the address as written, once; its host is not asked about again, in any tab or by a link, and another host is, a host of the same site among them. The choice is of its logins: a Space with its own is asked, a private window is asked, and what is chosen there is not chosen outside. Going on is refused where nothing is offered (no tab, an empty one, a page, another failure, a certificate's trouble at an address asked for as secure, an offer whose tab was sent elsewhere, or whose page went on by itself). A link goes on as the link it was. Trying again is the core's load, the secure address first, with the offer there again; no engine is told to reload, a stop is the engine's still, and a site that has gained a secure address arrives there. A Site's home in the clear is at its secure address once that arrives. A tab that comes back at a new start is tried securely, and asked about afresh; one that wakes from its kept state comes back as it was. Fake mode's own host of this device, port and all: tried securely first, offered, gone on to; no other name of this device, beside it or under it; and not outside fake mode |
| A load that replaces another (two of those 21, since; and 1 in each adapter's suite) | The end of a load that was replaced takes nothing from the load that replaced it: the secure address is tried, cannot be had, and the address in the clear is offered; and the tab is on its way meanwhile, with the field saying where to. A load stopped at the address the tab was sent to, one whose engine does not say where, and one the person stopped wherever it had got to, are the tab's own, and end. Once the load that was asked for is under way, what ends is that load, at whatever address; a page's own load that starts and is stopped meanwhile is not the tab's; and a failure lets go of what was held. **In the adapters:** WebKit says the first load was stopped, at its own address, before it says the second started (on the Mac and the iPhone simulator); the System WebView says nothing of the first load's end (on the emulator). Broken on purpose: nine parts of the rule, nine caught |
| The core's older tests | Eleven met the rule and were adapted: a page in the clear is now reached by going on. One of them changed in meaning: a link in the clear of a document in the clear is a page's load when it is tried securely (D10). And one of Android's that goes through the real core: an address from another app is loaded as it was given where it has a port written, and at its secure address where it has none |
| The Apple shell's failed page (`InTheClearTests`, 3; and two pictures on each system) | By `ScriptedCore`: the page is given the host the core names and the one press, and is no certificate's warning; the press asks the core for the tab in front, once, and for another tab when that is in front; where the core offers nothing (a failure of the same code or another, a certificate's, a tab that is loading or has its page whatever host is named) nothing is offered and nothing asked, whoever calls. The failure's words, the warning's with the host in them, and the button's. The catalogue's state "A site with no secure connection", light and dark |
| Android's failed page (`InTheClearTest`, 3; and two pictures) | The same, drawn: the words on the page, the button's words, no certificate's buttons beside them; the press and the request; nothing where nothing is offered; and trying again sends the core the command to load the tab again, and nothing else. The catalogue's state, light and dark, at a phone's width |
| The adapters, against the real engines (1 each: `WebKitAdapterTests`, on the Mac and the iPhone simulator; `SystemWebViewCertificateTest`, on the emulator) | The test site by fake mode's name: asked for securely it is a secure connection that could not be made, reported once, of that address (the core's rule reads where a load failed); the site was asked securely (it counts the secure hellos it refuses) and not in the clear; and in the clear, by the same name, it is there |
| The apps (1 each: `SecureFirstTests`, on the Mac and the iPhone simulator; `AppSecureFirstTest`, on the emulator) | With the real core and the real engine: an address typed in the clear at fake mode's host is tried securely and not in the clear; the page says the site offers no secure connection, names it over the button that goes on, and has no certificate's button; the system's accessibility audit passes over it; trying again asks the site securely again and the offer is there again, with nothing asked in the clear; gone on, the page arrives, asked for once, and is marked not secure; another address of the host is then loaded as written, with no secure hello |

**Broken on purpose:** 54 parts, each made wrong in turn, with the tests that should notice run over each: 54 caught. The core, 41 (the rule's parts; each failure that says so, and the two that decide where; what the tab keeps and says, and an engine's own page about the failure; what is remembered and for whom; the load's kind; fake mode's host; trying again; the refusals). The Apple shell, 7, and Android's, 6 (offered where the tab has not failed, or for every failure; the core asked though nothing is offered, or not told which tab; the certificate's host named; the offer not drawn, by the page or by the window). The apps' own tests and the adapters' were not run over breakages: each breakage of the core or a shell that they would notice is one of these.

## 8. What is not verified

- **The Windows shell** has the words (its resources are made from the same file) and no page: it is not built.
- **Android's button in the dark theme** has an outline too faint to see, as the button under 026's warning has: it reads as words in the frame. Both are the theme's outline colour on the frame's fill; changing it is a change to both, and to the tokens.
- **Only one kind of "no secure site" was met by an engine:** a site that answers a secure hello in plain words (`net.tls`, at once). A site whose secure port is closed, or answers nothing, or has a certificate for another name, is the core's rule by the scripted engine only; and how long an engine waits on a silent port (D5) is not measured. No test may fetch from a site of the public web.
- **A phone.** Android's part ran on an emulator; the iPhone's on the simulator.
- **A site whose secure address answers with a redirect back to the clear** is followed there by the engine: a page's own navigation, and step 4's.
- **A site that answers at its secure address with something else** (a holding page, another site on the same machine) is taken to have a secure address: it arrived. No browser knows better.
- **A kept state of another engine than the tab's** is not used, and the tab is then loaded by its address as it is written, without the secure address first: the choice is made before the state is looked at. Two engines on one system are not built yet.
- **The choices of §6** are recommendations; the owner has not looked at them.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core: the rule, the contract (1.62), the load, the offer, going on, trying again, fake mode's host; its tests, and broken on purpose.
- [x] The shells' failed pages (Apple's systems, Android), and their pictures, each looked at.
- [x] The apps' tests, and each adapter's measurement, on the Mac, the iPhone simulator and the emulator.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-29: `lint`, `core` (877, and the strings tool's 24), `unit` (452 on the Mac), `build`, the Mac's UI suite (74), `ios` (433 on the iPhone simulator), the iPhone's UI suite (63), `android` (568 and 40 on the JVM) and `android-device` (244 on the emulator).
- [x] A page's own navigations: measured, designed and built as a step of their own, [077](077-https-first-a-pages-navigations.md).
