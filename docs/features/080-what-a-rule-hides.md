# 080 — What a rule hides (W4)

| | |
|---|---|
| **Status** | **Built, in the core and on both engines; the gate has passed.** A line that hides part of a page (`##.box`, `news.example.com##.box`, `~news.example.com##.box`, and the exception `news.example.com#@#.box`) is a rule in force: the core reads it (§3.4), a shell with WebKit is handed it in the list WebKit holds, and on Android the adapter's script asks the core as each document starts (`wt_guard_hides`, 1.67) and hides what it is told. What is hidden is never drawn, from the page's first script on, in the page and in the frames within it; Guard off for a site shows the page as it was written. Each app's own test writes such a rule on the page of rules and sees the box gone from the page: on the Mac, on the iPhone simulator, and on an Android emulator. Before this, a rule that hides was kept as it was written and did nothing ([066](066-a-persons-own-rules.md) §2), and the page of a person's rules counted it among the lines Guard cannot use ([079](079-the-page-of-your-rules.md)). This is the first of the plan's "page fixes": hiding, and nothing else. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "page fixes". 000 §5.8: on WebKit "CSS rules in the lists", on Android "scripts at document start" |
| **Contract** | **1.67** (§4): `wt_guard_hides`, a function of the fast path's that answers, for a page, with what is hidden in it; and the list handed to a shell with WebKit says what is hidden as well as what is refused. No message is new |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, and its §2, "rules that hide or mend a page's content are not taken in". [066](066-a-persons-own-rules.md): a person's rules, in force the moment they are set. [067](067-guards-switches.md): the switches, and which page is under which. [076](076-guard-on-webkit.md): the list WebKit holds, made by the core, with rules its form cannot say left out and counted. [071](071-a-third-partys-storage-on-android.md): a question a frame's script asks the core as its document starts, on Android. [079](079-the-page-of-your-rules.md): the counts a person is shown |
| **Last updated** | 2026-11-29 |

## 1. User story

A site I read every day has a box in the middle of its page that I never want to see. It is part of the page: nothing is fetched for it that a rule could refuse. I know how the lists name such things. I want to write a line that names the box, save it, and not see the box again; on that site alone, or on every site.

## 2. What is in it, and what is not

**In:**

- **Rules that hide,** in a person's rules and a suite's, in the lists' syntax: `##.box` (on every site), `news.example.com##.box` (on a site, and any name under it), `~news.example.com##.box` (on every site but that), and the exception `news.example.com#@#.box`, which takes a site out of a rule for every site.
- **What is named** is a plain CSS selector: what a style sheet could say.
- **On both engines,** each its own way (§3.2), with what is hidden never shown first.
- **Under Guard's switches** (067): where Guard is off for a page, nothing is hidden in it.
- **The counts** (079): a line that hides is in force, and no longer among the lines Guard cannot use.
- **The page of rules says so** (D10): under its first example a second, `example.com##.banner hides what .banner names on example.com.`, and its last sentence ends "what you blocked or hid".

**Not in, each with where it goes:**

- **Rules that do more than hide:** ones that look at a page's text or shape (`:has-text`, `:upward`), that change a style or remove an element, and scripts put into a page (`+js`). They are the rest of "page fixes", need the lists' own library of scripts, and are counted as unused until then.
- **Names for a company's every country** (`shop.*##`): the library reads them for the blocker and not for WebKit's form; left out on both until both can have them.
- **The public lists.** The owner's word first (064 D6). Their tens of thousands of rules for every site are not sent to a page whole: the blocker's library answers them by the classes and ids a page has, and that is built with them.
- **Pointing at a thing to hide it:** a rule written for the person. Its own feature.
- **Windows:** not started.

## 3. The rule

### 3.1 What hides what

**A rule is for pages of a site,** by the address of the page a tab shows: its site, or any name under it. What the rule names is hidden in that page **and in the frames within it,** whoever's they are: a frame is part of the page a person is looking at. (So are request rules read: by the page that asks, 064.)

**Hidden** is not drawn and takes no room: `display: none`, said so that a page's own style does not undo it.

**An exception takes a site out** of a rule for every site, and is no rule itself: with no rule for it to take from, it does nothing anywhere. **It names its sites:** an exception for every site (`#@#.box`), and one that names a site it is not for (`~news.example.com#@#.box`), are not rules the blocker's library reads, and are counted among the lines Guard cannot use.

