# 074 — A pressed link, cleaned (W4)

| | |
|---|---|
| **Status** | **Designed; not built.** It is the last step of link cleaning ([068](068-link-cleaning.md) §5, step 4). The engines are to be measured first (§5, step 1): what is said below of what they do is what is expected, and is marked so until it has been seen. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "link cleaning". 000 §5.9: "Tracking parameters are removed from navigations in the core" |
| **Contract** | Designed: nothing of the messages changes. One function more on the fast path (§4), with the contract's number raised for it |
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

**What then.** The navigation is not begun. The page is sent to the clean address **as the page sends it** (072): by a script in the page's own document. To the engine, and so to the site, it is the same visit the click would have been, to an address without the tail:

- **the same cookies:** the ones a site lets a visit from another site carry, and not the ones it keeps for visits begun at itself (expected, from 072 §3.1's row for a script in another site's page);
- **the page behind it,** to go back to (expected; and on the System WebView to be seen with a touch: 072 found that a page a script sent on with nobody having touched anything is one the WebView does not go back to);
- **where it came from** (`Referer`): what the click would have carried (D4).

**What a person sees.** The address they arrive at is the clean one, in the address field and in history, and Back goes to the page that had the link. Nothing says that something was taken out (068 D5). The address with its tail is never shown: the navigation that had it was never begun.

**When it cannot be done.** Cleaning is a protection, and one that fails must not break the page:

- **On WebKit,** which waits for the shell's answer about a navigation: the page is sent on first, and only then is the link's own navigation refused. If the script could not be run, the navigation is allowed as it was written.
- **On the System WebView,** which wants its answer at once: the navigation is refused, and the page then sent on. A script that sends a page to an address of the web has nothing to fail on while the page is there; if the page has gone meanwhile, it has gone somewhere, and nothing more is done.

Never, on either: the clean address handed to the engine as the browser's own load. That would send the cookies a site keeps for itself with a visit another site's link began (072).

## 4. The contract

**Designed.** No message changes: the core's models hear of the clean navigation as they hear of any navigation a page makes.

**The fast path** has one function more, beside the navigation check, which an adapter asks about a link that the check has allowed:

- **`wt_nav_clean`**: given the navigation (its address, the web view, that it is the top frame's and a person's doing) and the address of the page it is pressed in, it writes where the web view is to go instead, into room the caller gives, and how long that is; nothing, when the navigation is to go as it is written. A clean address is never longer than the one it was made from, so the caller's room is the address's own length. On any error nothing is written: the navigation goes as it is.

It reads what the fast path already has: Guard's switches, and which web view is whose (067). The list and the rule stay the core's (068 D7): no shell has them.

## 5. In what order

1. **Measure,** on WebKit (Mac, iPhone simulator) and the System WebView (emulator), with the test site's two names and a page of links with tails:
   - a link's navigation refused where the shell is asked, and the page sent to another address by a script: what the site is asked with (each kind of cookie, `Sec-Fetch-Site`, `Referer`), the history after it (and on the WebView whether it will go back, after a touch), what the adapter hears and reports, and that the page is asked whether it may be left (`beforeunload`) once and not twice;
   - on WebKit, the page sent on while the shell's answer is still awaited: which navigation goes;
   - what each engine says of a navigation where the shell is asked: that a link was pressed, that it is a redirect, and what `Referer` it was to carry (for a plain link, and for one that says none is to be carried);
   - a way for a script to send the page on with no `Referer`, where the link would have carried none;
   - a link that says it is a download.
2. **The core:** the fast path's function, by the rule of §3.
3. **Each adapter** asks it, and sends the page on.
4. **The apps' tests:** a link with a tail, pressed, arrives without it; Back goes to the page that had it; within the site, and where Guard is off, it arrives as written.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The core answers on the fast path, with the clean address; the adapter stops the navigation and sends the page on | It is a question about a navigation, asked where an engine waits for the answer, which is what the fast path is for; and what follows is the page's navigation, which the models hear of as they hear of any | The adapter reports the link and the core asks for a load back: the core's own load, with a wait in the middle of a click, for what is not the person's own load |
| D2 | Only a link a person pressed that takes the whole page to another site | It is what the engines say plainly, and the common case. A script's own navigation, a form and a redirect are told to a shell with less, and stopping them breaks more | Every navigation of the top frame: more is cleaned, and more is broken |
| D3 | Sent on as the page's navigation (072) | It is the same visit the click was: the same cookies, the page behind it | The browser's own load of the clean address: the cookies a site keeps for itself go with a visit another site began |
| D4 | It carries where it came from as the click would have, where the engine says what the click was to carry; where the engine does not say, nothing | A link can say that nothing is to be carried, and a script's navigation does not read the link. To carry what the page asked to be kept back would be to tell the site more than the click did | Always as the page's own navigations carry it: simpler, and a link that asked for nothing to be said has its page's site said |
| D5 | A link that says it is a download is left as it is | What it does is not to take the page anywhere | Cleaned: the download would have to be begun some other way |
| D6 | When it cannot be done, the link goes as it was written (WebKit); the navigation is refused first where the engine will not wait (the System WebView) | A protection that fails must not break the page; and the System WebView gives no other order | Refuse first everywhere: one way, and a click that now and then does nothing |
| D7 | Under Guard's switch for the page that has the link | 068 D4: it is one of Guard's protections, and a page it breaks is mended by the same switch | A switch of its own |

## 7. Tests

To be written with each step. Foreseen:

| Where | What |
|---|---|
| The engines as they are | Step 1's measurements, kept as tests |
| The core, through its C functions | The function answers with the clean address for a pressed link to another site with a tail, and with nothing for: no tail; the page's own site; a frame's navigation; one that is nobody's doing; Guard off for the page, the Space, everywhere; a web view that is nobody's; an address that is none of the web's. The address written is the one 068's rule gives, and fits the room |
| Each adapter | A pressed link with a tail arrives without it, as the click would have (cookies, where from), with the page behind it; one within the site, a form, a script's navigation, a link in a frame and a download go as written; the site is never asked for the address with its tail; nothing is reported as having failed |
| The apps | A link with a tail, pressed, arrives without it, and Back goes to the page that had it |

## 8. What is not verified

- **Everything of §3 that is said of the engines** is expected, and not yet seen.
- **What a page loses.** A script's navigation does not do everything a link does: a link can ask that another address be told of the click (`ping`), and can say how the visit is to be made in ways a script cannot. What is lost is to be listed once measured.
- **A link that opens a window of its own.** The engine makes the window and loads the link in it (006); whether that load can be cleaned the same way, in the new window's empty document, is to be looked at after this.
- **A page that counts on its tail.** As in 068 §8: Guard's switch for the page that has the link is the way round it.
- **The choices of §6** are recommendations; the owner has not looked at them.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The engines measured, and what is found written here.
- [ ] The core.
- [ ] The adapters.
- [ ] The apps' tests.
- [ ] The gate.
