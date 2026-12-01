# 083 — What Guard refused (W4)

| | |
|---|---|
| **Status** | **Built on every system.** Guard's panel said whether Guard is on for a page, and nothing of what it did there: when the panel was built there were no lists to refuse by, and WebKit says nothing of what a list refused ([078](078-the-guard-mark-and-its-panel.md) D4). There are lists now ([081](081-a-list-a-person-adds.md)). The core counts what Guard refused for the page a web view shows, on the fast path, from the page's own document to the next, and says it when asked. The panel says it, in the same words everywhere: "Refused on this page: 12". **On Android the number is every request refused.** **On a Mac and an iPhone it is what WebKit lets anybody hear of:** the pictures, scripts, style sheets, films and sounds of a page whose load was refused, and not its frames, its fonts, or what its scripts fetch; so it is lower than what was refused, by how much depending on the page (§3.3). **That the panel says it there as the plain number is the owner's choice (D2, 2026-11-30).** Each app's own test adds the suite's list and sees the panel say the one thing it refused. The other choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "the Guard panel". 000 §5.8: "The Guard mark in the address field shows a count and opens a panel" |
| **Contract** | **1.71** (§4): `QueryGuardRefused` and its answer, `GuardRefused`: what the panel is told of a page, asked when it opens and while it is open. **1.72:** the answer is known on every engine; no message is new |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, and the fast path that asks it about each request. [067](067-guards-switches.md): the switches. [078](078-the-guard-mark-and-its-panel.md): the mark and the panel, its "not in: a count", and its D4. [076](076-guard-on-webkit.md) §8: WebKit says nothing of what a list refused |
| **Last updated** | 2026-11-30 |

## 1. User story

The shield says Guard is on for this site. I added a list, and the page looks the same as ever. Did Guard do anything here? I want the panel to say how many things it kept this page from fetching, so that I can tell a list that works from one that does nothing, and a page that was left alone from one that was not.

## 2. What is in it, and what is not

**In:**

- **A count for the page a tab shows:** how many requests Guard refused since the page began to load, in the page and in the frames within it.
- **In the panel,** under what Guard is for the site: "Refused on this page: 12". Asked when the panel opens, and again every second while it is open, as the list of downloads is.
- **Where the core is asked about each request** (Android): the count is exact, and is the core's own.
- **Where the engine holds the rules by itself** (WebKit: a Mac, an iPhone): the count is of what the adapter heard was not fetched and the core says the rules refuse (§3.3). The same words, and a lower number.

**Not in, each with where it goes:**

- **A number on the mark itself.** The plan has the mark show a count. A number in the address row is drawn at every page and changes while a person reads; the mark was made quiet on purpose (078 D2). Whether it carries a number is a design of its own, and the owner's (D3).
- **What was refused, by name.** The addresses a page asked for are what a person visited: they are in no list, no log and no message. A count only.
- **What was hidden.** A thing hidden is not a request refused. (How many rules matched in a page is not known to the core on either engine.)
- **Words that say WebKit's number is a lower one** ("at least 7"): the owner chose the plain number (D2).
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

WebKit holds a page against a list by itself (076), and tells nobody what it refused: there is no public way to be told. What can be known without one was measured (step 0, and again as step 3 was built):

- **What a refused load looks like to a script** (as measured, §5.1). An element whose load fails is told so, and a script of the adapter's, in a world of its own that the page's scripts cannot reach, hears it: for a picture, a script and a style sheet, with the address that was asked for. The core could then say whether Guard's rules would have refused that address (a load that failed by itself looks the same). A refused frame, a font and what a page fetches by script say nothing, to anybody; and nothing that was refused is among what the page is told it loaded.
- So such a count is **of some kinds of thing and not others**: a number that is too low, by how much depending on the page. A page's advertisements are most often frames, and what follows a person about is as often fetched by script, or is a picture a script asks for and never puts in the page, as it is a picture in the page.

That is a different thing from Android's count. Whether WebKit's panel says such a number ("at least 7"), says nothing, or both systems say nothing so that they agree, was D2. **The owner chose (2026-11-30): the panel says the number on a Mac and an iPhone too, in Android's words, as the plain number, knowing it is lower than what was refused.**

**How it is counted there** (step 3, §5.3). The adapter's script hears that an element's load failed and says what was asked for. The adapter asks the core, on the fast path, whether Guard's rules refuse that for the page the tab shows; a load that failed by itself is one the core says no of. What the core says it refuses it counts, in the one place it counts for any engine. And the adapter asks about the page's own document as the page commits, which is where a count begins again (§3.1): so a page loaded again, or gone back to, begins at nought on WebKit as it does on Android.

## 4. The contract

