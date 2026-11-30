# 083 — What Guard refused (W4)

| | |
|---|---|
| **Status** | **Built in the core and on Android, as recommended; nothing of it on WebKit, which waits on the owner (D2).** Guard's panel said whether Guard is on for a page, and nothing of what it did there: when the panel was built there were no lists to refuse by, and WebKit says nothing of what a list refused ([078](078-the-guard-mark-and-its-panel.md) D4). There are lists now ([081](081-a-list-a-person-adds.md)). The core counts what Guard refused for the page a web view shows, on the fast path, from the page's own document to the next, and says it when asked. Android's panel says it: "Refused on this page: 12". The app's own test on an emulator adds the suite's list and sees the panel say the one thing it refused. What WebKit can be made to say was measured (§5.1: a refused picture, script or style sheet can be heard of, and a refused frame, font or fetch cannot), and what the panel says there is the owner's to choose: on Apple's systems the panel is as it was. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "the Guard panel". 000 §5.8: "The Guard mark in the address field shows a count and opens a panel" |
| **Contract** | **1.71** (§4): `QueryGuardRefused` and its answer, `GuardRefused`: what the panel is told of a page, asked when it opens and while it is open |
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
- **A page that comes back,** and one that is loaded again, ask for their own document again (§5.1): the count begins again with it. What the WebView still has of the page is not asked for a second time; a thing that was refused was never had, and is asked for, and counted, again.

### 3.2 Where it is kept

With the fast path's own state, beside the switches: a number for each web view, which the fast path adds to from any thread and the core's thread reads when the panel asks. A fixed table of atomic numbers, and no lock: the fast path waits for nobody. It is not in the store, and is gone with the web view: a web view's place is given up when the core next says which web views there are. (More web views at once than the table has places, 256, are not counted for.)

It is not in the window's snapshot. A snapshot is sent when a model changes; a count changes with every refused request, from threads that are not the core's. The panel asks.

### 3.3 WebKit

WebKit holds a page against a list by itself (076), and tells nobody what it refused: there is no public way to be told. What can be known without one is to be measured (step 0):

- **What a refused load looks like to a script** (as measured, §5.1). An element whose load fails is told so, and a script of the adapter's, in a world of its own that the page's scripts cannot reach, hears it: for a picture, a script and a style sheet, with the address that was asked for. The core could then say whether Guard's rules would have refused that address (a load that failed by itself looks the same). A refused frame, a font and what a page fetches by script say nothing, to anybody; and nothing that was refused is among what the page is told it loaded.
- So such a count would be **of some kinds of thing and not others**: a number that is always too low, by how much depending on the page. A page's advertisements are most often frames, and what follows a person about is as often fetched by script as it is a picture.

That is a different thing from Android's count. Whether WebKit's panel says such a number ("at least 7"), says nothing, or both systems say nothing so that they agree, is D2.

## 4. The contract

**1.71, as built:** `QueryGuardRefused { tab_id }` → `GuardRefused { known, count }`. Known where the shell's engine asks the core about each request, for a tab that shows a page in a web view, while Guard is on for the page; elsewhere `known` is false and `count` 0: for a shell whose engine holds a list (WebKit), a tab with no page yet, one that is asleep, a page Guard is off for, and a tab there is none of. Asked when the panel opens and while it is open. No event, and nothing in the window's snapshot. No function of the fast path's is new: `wt_guard_check` counts as it answers.

## 5. In what order

0. **Measured first** (§5.1). On Android: what the WebView asks about when a page comes back, and when a page is loaded again. On WebKit, against the test site's page of kinds: which kinds of refused load a script in a world of its own is told of, and whether it is told the address.
1. **The core:** the count on the fast path, begun again at a page's own document; the request; `FakeShell`, with a scripted engine that asks about requests.
2. **Android:** the panel's line, asked while the panel is open; the app's own test, with the suite's list.
3. **WebKit:** as the owner chooses (D2).
4. **The gate.**

### 5.1 Step 0, as measured (2026-11-30)

With probes run by hand and not kept, against the test site's page of kinds, which fetches one thing of each kind.

