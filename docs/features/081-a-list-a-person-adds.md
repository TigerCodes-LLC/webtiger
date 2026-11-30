# 081 — A list a person adds (W4)

| | |
|---|---|
| **Status** | **Designed; measured first (step 0, §5.1); the core built (step 1, §5.2); and both shells fetch (step 2, §5.3). There is no page yet, and WebKit's list is still one message.** The core keeps the lists a person adds, asks its shell to fetch each, puts together what arrives, and makes Guard's rules of the lists that are on and of a person's own (contract 1.68). Each shell's engine adapter fetches what the core asks for, as nobody, and each app's own test has the real core hold a page against a list fetched from the test's site: on the Mac, on the iPhone simulator, and on an Android emulator. Until WebKit's list comes in parts (step 3), a list of a public list's size is more than one message carries to a shell with WebKit; and nothing in either app adds a list (step 4): a test asks the core, as the page will. Guard has no lists of WebTiger's choosing: which public lists it ships, and on what terms, is the owner's to say first ([064](064-guards-request-engine.md) D6), and has not been said. **Nothing here has fetched anything from anywhere but a test's own site.** The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "lists and the daily bundle". 000 §5.8: "The user can add lists and write rules" |
| **Contract** | **1.68** (§4): the lists a person has, asked for, added, turned, taken away and fetched again; a host request by which a shell fetches a list for the core, and the request by which it says what came. Designed, not built: Guard's list for WebKit in parts |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, which takes rules as text from as many lists as there are. [066](066-a-persons-own-rules.md): a person's rules, kept and in force the moment they are set. [076](076-guard-on-webkit.md): the list WebKit holds, and its D4, "one list, for now". [079](079-the-page-of-your-rules.md): the counts a person is shown. [080](080-what-a-rule-hides.md): rules that hide, and its §2: a list's rules for every site are not to be sent to a page whole |
| **Last updated** | 2026-11-29 |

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
- **A list's rules that hide, for every site, on Android** (§3.3): they wait for hiding "by what a page has in it", which is its own feature. On WebKit they are in force.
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

**How the list is cut** (designed):

