# 075 — HTTPS first (W4)

| | |
|---|---|
| **Status** | **Designed; not built.** The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "HTTPS first". 000 §5.9: "Top-level loads are upgraded; a plain-HTTP fallback asks" |
| **Contract** | Designed (§4): a tab's view says when its failed page can be gone past in the clear; one request to do so |
| **Builds on** | `wt-core`: addresses, and which hosts are of this device or this network. [021](021-certificate-errors.md), [026](026-past-a-certificate.md): the failed page, the codes a load fails with, and a way past one kind of failure that a person chooses. [031](031-links-from-other-apps.md), [018](018-link-in-new-tab.md): the loads the core begins for an address somebody else wrote |
| **Last updated** | 2026-11-28 |

## 1. User story

An old link in a letter, or one I type from a printed page, begins `http://`. Followed as written, everything I send and everything I am shown crosses the network in the clear, though nearly every site today has a secure address too.

I want WebTiger to try the secure address first. Where the site has one I am simply there, securely. Where it has none, WebTiger says so and asks before it goes on in the clear: I decide, knowing.

## 2. What is in it, and what is not

**In (the first step):** an address the core loads that begins `http://` is tried at its `https://` address first:

- what a person types with `http://` written out (a name typed bare is `https://` already);
- a link from another app (031);
- a link, or a picture, of a page opened in a tab of its own (018, 022);
- a Site's home, and a tab that comes back, where their address is such a one.

When the secure address cannot be had, the tab shows that, with a way to go on in the clear that the person chooses.

**Not in, each with where it goes:**

- **A page's own navigations:** a link that is pressed, a redirect, what a script does. They are the engine's, and upgrading them needs each adapter, as link cleaning's last step did ([074](074-a-pressed-link-cleaned.md)). The next step, with its own measuring.
- **What a page fetches** (pictures, scripts over `http://` in a secure page): the engines' own rules for mixed content.
- **Hosts of this device or this network:** `localhost`, an address written in numbers, a name of one word. They have no secure address to try, and are loaded as written.
- **An address with a port written out** (`http://example.com:8080`): the secure address of another port is nobody's to guess. As written.

## 3. The rule

**Which addresses are upgraded.** One the core is about to load, of the scheme `http`, with no port written, whose host is a name of the public web (as the address field's own rules have it: a name that ends in a known suffix), and whose host the person has not already chosen to visit in the clear (below). Its secure address is the same address with `https` for `http`. Nothing else of it changes.

**What is loaded** is the secure address, as the same kind of load it was to be: the person's own, or a page's (072). The address field shows what is being loaded.

**When the secure address arrives,** that is all: the tab is at the secure address, as though it had been written so. A site that then sends the page back to its `http://` address by a redirect is followed there: that is the site's own navigation, and the next step's to look at.

**When it does not.** A load that was upgraded and fails in a way that says "no secure site here" does not show that failure as it is. The tab shows that the site has no secure connection to offer, and offers to go on without one:

- **failures that say so:** the site could not be reached at its secure port, it did not answer in time, a secure connection could not be made, or its certificate is not trusted, not valid today, or for another name (`net.connect`, `net.timeout`, `net.tls` and what is under it);
- **failures that do not:** no connection to the internet at all, a name that could not be found, a load that was stopped (`net.offline`, `net.dns`, `net.cancelled`), and anything else: they are shown as what they are. The plain address would fail the same way.

**Going on in the clear** is the person's choice, made in the failed page. The core then loads the address as it was written, and remembers the host until the app is quit: its `http://` addresses are loaded as written from then on, without asking again. Nothing of it is kept in the store.

**A certificate that is not trusted, on an upgraded load,** is not offered to be gone past (026): the person asked for the plain address, and the plain address is what is offered. Asked for by its secure address, the same site shows its certificate's trouble as before.

**What a person sees:** for a site with a secure address, nothing but the secure address in the field. For one without, a page that says so, with one button; and after it, the site in the clear, marked as every page that came in the clear is.

## 4. The contract

**Designed.**

- **`TabView.plain_fallback`** (an address; a person's, and marked so): with a failure shown, the address the tab would load in the clear if the person chose to. Empty otherwise. The failure's code is then `net.https_unavailable`, which each shell has words for.
- **`LoadInTheClear { tab_id }`** (a request): the person chose it, in a tab whose view offers it. The core loads the address, and remembers its host for the run. Refused (`tab.no_fallback`) for a tab that offers none.

Nothing for a shell's engine: the secure address is loaded as any address is.

## 5. In what order

1. **The core:** which addresses are upgraded; the load; the failure turned into the offer; the request, and the hosts remembered for the run. Through `FakeShell`, whose scripted engine fails a load with whatever code a test says.
2. **Each shell's failed page:** the words, and the button, beside what 026 put there. Their pictures.
3. **The apps' tests.** The test site is at this device's own address, which is never upgraded. A knob of fake mode's (`WEBTIGER_FAKE_HTTPS_FIRST_LOCAL=1`; on Android `--ez webtiger.fake.https_first_local true`) has the core upgrade such an address too, port and all, for a suite that must see it: the test site answers a secure hello in plain words and closes, which to an engine is a secure connection that could not be made. So an app's test sees the offer, takes it, and arrives in the clear.
4. **A page's own navigations:** measured first, then built with the adapters. A step of its own.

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

## 7. Tests

To be written with each step. Foreseen:

| Where | What |
|---|---|
| The rule (`wt-core`) | Which addresses have a secure address to try: `http`, no port, a name of the public web; and which do not: `https` already, a port written, `localhost`, numbers, one word, what is no address of the web. The secure address is the same but for its scheme |
| The core, through the contract | Typed with `http://`, from another app, opened in a tab (as the person's own, and as a page's): the secure address is what is loaded, shown and kept in history when it arrives. Each failure that says "no secure site" becomes the offer, with the plain address; each that does not is shown as it is. The offer taken loads the plain address, and the host is not upgraded again in any tab until a new start; refused where no tab offers it. A secure address asked for as such, with a certificate that is not trusted, is 026's as before |
| Each shell's failed page | The words and the button, by `ScriptedCore`; the request sent when it is pressed; its pictures |
| The apps | With fake mode's knob: a plain address is tried securely, the offer is shown, taken, and the page arrives in the clear |

## 8. What is not verified

- **Everything.** Nothing is built.
- **A site that answers at its secure address with something else** (a holding page, another site on the same machine) is taken to have a secure address: it arrived. No browser knows better.
- **The choices of §6** are recommendations; the owner has not looked at them.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The core.
- [ ] The shells' failed pages, and their pictures.
- [ ] The apps' tests.
- [ ] The gate.
- [ ] A page's own navigations: measured, and designed as a step of their own.