**1.71, as built:** `QueryGuardRefused { tab_id }` → `GuardRefused { known, count }`. Known where the shell's engine asks the core about each request, for a tab that shows a page in a web view, while Guard is on for the page; elsewhere `known` is false and `count` 0: for a shell whose engine holds a list (WebKit), a tab with no page yet, one that is asleep, a page Guard is off for, and a tab there is none of. Asked when the panel opens and while it is open. No event, and nothing in the window's snapshot. No function of the fast path's is new: `wt_guard_check` counts as it answers.

**1.72, as built:** the answer is known on every engine: for a tab that shows a page in a web view, while Guard is on for the page. The count is of what the fast path was asked about and refused, whoever asked: every request, from an engine that asks about each; and from a shell whose engine holds a list, the things it heard were not fetched, and the page's own document as it commits. No message and no function is new: a shell on WebKit calls `wt_guard_check`, which it had no call for before.

## 5. In what order

0. **Measured first** (§5.1). On Android: what the WebView asks about when a page comes back, and when a page is loaded again. On WebKit, against the test site's page of kinds: which kinds of refused load a script in a world of its own is told of, and whether it is told the address.
1. **The core:** the count on the fast path, begun again at a page's own document; the request; `FakeShell`, with a scripted engine that asks about requests.
2. **Android:** the panel's line, asked while the panel is open; the app's own test, with the suite's list.
3. **WebKit:** as the owner chose (D2): §5.3.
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

**WebKit again, as step 3 was built** (the Mac, with a probe not kept, and then by the adapter's suite, which holds each line of this on the Mac and, but for the film, on the iPhone simulator):

| What failed to load | Heard of |
|---|---|
| A film, a film's own part that names where it is from, a sound | Yes, with the address: where the engine fetches them. A web view in a window fetches a page's films as the page loads; one in no window does not |
| What a link asks for ahead of its use (`preload`) | Yes, with the address; nothing says what kind of thing it is for |
| A picture a script asks for and never puts in the page | No: the engine tells that picture, and nothing in the page hears |
| A picture within a part of the page closed off from it (a shadow tree) | No: what the engine says does not leave that part |
| A picture that names nothing (`src=""`) | Yes, and it reads as asking for the page's own address, which nobody asked for |
| A picture the page carries within itself (`data:`) that is no picture | Yes, with all of itself for an address |
| A failure a page's script makes up | Yes, and it says of itself that the engine did not say it |

### 5.2 Steps 1 and 2, as built

**The core.** The count is kept beside the fast path's switches (`wt-ffi`, `refused.rs`): `wt_guard_check` begins a web view's count again when it is asked about the top frame's own document, and adds one for each request it answers "block" for. The models answer `QueryGuardRefused` (`wt-app`): known or not as §4 says, and the number read from whoever answers the fast path.

**Android.** The window's model asks when the panel opens and every second while it is open, and forgets what it was told when the panel is shut; the panel says the count under the sentence that says Guard is on, and says none under one that says it is off, whatever was last said. The words are in `Localization/strings.json` (`guard.refused`) for every platform. (When this step was built only Android's panel said them; since step 3, every panel does.)

**What the tests hold.** The table by itself (`wt-ffi`, 3): a page begins at nought and each refusal is one more, for its web view alone; a web view that has gone gives its place up, and one past the last place is not counted for; refusals counted from eight threads at once are all counted. Through the C ABI with the real blocker (`wt-ffi`, 3): what is refused is counted, whatever it is for, and what is allowed is not; what is refused in another web view is not this page's; the page's own document begins the count again, and a frame's document, and another web view's, begin nothing; with Guard off for the site, the Space or everywhere nothing is refused, counted or said to be known; a tab there is none of has nothing known; nothing is known of what an engine that holds a list refused, whoever asks the fast path, nor of a tab with no page yet, nor of one whose first page is on its way; and three hundred web views one after another, more than the table has places, each give their place up for the next. On the JVM, Android's panel against a scripted core (`GuardTest`, 3 more): it says how many requests were refused where the core says that is known (nought is a count), and nothing where it is not; it asks again every second while it is open and not after, and shows nothing of the old count when opened again; and under a sentence that says Guard is off no count is said. The real core through JNI answers the question (`NativeCoreTest`, in the test of what a page's names hide). On the emulator (`AppGuardListsTest`, the same 1): the panel says "Refused on this page: 0" with no list, 1 with the suite's list (the picture; what the list hides is no request), and 0 for a page loaded with the list off. The catalogue's picture of the panel with nothing turned shows the line on Android (2 pictures drawn again, and looked at).