- **The rules that refuse are shared out,** so many to a part, in the order they have. Each part that has any of them has **every exception** after its share, then its share of the rules that hold whatever an exception says (076), then **the rule for a page's own document.** Rules that hide follow, shared out likewise, and may fill parts of their own: an exception to one of them is already said in the rule itself (080).
- **A part ends where the next rule would take it past either limit:** a hundred thousand rules, which is well under WebKit's ceiling; or three megabytes as WebKit reads them, which is under what a message carries. The exceptions count against every part they are in.
- **Where the exceptions leave no room** (they alone are a part's worth), the rules for requests cannot be said in parts without leaving an exception out, which would refuse what nobody wrote a rule against: none of them is said, all are counted as left out, and what hides is said still. No list people use is near it.
- **Each part has a name made of what is in it,** as the one list has now: a shell that has compiled a part of that name has it, and compiles only the parts that changed.
- **All or none.** The parts are handed over one after another; a shell puts them on its web views together when the last has compiled, in the old ones' place at a stroke. If one will not compile, none is in force: Guard is off there, as now when the one list will not compile.

*As measured (§5.1):* several lists on a web view each refuse what they name, in whatever order they were put on; a rule that undoes reaches no rule of another list, and with the exception in each part it holds for each; a page's own document is let by only by a list that says so itself; and what one list hides, another's rules do not undo. WebKit's ceiling is 150,000 rules to a list, to the rule. A hundred thousand made-up rules for requests are 12.7 MB as WebKit reads them: four parts or more, by the size of a message alone.

## 4. The contract

**1.68, as built;** the last item is designed.

- **`QueryGuardLists` → `GuardLists`:** the lists in the order they were added. Of each: its id, its address (not for a log), its name (what it calls itself in its first sixty lines, cut at 120 letters; its address's host until then), whether it is on, its two counts on the shell's engine (079) counted of the list by itself, when its text last arrived, the code of what went wrong at the last try, and whether it is being fetched now. (Designed as a topic a shell subscribes to. There is one topic, a window, and every other page asks: a page of lists asks again while one of them is being fetched.)
- **`AddGuardList { address }` → `GuardListAdded { id }`:** kept, on, and asked for at once. Refused: `guard.list_address` (no address of the web), `guard.list_not_secure` (not `https`, and not this device's), `guard.list_exists`, `guard.lists_full` (past twenty). In fake mode a list is this device's and no other's: `guard.list_not_this_device`.
- **`RemoveGuardList { id }`, `SetGuardListOn { id, on }`:** in force when answered, as a person's rules are (066): whoever holds the blocker has been told, and the answer waits for a shell whose engine reads a list to say it is in place (076). `guard.list_unknown`.
- **`RefreshGuardLists { id }`:** asked for now, whenever it was last; with no id, every list that is on. Answered at once.
- **A host request, `Fetch { fetch_id, url, etag, last_modified, most_bytes }`:** the shell fetches as nobody (§3.2), and answers at once that it has begun, or with a code that it cannot.
- **`Fetched { fetch_id, … }`,** shell to core, as it comes: **a part** of the body, in order, none longer than a message may be; then **its end,** with what the answer said of itself; or **not changed;** or **failed,** by a code (`fetch.unreachable`, `fetch.status`, `fetch.too_long`, `fetch.not_secure`). The core puts the parts together and takes nothing that was cut short: more than sixteen megabytes, and what is no text, is no list. What a list is then said to have failed by: `guard.list_unreachable`, `guard.list_not_found`, `guard.list_too_long`, `guard.list_not_text`, `guard.list_not_secure`, `guard.list_failed`. Nothing is waited for: each is acted on as it arrives, and a fetch that has not ended in five minutes is given up at the next look.
- **Designed: `GuardRuleList`** (1.63) says which part of how many it is. A shell compiles each, and puts them on a web view together.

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

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A person adds lists by address; WebTiger ships none, until the owner says which | It is what the plan promises a person in any case, it needs nobody's licence but the person's own choice, and it is the machinery the shipped lists need | Wait for the owner's word, and build all of it then |
| D2 | Secure addresses only | A list changed on its way can hide what a page says | In the clear too, with a warning: for a list on a person's own network |
| D3 | The shell fetches, as nobody; the core asks and keeps | The core has no networking and needs none; each system's own fetching is what its users' settings (a proxy, a VPN) already govern; as icons are fetched | A fetcher in the core: one more library in it, and a second opinion of the system's network settings |
| D4 | Once a day at most, and "Update now"; what a list says of how long it lasts is not heeded | Simple, and kind to the lists' hosts; the public lists change daily | Each list's own `! Expires:`; hourly |
| D5 | A list is no longer than 16 MB of text, and there are no more than 20 | The largest public lists are a few megabytes; a limit keeps a wrong address (a film, an archive) from being kept | No limit |
| D6 | A list's rules that hide for every site are not in force on Android, and are counted so, until hiding by what a page has is built | Tens of thousands of selectors in every document for a handful that match is the wrong way to do it; saying "not yet" is honest. (To be measured first: if it costs little, they are simply answered) | Answer them all. Or take none of a list's rules that hide, on either engine, so that the two agree |
| D7 | Rules only: nothing of a list runs, rewrites or replaces | A list is somebody else's words; what it can do is what a person can see undone by turning it off | Scripts from lists, in a world of their own: the rest of page fixes, and a decision of its own |
| D8 | A list's text is kept in the store, with the rest of what the core keeps | One place, one way of keeping it whole, and fake mode's store in memory covers it | Files beside the store: less to carry in the database, and two places to keep in step |
| D10 | The fetch says it is WebTiger's, and nothing of the device | A list's host is owed knowing what asks; what each system says by itself goes further, and names the device's model and its system's build to every list's host, every day | What the system says by itself. Or what a browser says, as a page's request would: it hides that a list is being fetched at all, and a host that wants to know what fetches its list is told a falsehood |
| D9 | The page says, where a list is added, that its host will see this device ask for it once a day | It is the one thing adding a list tells anybody | Say nothing: every browser fetches lists so |

## 7. Tests

To be written with each step.

## 8. What is not verified

- **A real list, from a real host.** Nothing has been fetched from anywhere but a test's own site, in the clear, on this device: not a secure address, with the system's judgement of its certificate; not through a proxy or a VPN; not a list of megabytes in many parts over a real connection (the JVM's test has parts of sixteen bytes; the device's has one part).
- **Steps 3 and 4.** WebKit's list in parts, and the page.
- **A phone.** §5.1 is this Mac, its iPhone simulator and its Android emulator. What a phone takes to make the blocker at its start, to compile a part, and to put selectors in a sheet, is not known.
- **The public lists themselves.** No public list is fetched or checked in by anything here until the owner has said which, and on what terms: the measures of step 0 are of made-up rules of their shapes, and say what the machinery does, not what a public list does.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] Measured first (step 0): §5.1; `WebKitListPartsTests`, 4, on the Mac and on the iPhone simulator.
- [x] The core (step 1): schema 19, `Guard::of`, contract 1.68; `wt-store`, `wt-guard`, `wt-app`, `wt-ffi`.
- [x] The shells' fetching (step 2): on the Mac, the iPhone simulator, the JVM and an Android emulator. The gate over steps 0 to 2: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-30: `lint`, `core` (999, and the strings tool's 24), `unit` (525 on the Mac), `build`, the Mac's UI suite (81), `ios` (506 on the iPhone simulator), the iPhone's UI suite (70), `android` (607 and 42 on the JVM) and `android-device` (261 on the emulator).
- [ ] WebKit's list in parts.
- [ ] The page of lists.
- [ ] The gate.