**WebKit** (the Mac; a web view of the probe's own, a script of the probe's at each document's start in a world of its own, which hears of every load and every failed load, and of what the page is told it fetched):

| | with no list | under a list that refuses all six |
|---|---|---|
| The site was asked for | the page and all six | the page alone |
| A picture, a script, a style sheet | each "loaded" | each "failed", with its address |
| A frame | "loaded" | nothing |
| A font, what a script fetched | nothing of either, loaded or failed | nothing |
| What the page is told it fetched (its own record of timings) | all six | none of the six |

So three kinds of six can be heard of, and for those the address is known. Nothing tells a refused frame, font or fetch from one that was never asked for.

**The System WebView** (the emulator; the adapter's suite, the core's part played by the test, which sees every request it is asked about): a page asks about its own document first, and then each thing it fetches; a page loaded again, a page gone back to, and one gone forward to each ask about their document again, and then about what they fetch (but for what the WebView still holds: the picture was not asked about a second time). So a page's count begins at its own document, however the page came.

**Not measured:** a phone; an iPhone (the probe ran on the Mac alone); a page the WebView keeps whole in memory and shows again with nothing asked, which these pages were not.

### 5.2 Steps 1 and 2, as built

**The core.** The count is kept beside the fast path's switches (`wt-ffi`, `refused.rs`): `wt_guard_check` begins a web view's count again when it is asked about the top frame's own document, and adds one for each request it answers "block" for. The models answer `QueryGuardRefused` (`wt-app`): known or not as §4 says, and the number read from whoever answers the fast path.

**Android.** The window's model asks when the panel opens and every second while it is open, and forgets what it was told when the panel is shut; the panel says the count under the sentence that says Guard is on, and says none under one that says it is off, whatever was last said. The words are in `Localization/strings.json` (`guard.refused`) for every platform; only Android's panel says them.

**What the tests hold.** The table by itself (`wt-ffi`, 3): a page begins at nought and each refusal is one more, for its web view alone; a web view that has gone gives its place up, and one past the last place is not counted for; refusals counted from eight threads at once are all counted. Through the C ABI with the real blocker (`wt-ffi`, 3): what is refused is counted, whatever it is for, and what is allowed is not; what is refused in another web view is not this page's; the page's own document begins the count again, and a frame's document, and another web view's, begin nothing; with Guard off for the site, the Space or everywhere nothing is refused, counted or said to be known; a tab there is none of has nothing known; nothing is known of what an engine that holds a list refused, whoever asks the fast path, nor of a tab with no page yet, nor of one whose first page is on its way; and three hundred web views one after another, more than the table has places, each give their place up for the next. On the JVM, Android's panel against a scripted core (`GuardTest`, 3 more): it says how many requests were refused where the core says that is known (nought is a count), and nothing where it is not; it asks again every second while it is open and not after, and shows nothing of the old count when opened again; and under a sentence that says Guard is off no count is said. The real core through JNI answers the question (`NativeCoreTest`, in the test of what a page's names hide). On the emulator (`AppGuardListsTest`, the same 1): the panel says "Refused on this page: 0" with no list, 1 with the suite's list (the picture; what the list hides is no request), and 0 for a page loaded with the list off. The catalogue's picture of the panel with nothing turned shows the line on Android (2 pictures drawn again, and looked at).

**Broken on purpose** (2026-11-30): 32 changes, 22 in the core and 10 in Android's panel; every one fails a test now. One did not at first: a web view given a new place each time something was counted of it passed, because in every test its own place came before any that was nobody's; the table's test now counts of a web view that has such places before it. Three checks were taken out before that for changing nothing a test could see: that a web view is one the core knows before anything is counted of it (what is counted of one it does not know is let go when the core next says which there are); that no web view at all, 0, has no place (what is counted there is nobody's); and that the panel's model shows only the answer to its last question (it asks again a second later).

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The count is of requests refused for the page a tab shows, since its own document was asked for; in the panel; asked, not pushed | It answers "did Guard do anything here", for the page in front, and costs nothing while nobody looks | A count pushed in the snapshot: live in the mark, and a message for every refused request |
| D2 | **The owner's:** Android says its exact count. On WebKit the panel says nothing of a count until the owner has chosen, knowing what WebKit can say (§5.1: pictures, scripts and style sheets, and not frames, fonts or fetches) | A number that is always too low is not the number Android's is; and 078 D4 held that a count on one system alone says something false. Both cannot be had | "At least N" on WebKit. Or no count on either system, so that they agree. Or the exact count on Android alone, said plainly to be Android's |
| D3 | The mark carries no number | It is drawn at every page; a number that climbs while a page loads draws the eye to itself (078 D2) | A number on the mark, as the plan has it |
| D4 | Nothing of what was refused is kept or shown but how many | The addresses are what a person visited | A list of what was refused, in the panel: useful to somebody mending a broken page, and a record of browsing |

## 7. Tests

To be written with each step.

## 8. What is not verified

- **WebKit:** nothing is built there, by D2. The measurement of §5.1 was of the Mac alone.
- **A phone.** The emulator is what there is.
- **A page the WebView shows again from its memory with nothing asked:** the pages measured asked for their document again (§5.1). One that did not would keep the count it had.
- **More than 256 web views alive at once:** not counted for past the 256th, and not tried in the app (a tab out of sight sleeps and gives its web view up).

## 9. Done checklist

- [ ] The owner's word on §6, and on D2 above all.
- [x] Measured first (step 0): §5.1.
- [x] The core (step 1): contract 1.71.
- [x] Android (step 2): on the JVM and on an emulator.
- [ ] WebKit, as chosen (step 3).
- [x] The gate over the core and Android: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1027, and the strings tool's 24), `unit` (548 on the Mac), `build`, the Mac's UI suite (83), `ios` (529 on the iPhone simulator), the iPhone's UI suite (72), `android` (636 and 43 on the JVM) and `android-device` (266 on the emulator).