**A site is named as an address has it:** letters, digits and hyphens with dots between them, in capitals or small letters; a name that is not ASCII in its ASCII form (`xn--…`), which is how a page's address has it. A port, a path, a star, an address in numbers and colons: none is a site's name, and the line is one Guard cannot use.

**From the next load.** A rule that is saved hides from the next page that loads, as a request rule holds from the next request (066 D3): a page that is open is not reached into.

**Guard off for a page** (067): nothing is hidden there, and the page that is loaded again by a site's switch (078) is as it was written.

**A selector the core cannot vouch for is left out,** and counted as unused: one that a reader of CSS does not take for a selector, or that is one of the lists' own that is no CSS. What is put in a page is a selector and nothing more. The core is to be no looser than the engines: what it counts as in force must be something each engine takes (§3.3 has what WebKit takes), or the count a person is shown is wrong.

### 3.2 Each engine its own way

**WebKit** is given what is hidden with what is refused, in the list it holds (076): its form has a rule that hides what a selector names, for pages of the sites it is for. Nothing is asked as a page loads; a list is on a web view or off it by Guard's switch for the page, as now. What hides is written last in the list, after the rule that lets a page's own document by (076): before it, that rule undoes it for the page itself (§3.3).

**The System WebView** has no such list. The adapter puts a script in every frame as its document starts, before any of the page's own (as 071 does): it asks the core what is hidden in this page, and is answered before it goes on; it puts those selectors in a style sheet of the document's own, one at a time, so that one the WebView will not take is left out alone. Where the WebView cannot be given such a script, nothing is hidden, and the count cannot know.

- **The document says whose page it is in:** the origin of the top frame, which a frame's own document knows of every frame above it, and which is all the core needs to know whose site the page is. The adapter's own word for the page is of the page whose commit it has heard of; a document that starts may be the first of the next page, of which nothing has been heard yet, and would be answered for the page before.
- **Each selector is a rule by itself.** The sheet refuses one it does not take for a selector, alone; and it refuses what is more than one rule, so nothing but a selector can come of what is put in.
- **The name the question has in a page is taken out of it** before any script of the page's runs, as 071's is.
- **It is not a wall.** The sheet is the document's own, as a page's sheets are: a page whose own style says more loudly that a thing is to be drawn has it drawn, and a page's script can take the sheet away. WebKit's rule is the engine's own, above anything a page says. On Android, Guard hides what a page does not fight to show.

### 3.3 What WebKit does, measured

Measured on 2026-11-29, on the Mac and on the iPhone simulator, with lists of WebKit's own form in web views of a test's own, against the test site's page with a box in it (`/boxed`). The two systems said the same in all 74 lines.

- **What a rule names is hidden from the page's first script on:** never drawn. In the page; in a frame of another site within it; in a frame of the page's own site. What the rule does not name is drawn as it was.
- **A rule for some sites is for the page a tab shows.** `if-domain` and `unless-domain` are held against the top page's host, and so are `if-top-url` and `unless-top-url`: a rule for the page's site hides in another site's frame within that page, and a rule for the frame's own site hides nothing in that frame while it is in another site's page. As §3.1 has it (D2).
- **A selector WebKit will not take is left out alone.** A list with such a rule beside others compiles, and the others hold: those that hide, and those that refuse. (Alone, it leaves no list at all.) So one mistyped line does not take a person's rules with it; and how many of a list's rules WebKit really took is not something WebKit says.
- **What WebKit will not take:** what is no selector (a brace, markup, nothing at all, `div[`, two dots), a name of a kind of thing it does not know (`:nonsense`), what a style sheet would read as more than a selector (`@media`, a `;` and a declaration), and what the lists write that is no CSS (`:contains`, `:has-text`, `:upward`, `:matches-css`). **What it takes:** classes, ids, kinds, lists of them, the ways of combining them, attributes (with `i`), `:not`, `:has`, `:is`, `:where`, `:nth-child`, `:nth-of-type`, `:hover`, `:root`, `*`; and also a comment inside a selector, a name that is not ASCII, a part of an element (`::before`) and a name of WebKit's own (`:-webkit-any`).
- **A list taken off a web view** leaves the page that is open as it was drawn, and the next page loaded is as it was written; put on again, the same the other way. As for requests (076).
- **Many are no trouble:** five thousand such rules compile in about ten milliseconds, and one rule may name five thousand selectors.
- **The list's rule for a page's own document undoes a rule that hides which stands before it.** The list ends its rules for requests with one that says, of a page's own document, to ignore what came before (076: the page a person asked for is never refused). A rule that hides, put before that rule, hides nothing in the page itself and still hides in the frames within it; put after it, it hides in both. So what hides is written last (measured when the core's list was built, and held by a test of WebKit itself, on both systems).
- **WebKit takes every rule the core keeps.** The core's list of one rule of every kind it takes (`Fixtures/guard/hides.list.json`, made by the core from `hides.txt` beside it, and held fresh by the core's tests) compiles whole; and each of its rules compiles alone, which a rule WebKit leaves out does not (above). On both systems.

