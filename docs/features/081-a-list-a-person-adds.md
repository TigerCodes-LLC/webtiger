# 081 — A list a person adds (W4)

| | |
|---|---|
| **Status** | **Built: measured first (step 0, §5.1); the core (step 1, §5.2); both shells' fetching (step 2, §5.3); WebKit's list in parts (step 3, §5.4); and the page of lists in both shells (step 4, §5.5).** The core keeps the lists a person adds, asks its shell to fetch each, puts together what arrives, and makes Guard's rules of the lists that are on and of a person's own. Each shell's engine adapter fetches what the core asks for, as nobody. A shell with WebKit is handed the rules as lists in parts, each within what a message carries and WebKit takes, and puts them on its web views together. A person adds a list by its address on a page of Guard's, turns it off, has it fetched again, and takes it away; the page says what the core says of each. In each app a list added on that page is fetched from the test's own site and holds a page: on the Mac, on the iPhone simulator, and on an Android emulator. Guard has no lists of WebTiger's choosing: which public lists it ships, and on what terms, is the owner's to say first ([064](064-guards-request-engine.md) D6), and has not been said. **Nothing here has fetched anything from anywhere but a test's own site.** The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "lists and the daily bundle". 000 §5.8: "The user can add lists and write rules" |
| **Contract** | **1.68 and 1.69** (§4): the lists a person has, asked for, added, turned, taken away and fetched again; a host request by which a shell fetches a list for the core, and the request by which it says what came (1.68); and Guard's list for WebKit in parts (1.69) |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, which takes rules as text from as many lists as there are. [066](066-a-persons-own-rules.md): a person's rules, kept and in force the moment they are set. [076](076-guard-on-webkit.md): the list WebKit holds, and its D4, "one list, for now". [079](079-the-page-of-your-rules.md): the counts a person is shown. [080](080-what-a-rule-hides.md): rules that hide, and its §2: a list's rules for every site are not to be sent to a page whole |
| **Last updated** | 2026-11-30 |

## 1. User story

In my other browser I use a filter list: its makers keep it, and it changes every day. I want to give WebTiger its address once, and have Guard refuse and hide by it from then on, kept fresh without my doing anything. I chose the list; WebTiger did not choose it for me.

## 2. What is in it, and what is not

**In:**