**Broken on purpose** (2026-11-30; one of the 32, that an engine holding a list has a count said to be known, is what step 3 then built, and is no mutant now): 32 changes, 22 in the core and 10 in Android's panel; every one fails a test now. One did not at first: a web view given a new place each time something was counted of it passed, because in every test its own place came before any that was nobody's; the table's test now counts of a web view that has such places before it. Three checks were taken out before that for changing nothing a test could see: that a web view is one the core knows before anything is counted of it (what is counted of one it does not know is let go when the core next says which there are); that no web view at all, 0, has no place (what is counted there is nobody's); and that the panel's model shows only the answer to its last question (it asks again a second later).

### 5.3 Step 3, as built

**The adapter** (`WTWebKit`, `WebKitRefused.swift`). A script of the adapter's at each document's start, in every frame, in a world of its own that a page's scripts cannot see or speak in. It hears that an element's load failed, where the engine itself said so, and says what kind of thing was asked for and its address; and only an address of the web that the element itself names, no longer than 8,192 letters: what a page carries within itself is refused by no rule, and an element that names nothing asked for nothing. For each, the adapter asks the core's fast path whether Guard's rules refuse it, for the page the web view shows (a frame's things are the page's). As a page commits, the adapter asks about the page's own document. Nothing of it is sent as a message, logged or kept: the addresses go to the question and no further.

**The core client** (`WTCoreClient`): the fast path's question, `guardRefuses`, over `wt_guard_check`, which no Apple shell called before. **The core** (`wt-app`): the answer is known on any engine.

**The panel** (`WTUI`). As on Android: the window's model asks when the panel opens and every second while it is open, and forgets what it was told when the panel is shut; the panel says the count under the sentence that says Guard is on, and none under one that says it is off. **While Guard is on the line has its place whether a count is known yet or not** (since 2026-12-01, on every system): the count comes a moment after the panel, or after Guard is turned on again, and a line that came then pushed the rows under it down while a press was on its way ([078](078-the-guard-mark-and-its-panel.md) §7).

**What the number is, there.** Counted: a page's pictures, scripts and style sheets; its films and sounds, when the engine fetches them (on a Mac as the page loads, on an iPhone when one is played); what its links ask for ahead, where the rule that refuses it names no kind. Not counted, though refused: frames, fonts, what a script fetches, a picture a script asks for and never puts in the page, a picture within a shadow tree. (What a style sheet names as a picture was not measured.) Each refused request that is heard of is one, as on Android: a thing asked for ahead and then used is two.

**What the tests hold.** The adapter's suite against real WebKit and the test site, with the core's part played by the test (`WebKitRefusedTests`, 7 on the Mac, 6 on the iPhone simulator): under a list that refuses everything the page of kinds fetches, the adapter asks about the page's own document first, as it commits, and then about the picture, the script and the style sheet, each once and with the page's address, and about nothing else; loaded again, about each again; with no list, about the document alone. A picture that is not there is asked about (the core says no of it); a failure a script made up is not, nor a picture never put in the page. A picture the page carries within itself, one that names nothing, and one in a shadow tree are not asked about; a link's ask ahead is, as a thing of no kind; an address of 8,192 letters is, and one a letter longer is not. What another site's frame was kept from fetching is asked about for the page that holds the frame, and the frame's own document begins nothing. On the Mac, in a window: a refused film is asked about, and a film's own part and a sound that are not there. Joined, the real core and real WebKit (`WebKitGuardCoreTests`, 2 more): of six kinds of thing refused on the page of kinds, the core says 3; 3 again when the page is loaded again, and not 6; 1 under rules that refuse the picture alone; 3 under rules that each name the kind they refuse; 0 under none. The fast path says yes of what the rules refuse, to whoever asks, and no of the same thing asked for as another kind, and counts each yes; the page's own document sets the count at nought; and on the Mac a refused film is counted. The model against a scripted core (`GuardRefusedModelTests`, 3): it asks of the tab in front and holds what the core says where that is known (nought is a count), and nothing where it is not; it forgets it when the panel is shut; it asks again and again while the panel is open, and no more once it is shut; and the panel says a count only under a sentence that says Guard is on. Each app's own test (`GuardListsTests`, the same 1, on the Mac and on the iPhone simulator): the panel says "Refused on this page: 0" with no list, 1 with the suite's list (the picture), and 0 for the page loaded with the list off. Through the C ABI (`wt-ffi`, the same count): what a shell with a list asks about is counted, and its question about the page's own document begins again. The catalogue's picture of the panel with nothing turned shows the line (4 pictures drawn again, on the Mac and the iPhone, and looked at).