### 3.4 What the core takes

**Read by the blocker's library,** with its reader of CSS (D8). A line is a rule that hides when the library reads it as one whose selector is plain CSS: not a script for a page (`+js`), not a change of style or a removal (`:style(…)`, `:remove()`), not one of the lists' own ways of looking at a page (`:has-text`, `:upward`, and the rest).

**Handed on as the reader wrote it out,** not as it was typed: `div.box  >  p` is `div.box > p`, an attribute's value is in double quotes, a comment is gone. Two lines that say one selector differently are one selector, and it is said once.

**Every name after a colon is one the engines were seen to take.** The library's reader takes any name (`:nonsense`, `:-webkit-any`); WebKit leaves out a rule with a name it does not know (§3.3), and the count a person is shown must be of what holds (§3.1). So the core keeps a list of the names it takes: `:not`, `:has`, `:is`, `:where`; `:root`, `:empty`, and the kinds that say first, last, only and nth, of children and of a type; `:hover`, `:active`, `:focus` and its two kin; `:link`, `:visited`, `:any-link`, `:target`; `:checked`, `:disabled`, `:enabled`, `:required`, `:optional`, `:read-only`, `:read-write`, `:placeholder-shown`; `:lang`; and the parts `::before`, `::after`, `::first-line`, `::first-letter`, `::placeholder`, `::selection`, `::marker`. Each was given to WebKit in a rule, which took it. A name of one engine's own, and one nobody knows, makes the line one Guard cannot use. A colon in quotes, or said as itself (`\:`), is text.

**For WebKit's form,** which can say "for these sites" and "for every site but these" and never both in one rule:

- An exception is said by each rule it takes a site from: `##.box` with `news.example.com#@#.box` is one rule, for every site but that.
- A rule for some sites, with one of them taken away whole, is for the rest. With all of them taken away it is for none: no rule is written, and it is counted as kept, for it is said.
- A rule for some sites and not for others at once is left out, and counted: one that says so itself (`shop.example.com,~eu.shop.example.com##.box`), and one from which an exception takes a name under its site. Less is hidden than was written, and never more. Where each page is asked about (Android) such a rule holds as it was written; so the two engines' counts can differ, as they do for requests (076).

**A list's rules for every site say no more than a hundred thousand sites they are not for,** between them (D9). An exception is said in every rule it takes a site from, so a list can be far longer than the rules it was made of: twenty rules for one thing and nine thousand exceptions to it, which a person's rules have room for (066), are 180,000 sites, and thousands of each would be a list of gigabytes, made at every start of the app. A rule that would take the list past the bound is left out and counted; a smaller one after it is still taken. Only rules multiplied by exceptions reach it. (As first built, the bound counted every site a rule that hides names, the sites of rules for named sites among them. Those are never more than were written, and a public list writes about as many by itself: since [081](081-a-list-a-person-adds.md) they are not counted.)

**What it costs,** measured on this Mac on a release build (2026-11-29):

| | |
|---|---|
| A rule that hides, held | about 100 bytes (100,000 of them, each for a site of its own: 10 MB); 117 since [081](081-a-list-a-person-adds.md), with the place a rule for a named site is found by |
| A question (what is hidden in this page), with a hundred rules | 1.8 µs |
| A question, with a person's rules at their limit (256 KiB) in the shapes that cost most | 44 to 274 µs |
| The list of those, made | 5 to 13 ms; at most 2 MB |

Neither a question nor the list grows with the square of the rules, whatever a person wrote: the exceptions are kept by the selector they name, a selector is settled once in a question, and what is taken away from a selector's rules is read once for all of them. (The first writing of it did grow so: thousands of rules for one thing and thousands of exceptions cost each question tens of millions of comparisons. It was written again before anything was built on it, since Android is to ask as every document starts.)

## 4. The contract

**Built: 1.67.**