- **A list is added by its address.** WebTiger fetches it, keeps its text, and makes it part of Guard's rules with a person's own.
- **Kept fresh:** fetched again no more than once a day while the app runs, and when a person says "Update now". What has not changed is not sent again (the web's own way of asking "only if it has changed").
- **Fetched as nobody** (§3.2): no cookie, no login, nothing that says who asks, and nothing kept of the answer but the list.
- **Each list can be turned off,** and taken away.
- **What Guard says of each:** its name (the list's own, from its first lines), how many of its lines are rules in force on this device's engine, how many it cannot use, when it was last fetched, and why not where it could not be.
- **On both engines.** For WebKit the list it holds comes in parts (§3.4): a list of the public lists' size is more than one message of the contract carries, and nearer WebKit's own ceiling.

**Not in, each with where it goes:**

- **Lists WebTiger ships,** and the daily bundle they come in: the owner's word first (064 D6). When it is said, a shipped list is a list here that a person did not have to add.
- **A list's rules that hide, for every site, on Android** (§3.3): they waited for hiding "by what a page has in it", which is its own feature, and are in force since it was built ([082](082-hidden-by-what-a-page-has.md)). On WebKit they were in force from the first.
- **Rules that do more than refuse or hide** (scripts, stand-ins, addresses rewritten): not taken from a list, as not from a person's rules (064 §2, 080 §2).
- **A list given as a file,** or pasted: a person's own rules are for that (079).
- **Sharing lists between a person's devices:** sync (W9).
- **Windows:** not started.

## 3. The rule

### 3.1 What a list is

**Text, in the lists' syntax,** at an address. Only its rules are taken: a list says nothing else to WebTiger. What a list calls itself (`! Title:`) is its name; with none, its address's host is.

**A list is somebody else's words, taken on a person's say-so.** It can refuse a request and hide a part of a page, and its exceptions can let by what another list refuses. It cannot run anything, change an address, or put anything in a page but a selector to hide (080 D5). A list that is too long, or is no text, is not taken.

**A person's own rules are theirs still,** and stand with the lists as one set: an exception a person writes lets by what a list refuses.

**Guard's switches** (067) are over all of it alike.

### 3.2 Fetching

**The shell fetches; the core says what, and keeps it.** The core does no networking: what it needs of the world it asks its shell for. It asks the shell for an address, with what the last answer said of itself (so that an unchanged list is not sent again), and the most it will take.

**As nobody,** as a page's icon is fetched on Apple's systems ([046](046-a-sites-icon.md)): no cookie sent or kept, no login, no word of what page or app asks beyond what any fetch says; redirects followed only while they stay secure. The list's host learns that this address asked for this list, at this time. That is said to the person where they add a list.

**Secure addresses only.** A list fetched in the clear can be changed on its way, by whoever carries it, into one that hides what a page says. (In fake mode a list is fetched from this device only, in the clear, so that a suite's lists come from the suite's own site and from nowhere else.)

**When.** A list is fetched when it is added; again when a day has gone by since it was last tried, while the app runs, a little after the app starts and not before its window is up; and when a person says so. Not more often, whatever a list says of itself.

**A fetch that fails changes nothing:** the list as it was last fetched stays in force, and the page of lists says why with a word for the code (not reached, not found, too long, not text). A list that was never fetched is on the page, and has no rules.

**In force when it has arrived:** from the next request, and the next load, as a person's rules are (066 D3).

### 3.3 Rules that hide, from a list

A person's own rules that hide are few, and all of them are answered for a page (080). A public list has tens of thousands, most of them for every site.

- **On WebKit** they go into the list WebKit holds, as a person's do: it is made for that.
- **On Android** a document asks what is hidden as it starts, and is given selectors to put in a sheet one by one (080 §3.2). A list's rules **for named sites** are few for any one page, and are answered. Its rules **for every site** would be tens of thousands of selectors in every document, of which a page has a handful: they are not answered, and are counted among the lines Guard cannot use there. They wait for the blocker's own way with them, which is to be asked about the classes and ids a page turns out to have.

*As measured (§5.1):* fifteen thousand selectors add about ten milliseconds to a document on this Mac's emulator, in the page and again in each frame, and a phone is several times slower. That is not little, at the start of every document. So it stands: on Android a list's rules for every site wait.

**Two things of 080's that a list outgrows,** to be put right as the core is built:

- **The bound on the sites WebKit's list names** (080 D9: a hundred thousand) counts every site a rule that hides names. It was set against what exceptions multiply, with a person's rules in mind, which cannot name so many themselves. A public list's rules for named sites name about as many by themselves, and would be left out for nothing. The bound is to count what multiplies (the sites a rule for every site is "not for"), which is what it was for.
- **What is hidden in a page is found by going through every rule that hides** (080 §3.4): a part of a millisecond for a person's rules, and too long for tens of thousands, at every document's start. Rules for named sites are to be found by the page's site.

### 3.4 WebKit's list, in parts

One list of everything is too much twice over: the contract carries four megabytes a message, and a public list as WebKit reads it is more; and WebKit takes no more than 150,000 rules in a list.

**So Guard's rules reach WebKit as several lists,** each within both limits, all on a web view together or none. WebKit lets a rule of one list undo only rules of the same list. So **each part carries every exception,** and the rule for a page's own document (076), after its share of the rules that refuse; and rules that hide go after those (080 §3.3).

**How the list is cut:**

- **The rules that refuse are shared out,** so many to a part, in the order they have. Each part that has any of them has **every exception** after its share, then its share of the rules that hold whatever an exception says (076), then **the rule for a page's own document.** Rules that hide follow, shared out likewise, and may fill parts of their own: an exception to one of them is already said in the rule itself (080).
- **A part ends where the next rule would take it past either limit:** a hundred thousand rules, which is well under WebKit's ceiling; or three megabytes as WebKit reads them, which is under what a message carries. The exceptions count against every part they are in.
- **Where the exceptions leave no room** (they alone are a part's worth), the rules for requests cannot be said in parts without leaving an exception out, which would refuse what nobody wrote a rule against: none of them is said, all are counted as left out, and what hides is said still. No list people use is near it.
- **A rule that hides which is longer than a part by itself** (one with tens of thousands of sites in it) is left out, alone, and counted.
- **Each part has a name made of what is in it,** as the one list has always had: a shell that has compiled a part of that name has it, and compiles only the parts that changed. Rules that fit in one part are the one list as it always was, by the same name.
- **All or none.** The parts are handed over one after another; a shell puts them on its web views together when the last has compiled, in the old ones' place at a stroke, and lets go of the parts that are nobody's any more then, and not before. If one will not compile, none is in force: Guard is off there, as when the one list would not compile; the part is answered with the code, and so is the last.

*As measured (§5.1):* several lists on a web view each refuse what they name, in whatever order they were put on; a rule that undoes reaches no rule of another list, and with the exception in each part it holds for each; a page's own document is let by only by a list that says so itself; and what one list hides, another's rules do not undo. WebKit's ceiling is 150,000 rules to a list, to the rule. A hundred thousand made-up rules for requests are 12.7 MB as WebKit reads them: four parts or more, by the size of a message alone.

### 3.5 The page of lists

**Reached** from Guard's panel, behind "More", by "Filter Lists…" beside "Your Rules…"; and from the command bar as "Filter Lists", which needs no page to be open. It is a page of its own in the panel's sheet, as the page of a person's rules is (079): "Done" comes back to the panel where it was opened from there.

**What is on it,** from the top:

- What a list is, in a sentence, and the one thing adding one tells anybody (D9): its host sees this device ask for it, once a day.
- **A field for an address, and "Add".** The field is told to correct and complete nothing: an address is not prose. What the core will not take is said under it in the code's words (no address; not secure; already here; no room), and what was typed stays. Taken, the field is emptied and the list is in the lists below, being fetched.
- **The lists,** in the order they were added. Of each: its name; its address; a switch, on or off; and what the core says of it: that it is being fetched; or why it could not be; while it is on, how many of its lines are rules in force here, and how many are lines Guard cannot use here, when there are any (in the words of the page of rules; the core counts a list by itself, on or off, and of one that is off the page says no count, for nothing of it is in force); and when it last arrived, or that it never has. And "Remove", which takes it away at once: a list is an address, and adding it again is typing it again.
- **"Update Now"**, where there is a list that is on: every such list is asked for again.
- **"Done".**

**The shell decides nothing.** Each press is a request; when it is answered the lists are asked for again, and the page shows what the core says. While any list is being fetched the page asks again every half second, and stops when none is (§4: there is no topic for lists). An answer to a question that is not the last one asked is out of date, and is not shown.

**The same on a phone:** the page scrolls; a list's name and its switch share a line, and everything else of it is under them, so that nothing is crowded at a phone's width.

## 4. The contract

**As built.**

- **`QueryGuardLists` → `GuardLists`:** the lists in the order they were added. Of each: its id, its address (not for a log), its name (what it calls itself in its first sixty lines, cut at 120 letters; its address's host until then), whether it is on, its two counts on the shell's engine (079) counted of the list by itself, when its text last arrived, the code of what went wrong at the last try, and whether it is being fetched now. (Designed as a topic a shell subscribes to. There is one topic, a window, and every other page asks: a page of lists asks again while one of them is being fetched.)
- **`AddGuardList { address }` → `GuardListAdded { id }`:** kept, on, and asked for at once. Refused: `guard.list_address` (no address of the web), `guard.list_not_secure` (not `https`, and not this device's), `guard.list_exists`, `guard.lists_full` (past twenty). In fake mode a list is this device's and no other's: `guard.list_not_this_device`.
- **`RemoveGuardList { id }`, `SetGuardListOn { id, on }`:** in force when answered, as a person's rules are (066): whoever holds the blocker has been told, and the answer waits for a shell whose engine reads a list to say it is in place (076). `guard.list_unknown`.
- **`RefreshGuardLists { id }`:** asked for now, whenever it was last; with no id, every list that is on. Answered at once.
- **A host request, `Fetch { fetch_id, url, etag, last_modified, most_bytes }`:** the shell fetches as nobody (§3.2), and answers at once that it has begun, or with a code that it cannot.
- **`Fetched { fetch_id, … }`,** shell to core, as it comes: **a part** of the body, in order, none longer than a message may be; then **its end,** with what the answer said of itself; or **not changed;** or **failed,** by a code (`fetch.unreachable`, `fetch.status`, `fetch.too_long`, `fetch.not_secure`). The core puts the parts together and takes nothing that was cut short: more than sixteen megabytes, and what is no text, is no list. What a list is then said to have failed by: `guard.list_unreachable`, `guard.list_not_found`, `guard.list_too_long`, `guard.list_not_text`, `guard.list_not_secure`, `guard.list_failed`. Nothing is waited for: each is acted on as it arrives, and a fetch that has not ended in five minutes is given up at the next look.
- **1.69: `GuardRuleList`** (1.63) says which part of how many it is (`part`, `parts`, from 1; 0 of 0 where there is no list). The core hands the parts over one after another, all sent before any is answered, and the request that changed the rules is answered when the shell has answered about every one. A shell compiles each, and puts them on a web view together. A core that says nothing of parts hands over one list, as before.
- **1.69: `FakeOptions.guard_rules_a_part`:** the most rules a part has, for a suite that must see a list in several parts with a handful of rules of its own. Heeded in fake mode alone.

## 5. In what order

0. **Measured first:** how long the blocker takes to be made of 100,000 rules, and of a list's worth that hide (it is made at every start, and whenever a list arrives, on the core's own thread as things are); what is hidden in a page, asked of so many; what selectors by the ten thousand cost an Android document (§3.3); and WebKit with a list in parts (§3.4), with how long it takes over lists of that size and where its ceiling is. With made-up rules of the public lists' shapes: no public list is fetched or checked in.
1. **The core:** lists kept in the store, with their text; Guard made of them and of a person's rules; the counts of each; the requests that add, remove and turn; the topic; and the fetch as the core's side has it, with the test's shell answering in the engine's place (when the core asks, what arrives in parts, what a failure leaves).
2. **The shells' fetching:** the host request in both shells, against the test's own site.
3. **WebKit's list in parts.**
4. **The page of lists,** in both shells: reached from Guard's panel beside "Your Rules…", and from the command bar.
5. **The gate.**

### 5.1 Step 0, as measured (2026-11-29)

With made-up rules of the public lists' shapes, made by the tests themselves. No public list was fetched, and none is checked in. On this Mac; times are of one machine, and say how much of a matter each thing is, not what a phone will take.

**The core** (a release build; a probe run by hand, and not kept):

| Rules | The blocker made | What is hidden in a page | The list for WebKit |
|---|---|---|---|
| 100,000 for requests | 22 ms | nothing | made in 127 ms; 12.7 MB; 100,001 rules |
| 48,000 that hide (15,000 for every site, 30,000 for named sites, 3,000 exceptions) | 21 ms | 15,003 selectors, 279 KB, found in 1.4 ms | made in 63 ms; 6.6 MB; 45,000 rules |
| Both | 43 ms | the same | made in 187 ms; 19.3 MB; 145,001 rules |
| A small list (15,300 lines) | 4 ms | 2,000 selectors, 36 KB, in 0.16 ms | made in 19 ms; 2.0 MB |

A decision about a request is 0.8 µs among 100,000 rules, as 064 measured. What follows from it: the blocker can be made on the core's own thread when a list arrives (tens of milliseconds here), though a phone's start is to be measured with a list in place; what is hidden in a page must not be found by going through every rule (1.4 ms here, at every document's start: §3.3); and the list for WebKit is several messages long.

**WebKit** (`WebKitListPartsTests`, 4, kept, on the Mac and on the iPhone simulator, which agree; and a probe of sizes run by hand):

- Each of several lists on a web view refuses what it names, in whatever order they were put on.
- A rule that undoes reaches no rule of another list, put on before or after. With the exception in each part, what it lets by is let by, and what the other part refuses is refused.
- A page's own document is let by only by a list that says so itself: the rule in another list lets nothing by.
- What one list hides is hidden whatever other lists say, the rule for a page's own document among them; two lists that each hide a thing hide both.
- **The ceiling is 150,000 rules to a list:** 150,000 compile, 150,001 do not, on both systems.
- **Compiling:** 100,001 rules (11.4 MB) in 0.26 s on the Mac and 0.82 s on the iPhone simulator; four parts of 30,000 in 0.45 s and 0.64 s. 50,000 rules that hide in under 0.1 s on both. The page of kinds loads under four such parts in 70 ms where it loads in 35 ms under none, on the Mac.

**The System WebView** (an emulator on this Mac; a probe run by hand, and not kept), a page's load to its title with so many selectors put in its sheet one by one, the middle of five:

| Selectors | A page | A page with a frame of another site | The sheet alone, in a page that is open |
|---|---|---|---|
| 1,000 | 13 ms | 33 ms | made in 0.7 ms, laid out in 0.2 ms |
| 15,000 | 23 ms | 58 ms | 6.7 ms, 2.4 ms |
| 50,000 | 44 ms | 74 ms | 19.3 ms, 6.5 ms |

(With none the first loads of the run took 40 ms and 64 ms: they paid for the WebView's start, and are no measure of "none".) About ten milliseconds more a document for fifteen thousand, here; in each frame again.

### 5.2 Step 1, as it is built

**The store** (schema 19): a table of lists. Each is an address, never there twice; the text last fetched from it; what the list calls itself; whether it is on; what the last answer said of itself; when it last arrived and when it was last asked for; and the code of what went wrong at the last try. A list's text is kept apart from the rest of what is said of it: the lists are listed often, and their texts are read when the blocker is made. (`wt-store`, 4 tests: a list added once, on and with no text; what arrives kept in place of what there was, and a try that brings nothing keeping it; turned off and on, and taken away with its text; there when the store is opened again, and an older store gaining the table.)

**The blocker** (`wt-guard`): `Guard::of(lists, own)`, one set of rules for requests. For what is hidden in a page, a person's own rules are all asked about; a list's rules for named sites are found by the page's site (by its host, and each name the host is under), and a list's rules for every site are not answered where each page is asked (D6). `RuleCount::of_a_list` counts a list's lines so: where each page is asked, its rules for every site are lines Guard cannot use. The two things of 080's that a list outgrows (§3.3) are put right: the bound counts what multiplies, and a rule for a named site is found by the site. A rule that hides is held in 117 bytes, where it was 101. (`tests/lists.rs`, 7: the lists and a person's rules one set for requests; a list's rules for named sites answered and those for every site not; found by the page's host and by each name it is under; said in the order written, each once, across lists and a person's rules; an exception over every rule that names the same thing, whoever's; a list's lines counted by what is in force on each kind of engine; and what is hidden found by the page's site among a list's tens of thousands, six thousand questions in a part of a second. 20 mutants over the new lines, 20 caught.)

**The models** (`wt-app`, `lists.rs`): the lists as the store keeps them, without their texts. A list's text is megabytes and is wanted only when the blocker is made: it is read from the store then, and not held. Whoever holds the blocker is told the texts of the lists that are on with a person's rules, each time any of it changes; the list an engine reads is made of the same. What a list counts is counted when somebody asks, and kept until its text changes.

- **When a list is asked for:** when it is added; when a day has gone by since it was last asked for (a try that failed is a try), looked for ten seconds after a shell's first request and every ten minutes after, while some list is on; when it is turned on and is due; and when a person says so. Never twice at once. A list that is off is not asked for.
- **What arrives:** parts are put together; at the end the text is kept in place of what there was, with what the answer said of itself, and is in force then if the list is on. A list that arrives while it is off is kept, and tells nobody.
- **What fails changes nothing but what the list says of itself.**
- **The core is not woken for lists it has none of:** with no list on there is no look.

(`wt-app`, `tests/guard_lists.rs`, 15, with the fake shell writing down what it was asked to fetch and the test saying what came: a list added, on, and asked for at once; what comes put together and in force when it has arrived, with a person's rules; counted for each kind of engine; unchanged, and each way of failing; too long, and no text; named by what it calls itself; arriving while off; turned and taken away; which addresses are a list's; asked for again a day later; one that is off not asked for while another is; an answer that waits for the shell's list; a fetch given up; nothing looked for with no list on; kept across a start. `wt-ffi`, `tests/core.rs`, 2, with the real blocker: a list in force when it has arrived, with a person's exceptions over it, what it hides for named sites answered and for every site not, counted, turned, in force after a start with nothing asked, and taken away; and a shell with WebKit handed the list's rules with a person's. 58 mutants over the new lines, 58 caught, four of them by tests added for them; two conditions that nothing could tell apart were taken out.)

### 5.3 Step 2, as built

**Each shell's engine adapter fetches,** as it already fetches other things for the core (a page's icon on Apple's systems, a download on Android): `WebKitLists.swift`, `ListFetch.kt`. It answers `Fetch` at once, the fetch begun, and sends the core what comes of it as it comes, in order.

- **As nobody.** A session of its own for each fetch on Apple's systems, which keeps nothing and is given nothing to send; on Android a connection that is not the WebView's and has none of a login set's cookies. No cookie is sent, and one an answer sets is not kept; no login is offered; nothing is cached; nothing is said of where the fetch came from. It says it is WebTiger's (`User-Agent: WebTiger`) and nothing of the device (D10): what each system would say by itself names the device's model and its system's build.
- **Only where it may ask:** a secure address, or this device's; never an address that names somebody. A server that sends the fetch on is followed only to such an address (by hand, on Android, five times at most); otherwise the fetch ends there, and says so (`fetch.not_secure`). The fetch itself refuses an address it may not ask, whoever calls it, as well as the engine in front of it.
- **Only what has changed:** with what the core names of the last answer (`If-None-Match`, `If-Modified-Since`); "not modified" is said as that.
- **No more than the core said:** past it the fetch ends (`fetch.too_long`), with no end said. In parts of half a megabyte.
- **Where an engine may fetch from is the app's to say,** as for icons: never, unless it is made otherwise; this device only, in fake mode; the web, for the app started for real.

**Tests.** Every fetch in them is of the test's own site, in the test's own process; no mutant that would let a fetch leave the device was run.

- **Apple** (`WebKitListFetchTests`, 6, on the Mac and on the iPhone simulator): a list arrives in parts and ends with what the answer said of itself; the fetch is made as nobody and asks only for what has changed; what has not changed and what fails is said once and last; a server is followed only where the fetch may ask, and the fetch asks nothing of an address it may not; the engine begins a fetch and sends the core what came in order; an engine not let fetch begins none. `WebKitListCoreTests`, 2, the real core with the adapter as its host: a list that is added is fetched from the site, says what it is, and is what real WebKit holds a page against, turned off and on, until it is taken away; and what a fetch fails by is what the list says.
- **Android** (`ListFetchTest`, 5, on the JVM, over real connections to a server in the test's process): the same of the fetch itself, with the table of which addresses may be asked. `SystemWebViewListFetchTest`, 3, on an emulator, over the device's own connections: the engine fetches as nobody (no cookie, though a page of the same device was given one a moment before) and sends the core what came in order; what has not changed, what fails, and a server followed only where the fetch may ask; an engine not let fetch begins none. `AppGuardListsTest`, 1, the app with the real core and the real WebView: a list added through the core is fetched, says what it is, and is what a page is held against (its picture refused, what it hides on this site by name hidden, what it hides on every site not, D6), until it is taken away.
- **The test site** has a list of its own (`/lists/suite`), one that has not changed, one that has moved within the site, one that has moved away into the clear, and what is no text.
- **Mutants:** 40 over the two fetches, 15 of the Apple one run against its tests on the Mac and 25 of Android's against its tests on the JVM (those of which addresses may be asked, against the table of addresses alone). 39 are caught, one of them by never ending (a part that is never handed on), and three by tests added for them: a server that sends a few bytes at a time, a name that only ends like this device's, and what the fetch says it is. One cannot be told apart on the JVM: a number past 255 in an address of numbers, which Java's own reading of an address has refused before the check is reached.

### 5.4 Step 3, as built

**The core** (`wt-guard`, `RuleLists`): the rules cut into parts as §3.4 says, each no more than a hundred thousand rules and three megabytes. (`tests/rule_parts.rs`, 8: the corpus through the parts is answered as through the one list, a request refused when any part refuses it and each part by its own rules alone, with one rule of its own to a part, with two, with five, and by bytes; every part that refuses has every exception and the rule for a page's own document, in the order that is the rules' meaning, and between them the parts have every rule once; a part is no longer than a part may be, and is filled to the last rule and the last byte it may have; exceptions with nothing to except are a part, and what hides beside them is in parts of its own, each within the limit; rules that fit in a part are the one list as it always was; where the exceptions leave no room no rule for requests is said, and what hides is; a rule that hides and is longer than a part is left out alone; and thirty-five thousand made-up rules are parts each within what a message carries.)

**The models and the library** (`wt-app`, `wt-ffi`): every part is sent before any is answered, in order, each saying which it is of how many; the request that set the rules waits for them all. (`guard_lists.rs`, 1 more: two parts, a list's and a person's, each with the exception. `wt-ffi`, 2 more, with the real blocker: forty thousand made-up rules, which arrive in parts of half a megabyte and are more than four megabytes as WebKit reads them, reach a shell with WebKit through the library as parts each a message carries; and a suite's rules in parts of as few rules as it says, in fake mode alone.)

**The WebKit adapter** (`WebKitGuard.swift`): takes each part, has WebKit compile it or finds it compiled, and with the last puts them all on every web view in the old ones' place. (`WebKitGuardPartsTests`, 5, on the Mac and on the iPhone simulator, the core's part played by the test: the parts are in force together when the last has been taken, and not before; a new list takes the old one's place at a stroke, two parts for two, three for two, one for three, none; where WebKit will not take one part none is in force, and the last is answered with the code; a part compiled before is found again by its name, and parts that are nobody's are let go when the last has been taken; and where the core says Guard is off for a page no part is on its web view.)

**Joined** (the real core's own parts, held by real WebKit; `WebKitGuardCoreTests` and `WebKitHidingCoreTests`, 1 more each): rules handed over three to a part are held as one list, with their exception in each part; and what hides, in a part of its own, is hidden.

**Broken on purpose** (2026-11-30): 38 changes, each of one thing, to the cutting (20), the hand-over and the library's maker (9), and the adapter (9, on the Mac alone, none that could end a test's process); every one fails a test now. Two did not at first. A part ended one rule early passed: nothing said a part is filled; the tests say so now, to the rule and to the byte, and saying it found the reckoning of a part's length a byte too long, which is mended. And a condition in the cutting that could be taken out with nothing changed was a condition for nothing, but for one case nobody had tried (exceptions alone, and what hides beside them, where the two do not fit in a part): it is taken out, and the case has a test.

### 5.5 Step 4, as built

**The page** (`GuardLists.swift` and `GuardListsModel.swift`; `GuardLists.kt` and `GuardListsModel.kt`): as §3.5 says. It is reached from Guard's panel behind "More", by "Filter Lists…" under "Your Rules…", and from the command bar as "Filter Lists" (`guard.lists`). What the page says of a list, and in what order, is one function of the model's in each shell (`lines(of:)`, `listLines`), which the page draws a line at a time: a test says what is said, and no picture has to. A list's on and off is the system's own switch, the first in either app (D13). On Apple's systems the model asks again while a list is being fetched; on Android the page does, by the page's own clock, as its list of downloads does.

**Words** (040): the page's (its two names, what a list is, the field, the buttons, what is said of a list), and each code's: `error.guard.list_address`, `…list_not_secure`, `…list_exists`, `…lists_full` where an address is not taken; `…list_unreachable`, `…list_not_found`, `…list_too_long`, `…list_not_text`, `…list_failed` under a list; and `…list_not_added`, the shell's own, for an address that was neither taken nor refused. A code with no words of its own is said as "couldn't be added" or "couldn't be fetched", never as itself. A list's counts are said in the page of rules' words.

**What the tests hold, on Apple's systems.** The model against a scripted core (`GuardListsModelTests`, 11), and against a core whose answers the test holds back (`GuardListsModelHeldTests`, 4): the page holds the lists the core has, and asks no more where none is being fetched; while one is, it asks again until none is, with one wait and not two; a page that has gone asks nothing more, and is not told an answer that arrives after; an address is sent as it was typed, spaces and all, and the field is emptied when it is taken, unless something else has been typed since; an address the core refuses stays in the field, and the refusal is said by its code, whether the core threw or answered with the error; an answer that is neither is said as not added; a code's words are its own, or those given where no more is known; what is said of a list (ten cases of on, off, arrived, never, on its way, failed); a switch and "Remove" are said at once and then as the core says, two changes are followed by one question, and a core that will do neither is believed; "Update Now" asks for every list that is on, where there is one; what the core said before a list was taken away is not shown after; and the ways to the page. In the app (`GuardListsTests`, 2, on the Mac and on the iPhone simulator, in fake mode with the real core and real WebKit, the list the test's own site's): a list added by its address is on the page by its own name with three rules in force, was fetched once, and loads no page again; the same address again is said to be there already; the page's picture is not asked for from the next load; turned off, nothing of it is said to be in force and the picture is asked for; on again, "Update Now" asks the site once more; taken away, it is gone from the page and from the next load. And from the command bar with no page open: what is no address is said so, and nothing is fetched. Apple's audit is run over the page with no list, with one, and with an address refused.

**On Android.** The page drawn against a scripted core (`GuardListsTest`, 14): the same, with the page's switches, their names for a screen reader, the keyboard's own "Done", a failure with no words of its own, a list that never arrived, a page drawn before the core has answered, the page asking again by its clock until no list is on its way, and a page that is put away asking nothing more. The model with held answers (`GuardListsModelTest`, 7). On the emulator (`AppGuardListsTest`, 1, which asked the core itself until there was a page): a list added on the page is fetched over the device's connections as nobody, says two rules in force and one line Guard cannot use (D6), holds the page of kinds and the page with a box, is said to be there already when added again, holds nothing when turned off, and is gone when taken away; the system's accessibility checks are run over the page with none and with one.

**Pictures** (004): the page with no lists, with four (arrived, on its way, failed, off), and with an address refused, light and dark, on the Mac, the iPhone simulator and Android (6 on each); and Guard's panel behind "More" drawn again with its new button (4 on each). Each was looked at: at a phone's width a long name wraps beside its switch, and an address is whole on as many lines as it takes.

**What the audit found.** On the iPhone, Apple's audit faulted a list's address twice. Limited to two lines and cut in the middle, it "may be clipped" at larger sizes of text: it is shown whole now, which is also the only way all of it is said. Then, as a label "not human-readable": an address is what it is, and the audit is told so for this one text, as it is for a tab named by its site.

**Broken on purpose** (2026-11-30). The Apple model: 50 changes, every one failing a test. Six had to be written again (as first written they did not compile: a warning is an error here), and one could not fail: the line it took out did nothing, and is taken out. Android's model, page and ways to it: 69 changes, every one failing a JVM test now. Two did not at first. A refusal left standing while another address was on its way passed, because a scripted core answers at once and the refusal is set again when it does: a test with held answers says it now. And a page that said "No lists yet" before the core had answered passed, because no test drew the page before an answer: whether there are none to say is the model's to say now, in both shells, with a test of the model's in each and the page drawn so on Android.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A person adds lists by address; WebTiger ships none, until the owner says which | It is what the plan promises a person in any case, it needs nobody's licence but the person's own choice, and it is the machinery the shipped lists need | Wait for the owner's word, and build all of it then |
| D2 | Secure addresses only | A list changed on its way can hide what a page says | In the clear too, with a warning: for a list on a person's own network |
| D3 | The shell fetches, as nobody; the core asks and keeps | The core has no networking and needs none; each system's own fetching is what its users' settings (a proxy, a VPN) already govern; as icons are fetched | A fetcher in the core: one more library in it, and a second opinion of the system's network settings |
| D4 | Once a day at most, and "Update now"; what a list says of how long it lasts is not heeded | Simple, and kind to the lists' hosts; the public lists change daily | Each list's own `! Expires:`; hourly |
| D5 | A list is no longer than 16 MB of text, and there are no more than 20 | The largest public lists are a few megabytes; a limit keeps a wrong address (a film, an archive) from being kept | No limit |
| D6 | A list's rules that hide for every site are not in force on Android, and are counted so, until hiding by what a page has is built (*built: [082](082-hidden-by-what-a-page-has.md)*) | Tens of thousands of selectors in every document for a handful that match is the wrong way to do it; saying "not yet" is honest. (To be measured first: if it costs little, they are simply answered) | Answer them all. Or take none of a list's rules that hide, on either engine, so that the two agree |
| D7 | Rules only: nothing of a list runs, rewrites or replaces | A list is somebody else's words; what it can do is what a person can see undone by turning it off | Scripts from lists, in a world of their own: the rest of page fixes, and a decision of its own |
| D8 | A list's text is kept in the store, with the rest of what the core keeps | One place, one way of keeping it whole, and fake mode's store in memory covers it | Files beside the store: less to carry in the database, and two places to keep in step |
| D10 | The fetch says it is WebTiger's, and nothing of the device | A list's host is owed knowing what asks; what each system says by itself goes further, and names the device's model and its system's build to every list's host, every day | What the system says by itself. Or what a browser says, as a page's request would: it hides that a list is being fetched at all, and a host that wants to know what fetches its list is told a falsehood |
| D9 | The page says, where a list is added, that its host will see this device ask for it once a day | It is the one thing adding a list tells anybody | Say nothing: every browser fetches lists so |
| D11 | A part of WebKit's list is no more than a hundred thousand rules and three megabytes, and every part that refuses anything has every exception | A message of the contract carries four megabytes, and WebKit takes a hundred and fifty thousand rules; an exception reaches only its own list (§5.1) | Larger messages. Or one list, cut off at what fits |
| D12 | The page is called "Filter Lists", and is behind "More" in Guard's panel and in the command bar | It is what such lists are called by those who keep them; and a person who has none loses nothing by its being a step in | "Lists"; "Block Lists". A place in a settings window, when there is one |
| D13 | A list's on and off is a switch, the system's own: the first in either app. "Remove" takes a list away at once, and asks nothing | A switch is what each system gives for one thing that is on or off, and says so to a screen reader; a list is an address, and adding it again is typing it again | Two choices, "On" and "Off", as Guard's panel has for a Space. "Remove" that asks first, or can be undone |
| D14 | Of a list that is off the page says no count | The core counts a list by itself, on or off; "rules in force" under a list that is off would not be so | The count all the same, in other words ("3 rules, off") |
| D15 | A list's address is shown whole, on as many lines as it takes | Where it is fetched from is the one thing a person can check a list by; and Apple's audit faults a text that may be cut | Its host alone; or cut in the middle |

## 7. Tests

With each step: §5.1 (what was measured), §5.2 (the core), §5.3 (the shells' fetching), §5.4 (the list in parts), §5.5 (the page). The counts of every suite, as the gate last ran them, are in [001](001-foundations.md).

## 8. What is not verified

- **A real list, from a real host.** Nothing has been fetched from anywhere but a test's own site, in the clear, on this device: not a secure address, with the system's judgement of its certificate; not through a proxy or a VPN; not a list of megabytes in many parts over a real connection (the JVM's test has parts of sixteen bytes; the device's has one part).
- **The page with a real list.** What it says was seen with the suite's list of three rules and with made-up lists in pictures: not a name a public list gives itself, not counts in the tens of thousands as the core says them of one, and not what the page does while megabytes of parts are compiled (a switch is said at once, and the core's answer waits for WebKit: how long, on a phone, is not known).
- **The page by ear, and by hand on a device.** Apple's audit and Android's accessibility checks pass over it; nobody has used it with VoiceOver or TalkBack, or on a phone.
- **An iPad.** The page's two UI tests were run by hand on an iPad's simulator (iPad Pro 11-inch, 2026-11-30; it is not in the gate). The page opens, from the panel and from the command bar; each test then stops at its first audit, which faults "potentially inaccessible text" and names no element. It is not this page's: the tests of Guard's panel and of the page of rules stop the same way there, at their first audit with a sheet up, and the audit of the window with no sheet passes. On an iPad a sheet does not cover the window, and the audit sees the text behind it, which a sheet rightly keeps from assistive services while it is up. So nothing past the page's opening was seen on an iPad; what the audit is to make of a sheet on a wide window is for when tablets are built for (W5).
- **A list of megabytes through the app.** The parts of a list of a public list's size are made by the real blocker and carried through the library (forty thousand made-up rules); WebKit compiled lists of that size in a probe (§5.1); the two were joined only with a handful of rules, three to a part. What compiling several megabytes of parts costs at the start of the app on a phone is not known.
- **A phone.** §5.1 is this Mac, its iPhone simulator and its Android emulator. What a phone takes to make the blocker at its start, to compile a part, and to put selectors in a sheet, is not known.
- **The public lists themselves.** No public list is fetched or checked in by anything here until the owner has said which, and on what terms: the measures of step 0 are of made-up rules of their shapes, and say what the machinery does, not what a public list does.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Measured first (step 0): §5.1; `WebKitListPartsTests`, 4, on the Mac and on the iPhone simulator.
- [x] The core (step 1): schema 19, `Guard::of`, contract 1.68; `wt-store`, `wt-guard`, `wt-app`, `wt-ffi`.
- [x] The shells' fetching (step 2): on the Mac, the iPhone simulator, the JVM and an Android emulator. The gate over steps 0 to 2: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (999, and the strings tool's 24), `unit` (525 on the Mac), `build`, the Mac's UI suite (81), `ios` (506 on the iPhone simulator), the iPhone's UI suite (70), `android` (607 and 42 on the JVM) and `android-device` (261 on the emulator).
- [x] WebKit's list in parts (step 3): contract 1.69; on the Mac and on the iPhone simulator.
- [x] The page of lists (step 4): on the Mac, the iPhone simulator, the JVM and an Android emulator.
- [x] The gate over steps 3 and 4: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (1010, and the strings tool's 24), `unit` (548 on the Mac), `build`, the Mac's UI suite (83), `ios` (529 on the iPhone simulator), the iPhone's UI suite (72), `android` (630 and 42 on the JVM) and `android-device` (261 on the emulator).