**Broken on purpose** (2026-11-30, on the Mac): 45 changes, and every one fails a test. 25 in the adapter (what the script hears and passes over, what kind it says a thing is, which frames it is in, which page a thing is asked about for, the page's own document as it commits); 9 in the core client's question, against the real core (each kind as the fast path has it, which is the page and which the thing, which web view, and the answer itself); 8 in the panel's model; and 3 in the panel as it is drawn, against the Mac's own test (it never asks; it is not handed the count; it says a bare number). Two were not run, for they would not end: the model's loop with nothing to wait for between its questions, and the loop that does not look whether its task is over. Three of the 45 gave no answer at first: one was written so that it did not compile, and two, under which nothing is heard at all, ran out of time, each wait for a thing that never comes being a minute; put right and run against one test, each fails it.

What the mutants and the probes changed before that: the script asked about a picture that names nothing as if the page's own address had been asked for, and about a broken picture the page carries within itself, by all of itself; it now says only of an address of the web that the element itself names. The checks the adapter made a second time on what its own script says (that an address is not empty, and not too long) were taken out, changing nothing a test could see: the script's are the ones that are held. And the loop that asks while the panel is open was in the panel as it is drawn, where no test of the model's reached it; it is the model's now.

## 6. Decisions

**D2 is decided, by the owner. The rest are recommendations.** The first column is the recommendation, or what was chosen.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The count is of requests refused for the page a tab shows, since its own document was asked for; in the panel; asked, not pushed | It answers "did Guard do anything here", for the page in front, and costs nothing while nobody looks | A count pushed in the snapshot: live in the mark, and a message for every refused request |
| D2 | **Chosen by the owner, 2026-11-30:** the panel says the count on every system, in the same words, as the plain number. On Android it is exact; on WebKit it is of what can be heard of (§3.3, §5.3) and is lower than what was refused | Put to the owner with what WebKit can and cannot say (§5.1), and chosen knowing it: a number that shows Guard did something on this page is worth more than none, and one way of saying it is plainer than two | Not chosen: "at least N" on WebKit; no count on WebKit; no count on either system, so that they agree |
| D3 | The mark carries no number | It is drawn at every page; a number that climbs while a page loads draws the eye to itself (078 D2) | A number on the mark, as the plan has it |
| D4 | Nothing of what was refused is kept or shown but how many | The addresses are what a person visited | A list of what was refused, in the panel: useful to somebody mending a broken page, and a record of browsing |

## 7. Tests

With each step: §5.2 (the core and Android) and §5.3 (WebKit).

## 8. What is not verified

- **How far WebKit's number is from what was refused, on real pages.** It was measured on the test site's page of kinds, where it is 3 of 6, or 4 of 7 with the film. No public list is in the app and no test loads another's site, so what the number is on a page of the web, beside Android's for the same page, is not known.
- **A film on an iPhone.** An iPhone fetches a film when it is played; the suite plays none, and the test of films is the Mac's.
- **What a style sheet names as a picture, and whatever else a page can be kept from fetching that §5.1 does not name:** not measured. What is not heard of is not counted.
- **Whether WebKit's number can be too high.** It counts what failed to load and the core's rules refuse. The rules WebKit is given are made from the core's (076), and some of the core's cannot be put to WebKit: a thing such a rule names, which WebKit therefore fetched, and which then failed by itself, would be counted. And what a page's process says is taken as it comes: a page cannot speak in the adapter's world, and a process that had been broken into could make the number wrong, and can do no more with it. Neither was seen; neither is excluded.
- **A failure said late by the page before,** as another process takes the web view over for a page of another site, would be counted for the page after. Not seen, not excluded.
- **A phone.** The emulator is what there is.
- **A page the WebView shows again from its memory with nothing asked:** the pages measured asked for their document again (§5.1). One that did not would keep the count it had.
- **More than 256 web views alive at once:** not counted for past the 256th, and not tried in the app (a tab out of sight sleeps and gives its web view up).

## 9. Done checklist

- [x] The owner's word on D2 (2026-11-30): the plain number on WebKit.
- [ ] The owner's word on the rest of §6: D1, D3 (the plan has the mark show a number), D4.
- [x] Measured first (step 0): §5.1.
- [x] The core (step 1): contract 1.71.
- [x] Android (step 2): on the JVM and on an emulator.
- [x] WebKit, as chosen (step 3): contract 1.72; on the Mac and the iPhone simulator.
- [x] The gate over the core and Android: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1027, and the strings tool's 24), `unit` (548 on the Mac), `build`, the Mac's UI suite (83), `ios` (529 on the iPhone simulator), the iPhone's UI suite (72), `android` (636 and 43 on the JVM) and `android-device` (266 on the emulator).
- [x] The gate over WebKit's half: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1027, and the strings tool's 24), `unit` (560 on the Mac), `build`, the Mac's UI suite (83), `ios` (540 on the iPhone simulator), the iPhone's UI suite (72), `android` (636 and 43 on the JVM) and `android-device` (266 on the emulator).