- **`wt_guard_hides(core, web_view_id, page_url, page_url_len, out, out_cap, out_len)`**, a function of the fast path's (as the cleaned link is, 074): for a web view and the address of the page it shows, the selectors that are hidden there, as UTF-8 text, a selector to a line, in the order the rules were written, each once. Their length is written to `*out_len`. They are written to `out` where it has room for all of them; with too little room nothing is written, and the length says how much room to ask again with.
- **Nothing is hidden** (a length of 0) where Guard is off for the page (067: by the web view's Space and login set and the page's site, exactly as `wt_guard_on` answers), in a page that is nobody's site, where no rule hides anything there, and on any error: a protection that fails must not break the page.
- **Lock-free,** as the rest of the fast path is: the rules and the switches are each swapped whole, so an answer is of one set of rules, never part of one and part of another.
- **`GuardRuleList`** (1.63) is as it was: the list's text has rules that hide after those that refuse, and `kept` and `left_out` count both.
- **`GuardRules`** (1.66) is as it was: `in_force` and `unused` count lines that hide as they count the others, on the shell's engine.
- **No new message.**

## 5. In what order

0. **Measured first, on WebKit,** before anything is built on it: that a rule of a list hides what its selector names, in a page and in a frame of another site within it, before it is ever drawn; what a list does with a selector WebKit will not take (whether the whole list is refused, which decides how careful the core must be); and that taking a list off a web view shows what was hidden, from the next load.
1. **The core:** the blocker's reading of rules that hide; the selectors for a page; the list's rules; the counts; the fast path's function. **Built.**
2. **The WebKit adapter and the Apple shell's test:** a page with a box; a rule written on the page of rules; loaded again, the box is not drawn. **Built:** the adapter needed no change (the list it compiles carries what hides), and the tests are new.
3. **Android's adapter and its test:** the same. **Built:** the script, its question, and the way to the core through JNI.
4. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | Hiding only, by a plain selector | It is the most of "page fixes" for the least: no script of anyone's runs in a page, and both engines can do it without one written by a list | All of it at once: scripts from the lists run in every page, which is a thing to decide with the lists |
| D2 | A rule is for pages of a site by the page's own address, frames within it included | It is what WebKit's lists mean, and what request rules mean; a person thinks of the page they are looking at | By each frame's own address, as some blockers read them: a rule for a site then hides nothing of that site where it is a frame in another's page, and WebKit cannot say it |
| D3 | Under Guard's switches, with everything else Guard does | "Site broken? Turn Guard off here" must put the page back as it was written | A switch of its own: with the kinds within a switch, and the lists |
| D4 | On Android the page waits for the answer as its document starts | What is hidden is never shown first. 071 asks the same way, and measured it | Hidden once the page has arrived: simpler, and the box flashes on every load |
| D5 | A selector the core cannot vouch for is left out, and counted | A page must be given a selector and nothing more; and the count a person is shown must be of what is in force. (Measured, §3.3: WebKit leaves out a selector it will not take and keeps the rest of the list, so nothing worse than a wrong count would come of passing everything on; and WebKit does not say what it left out) | Pass on whatever was written, and let each engine leave out what it will: simpler, and the page of rules says "in force" of lines that do nothing |
| D8 | The core reads selectors with the blocker's own reader of CSS, which is a part of the library that is not built in until asked for | It is the reader the blocker's makers use, built on the selector reader a browser engine has; writing another here would be a second opinion of what CSS is. It brings eighteen more crates into the core's lock file: a selector reader and a CSS tokeniser, both one browser engine's (MPL-2.0), and what they are built on. That is a decision (CLAUDE.md), recorded in `Core/Cargo.toml`; the check of licences, advisories and sources passes with them. (Without it the library takes any text after `##` for a selector: found when it was built) | A reader written here, of the plain selectors only: no new library, and narrower than what a person may write |
| D6 | An exception with no rule to take from does nothing | It is what the line says. (The blocker's library, converting for WebKit, makes of such a line a rule that hides everywhere else: not taken from it) | As the library has it |
| D7 | No limit on how many rules hide, beyond the rules' own length, for now | A person's rules are a few thousand lines at most (066 D5), and all of them fit in a page's style sheet | A limit now: for the lists, which are answered another way (§2) |
| D10 | The page of rules says a line can hide: a second example line, and "blocked or hid" in its last sentence | Nothing else in the app says that such a line is taken, and the page said only "refuses"; a person who does not know the lists' ways has an example of each kind to start from | Say nothing: the page is shorter, and hiding is for those who know. A page of help: with the lists |
| D9 | A list for WebKit says, in its rules for every site, at most a hundred thousand sites they are not for; a rule past that is left out, and counted. (As first built: at most so many sites named in all its rules that hide; changed in 081, §3.4) | WebKit's form says an exception in every rule it takes a site from, so rules multiplied by exceptions make a list far longer than what was written: gigabytes, at the worst a person's rules have room for, at every start (§3.4). Left out, a rule hides less than was written and never more, and the page of rules counts it. No rules as people write them come near it | No bound: simpler, and a pasted text can keep the app from starting. A bound on the rules themselves (so many lines that hide): refuses what Android can hold without trouble |

## 7. Tests

**The core's reading** (`wt-guard`, `tests/hiding.rs`, 18). Which pages a rule is for: its site and names under it, every site, every site but some; a site named in capitals, and one that is not ASCII in its ASCII form; a name as long as a host's can be and no longer. Each selector once, in the order written. A page that is nobody's site. What an exception takes out, and that alone it does nothing. A selector handed on as the reader wrote it out. What is not taken, some fifty lines: what does more than hide, what is no selector, names the engines do not know, sites that are no hosts, exceptions that name no site or a site they are not for; each hides nothing, makes no list, and is counted as unused on either engine. A colon that is text. The list: what hides after the rule for a page's own document; an exception said by the rule it takes a site from; a rule the form cannot say, left out and counted; the bound on the sites a list names, to the last site and one past it, with an exception written twice taking room once; and the list kept for WebKit (`Fixtures/guard`), which is the list the core makes. What a question costs: two hundred questions and the list, of a person's longest rules in three shapes that cost most, take a part of a second and not minutes.

**The counts** (`tests/rule_count.rs`, 7): a line that hides is in force on either engine where its form can say it; `tests/rule_list.rs`: two older tests, in which a line that hides was nothing, brought up to date.

**The C library** (`wt-ffi`, `tests/core.rs`, 5 new). What is hidden is answered by the rules and the nearest switch from the very next question: the site's, the Space's, everywhere's; a web view the core does not know; another site's page; other rules in their place; an exception; a page that is nobody's; no rules. In force after a start with nothing asked. Every failure says that nothing is hidden: an address that is not text, no core, a core that has stopped, nowhere to write. With too little room nothing is written, and the length says how much to ask with. Asked from eight threads while the rules change, every answer is one set of rules', whole. `tests/abi.rs`: the header declares the function. `tests/held.rs`: what a rule that hides is held in, and that a blocker that has gone leaves nothing of them. The count of a person's rules through the library (079) is brought up to date: a line that hides is in force.

**WebKit itself** (`WebKitHidingListTests`, 7, on the Mac and on the iPhone simulator): §3.3.

**Mutants:** 80 over the core's new lines as they now stand, each a part of them broken, run against these tests (the lines that were written again for what a question costs were broken again after it). 79 are caught, five of them by tests added for them: a site's name with a mark in it that is no letter, a selector settled by a rule for another site, a site said twice in one rule, an exception written twice, a rule for a site and not for that same site. The one not caught is the refusal that cannot be reached (§8).

**WebKit joined to the core** (`WebKitHidingCoreTests`, 3, on the Mac and on the iPhone simulator): the core as an app runs it, with the adapter as its host. A rule the core starts with hides the box in the page a tab shows, from the page's first script on; the site's switch shows it again in the one reload the switch brings, and hides it in one more; everywhere's switch holds from the next load. Rules that are set leave the page that is open as it was and hide from its next load: for this site, for another (nothing), for every site, with an exception, for every site but this, beside a rule that refuses a request, and lines Guard does not take (nothing). And a rule is for the page a tab shows in another site's frame within it, where a rule for the frame's own site hides nothing. Four mutants of the core, each built into the Mac's library, were each caught here: what hides left out of the list, put before the rule for a page's own document, "for" and "not for" exchanged, exceptions not said.

**The Apple app** (`GuardHidesTests`, 1, on the Mac and on the iPhone simulator; real core, real WebKit): with no rules the box is drawn; `##.box` typed on the page of rules and saved is "Rules in force: 1", with no line Guard cannot use; the page that is open still has its box; loaded again, the box is not there and the paragraph is; Guard off for the site, by one press, shows it in one load; and the way back hides it in one more. What is looked at is the page's own text as the system reads it out, which has what is drawn and not what is hidden; on the Mac the window's title, in which the page says how its box was drawn, too. `GuardRulesTests` and Android's `AppGuardRulesTest` used a line that hides as their example of one Guard cannot use: they use one that would put a script in a page.

**Android, with no WebView** (`HiddenPartsTest`, 5, on the JVM): the question is answered with what is said of the page; what is no page to ask about (nothing, or longer than an origin can be) is not asked about; a question that fails hides nothing; the engine asks the core about the page and the web view it was said to be in, and hides nothing with no core; and what the script must have in it. `NativeCoreTest` (1 new, through JNI against the real core): the selectors for a page's site by its origin alone, letters outside the Basic Multilingual Plane, a page that is nobody's, Guard's switch from the next question, more selectors than the first room holds, and a core that has stopped.

**Android's adapter** (`SystemWebViewHiddenPartsTest`, 5, on an emulator; the core's part played by the test). What the core says is hidden from the page's first script on, in the page, in another site's frame and in a frame of the page's own; each document says the page the tab shows, and the question's name is not in the page. A rule is for the page a tab shows and not for a frame's own site, and a frame within a frame is judged against the page, two frames up. A selector the WebView will not take is left out alone and the rest hold; what would be more than one rule is refused whole; selectors of several kinds are taken. A page that is open is not reached into, and the next load is asked again. Two thousand selectors are no trouble, and a blank page asks nothing.

