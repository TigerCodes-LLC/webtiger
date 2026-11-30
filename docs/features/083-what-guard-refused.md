# 083 — What Guard refused (W4)

| | |
|---|---|
| **Status** | **Designed; nothing is built or measured.** Guard's panel says whether Guard is on for a page, and nothing of what it did there: when the panel was built there were no lists to refuse by, and WebKit says nothing of what a list refused ([078](078-the-guard-mark-and-its-panel.md) D4). There are lists now ([081](081-a-list-a-person-adds.md)). This is a count of what Guard refused for the page a tab shows. Where the core is asked about every request (Android) it can count exactly, and that much is recommended to be built. What WebKit can be made to say is to be measured first, and what the panel says there is the owner's to choose (§6 D2): nothing of a count is built on WebKit until then. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "the Guard panel". 000 §5.8: "The Guard mark in the address field shows a count and opens a panel" |
| **Contract** | **1.71, to come** (§4): what the panel is told of a page, asked when it opens |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, and the fast path that asks it about each request. [067](067-guards-switches.md): the switches. [078](078-the-guard-mark-and-its-panel.md): the mark and the panel, its "not in: a count", and its D4. [076](076-guard-on-webkit.md) §8: WebKit says nothing of what a list refused |
| **Last updated** | 2026-11-30 |

## 1. User story

The shield says Guard is on for this site. I added a list, and the page looks the same as ever. Did Guard do anything here? I want the panel to say how many things it kept this page from fetching, so that I can tell a list that works from one that does nothing, and a page that was left alone from one that was not.

## 2. What is in it, and what is not

**In:**

- **A count for the page a tab shows:** how many requests Guard refused since the page began to load, in the page and in the frames within it.
- **In the panel,** under what Guard is for the site: "Refused on this page: 12". Asked when the panel opens, and again every second while it is open, as the list of downloads is.
- **Where the core is asked about each request** (Android): the count is exact, and is the core's own.

**Not in, each with where it goes:**

- **A number on the mark itself.** The plan has the mark show a count. A number in the address row is drawn at every page and changes while a person reads; the mark was made quiet on purpose (078 D2). Whether it carries a number is a design of its own, and the owner's (D3).
- **What was refused, by name.** The addresses a page asked for are what a person visited: they are in no list, no log and no message. A count only.
- **What was hidden.** A thing hidden is not a request refused. (How many rules matched in a page is not known to the core on either engine.)
- **WebKit, until measured and chosen** (§3.3, D2).
- **A count kept across pages or days** ("Guard has refused 10,000 things"): nothing asks for it, and it would be a record of browsing.

## 3. The rule

### 3.1 What is counted

A request the blocker refused for a page in a web view: one for which the fast path answered "block" (064). Counted for the web view, from the request for the page's own document to the next such request.

- **A page begins** when its web view asks about a request for the top frame's own document. That request is never refused (064 D5) and is asked about all the same: it is where one page's count ends and the next begins, on the fast path itself, with no wait for the shell to say a page has committed.
- **Guard off for the page:** nothing is refused, and the count is nought. The panel then says nothing of a count: "off" is what it says.
- **A page that came back** without asking for its document again (back, from the WebView's own memory of it) has asked for nothing: its count is what it was when it was left, if the web view has asked for no other document since, and otherwise it is not known. *To be measured in step 0: what the System WebView asks for when a page comes back.*

### 3.2 Where it is kept

With the fast path's own state, beside the switches: a number for each web view, which the fast path adds to from any thread and the core's thread reads when the panel asks. It is not in the store, and is gone with the web view.

It is not in the window's snapshot. A snapshot is sent when a model changes; a count changes with every refused request, from threads that are not the core's. The panel asks.

### 3.3 WebKit

WebKit holds a page against a list by itself (076), and tells nobody what it refused: there is no public way to be told. What can be known without one is to be measured (step 0):

- **What a refused load looks like to a script.** An element whose load fails is told so. A script of the adapter's, in a world of its own that the page's scripts cannot reach, could hear that for pictures, scripts and style sheets, say what was asked for, and have the core say whether Guard's rules would have refused it. What a page fetches by script, a frame, a font and a beacon say nothing when refused.
- So such a count would be **of some kinds of thing and not others**: a number that is always too low, by how much depending on the page.

That is a different thing from Android's count. Whether WebKit's panel says such a number ("at least 7"), says nothing, or both systems say nothing so that they agree, is D2.

## 4. The contract

**To come, as 1.71:** a request by which a shell asks what Guard did for the page a tab shows, answered with whether a count is known there and what it is. Asked when the panel opens and while it is open. No event, and nothing in the window's snapshot.

## 5. In what order

0. **Measured first.** On Android: what the WebView asks about when a page comes back from its memory, and when a page is loaded again. On WebKit, in the adapter's suite against the test site's page of kinds: which kinds of refused load a script in a world of its own is told of, and whether it is told the address.
1. **The core:** the count on the fast path, begun again at a page's own document; the request; `FakeShell`, with a scripted engine that asks about requests.
2. **Android:** the panel's line, asked while the panel is open; the app's own test, with the suite's list.
3. **WebKit:** as the owner chooses (D2).
4. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The count is of requests refused for the page a tab shows, since its own document was asked for; in the panel; asked, not pushed | It answers "did Guard do anything here", for the page in front, and costs nothing while nobody looks | A count pushed in the snapshot: live in the mark, and a message for every refused request |
| D2 | **The owner's:** Android says its exact count. On WebKit the panel says nothing of a count, until it is measured what WebKit can say, and then the owner chooses | A number that is always too low is not the number Android's is; and 078 D4 held that a count on one system alone says something false. Both cannot be had | "At least N" on WebKit. Or no count on either system, so that they agree. Or the exact count on Android alone, said plainly to be Android's |
| D3 | The mark carries no number | It is drawn at every page; a number that climbs while a page loads draws the eye to itself (078 D2) | A number on the mark, as the plan has it |
| D4 | Nothing of what was refused is kept or shown but how many | The addresses are what a person visited | A list of what was refused, in the panel: useful to somebody mending a broken page, and a record of browsing |

## 7. Tests

To be written with each step.

## 8. What is not verified

- **Everything:** nothing is built or measured yet.

## 9. Done checklist

- [ ] The owner's word on §6, and on D2 above all.
- [ ] Measured first (step 0).
- [ ] The core (step 1).
- [ ] Android (step 2).
- [ ] WebKit, as chosen (step 3).
- [ ] The gate.