**The Android app** (`AppGuardHidesTest`, 1, on an emulator; real core, real WebView): as the Apple app's, read by the page's title.

**Mutants of Android's lines:** 18, nine run against the JVM's tests (the client's asking again with more room, the JNI glue's writing and its length, the question's refusals, whom the engine asks) and nine against the emulator's (the script not put in, the page itself or its frames asking nothing, a frame saying its own origin or the frame above it, every selector in one rule, the sheet not the document's, the question's name left in the page, a blank page asking). All 18 are caught, one by a test added for it: a frame within a frame.

**The pictures** of the page of rules were recorded again on all three systems (24) and looked at: the second example line wraps to two lines at a phone's width and pushes nothing off the page.

## 8. What is not verified

- **A real phone, of either kind.** The iPhone simulator and an Android emulator are what ran.
- **WebKit on a phone, and older WebKits.** What was measured is this Mac's WebKit and the simulator's, of one version each.
- **Whether the reader of CSS and WebKit agree on every selector.** Held for one rule of every kind the core takes (the fixture), not for every selector a person may write. The names after a colon are held to a list for that reason; what stands between them (the ways of combining, attributes, one `:not` inside another) is the reader's word.
- **What the System WebView takes** of the names on that list: a handful of kinds were given to the emulator's WebView, which took them; the whole list was not. A selector it will not take is left out alone, and the count a person is shown would then be wrong for that line.
- **That what hides is said loudly enough, on Android.** The script's text is held to say `!important`; no page of the suite has a style of its own for its box that a quieter rule would lose to. And a page that fights (§3.2) is not held back at all.
- **A top page in a sandbox of its own** (one whose origin is nobody's) asks nothing on Android, and has nothing hidden. Not tried.
- **How often a frame asks** on Android: its page and each frame ask once each; whether the empty document a frame begins as asks too was not counted, and the test allows it.
- **The times of §3.4** were measured once, by hand, on this Mac. The test that runs every time holds a wide bound (thirty seconds, for what takes about a second on a debug build): it holds against the square, not against a slowing by half. What a question costs through JNI, on a phone, as a document starts, was not measured: 071 measured its own question that way on the emulator.
- **What the reader of CSS adds to the app's size.** 064 measured what the blocker added to the released Mac app (3.0 MB); with its reader of CSS built in, that was not measured again.
- **One refusal in the core cannot be reached today.** An exception that names a site it is not for is refused by the library before the core sees it; the core's own refusal is for the day the library reads such a line, and the tests hold what the line does either way.
- **VoiceOver and TalkBack, by ear,** on a page with something hidden.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Measured on WebKit (step 0): §3.3; `WebKitHidingListTests`, 5 then and 7 now, on the Mac and on the iPhone simulator.
- [x] The core (step 1): 1.67; `wt-guard` and `wt-ffi`; WebKit takes what the core keeps, on both systems.
- [x] The WebKit adapter and the Apple shell's test (step 2): on the Mac and on the iPhone simulator.
- [x] Android's adapter and its test (step 3): on the JVM and on an emulator.
- [x] The gate: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-29: `lint`, `core` (971, and the strings tool's 24), `unit` (513 on the Mac), `build`, the Mac's UI suite (81), `ios` (494 on the iPhone simulator), the iPhone's UI suite (70), `android` (602 and 42 on the JVM) and `android-device` (257 on the emulator).
