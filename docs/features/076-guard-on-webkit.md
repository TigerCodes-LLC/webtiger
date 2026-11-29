# 076 — Guard on WebKit: rule lists (W4)

| | |
|---|---|
| **Status** | **Two steps of four are built: the core makes of Guard's rules a list as WebKit reads one (§5.1), and what WebKit does with such lists is measured (§5.2), on a Mac and an iPhone simulator. No shell is handed a list yet: nothing is refused on Apple's systems.** The list is held by Guard's corpus and by rules of every shape, put to a reading of WebKit's rule lists written for the tests; the reading is held against WebKit itself in the adapter's suite, which also has WebKit compile the core's own lists. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "the WebKit compiler". 000 §5.8: "One blocker, acting where each engine allows." W4's exit: "the corpus passes at its targets on every engine; a site's switch takes effect in one reload" |
| **Contract** | Designed (§4), and not in the contract yet: the core hands a shell its rules as WebKit reads them, and answers the fast path whether Guard is on for a page |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, its rules and its corpus. [066](066-a-persons-own-rules.md): rules that change while the app runs. [067](067-guards-switches.md): Guard's three switches, and a site's switch that reloads its tab. [065](065-a-requests-kind-on-android.md): what Android does with the same rules, which is the bar |
| **Last updated** | 2026-11-29 |

## 1. User story

On my Mac and my iPhone a page asks for the same hundred things from the same thirty places as on any other device. Guard refuses the ones that are there to follow me on Android today, and refuses nothing on Apple's systems. I want the same rules to hold there.

## 2. What is in it, and what is not

**What WebKit offers.** It has no question an app can answer for each request. It takes a list of rules instead, in a form of its own, compiles it, and applies it itself to every page of a web view the list is attached to: a rule is a pattern for an address, what the request is for, whether it goes to the page's own site or another's, and which pages it holds for; and what to do (refuse the request, or undo the rules before it).

**In:**

- **The compiler.** The core turns Guard's rules, in the syntax the public lists are written in, into a list as WebKit reads one. A rule WebKit cannot express is left out, and counted.
- **The list reaches the adapter,** which has WebKit compile it and attaches it to web views. When the rules change (a person's own, 066), a new list takes the old one's place.
- **The switches hold** (067): a page for which Guard is off is not under the list.
- **A suite's rules on Apple's systems:** fake mode's rules reach the Apple shell as they reach Android's (`WEBTIGER_FAKE_GUARD`).

**Not in, each with where it goes:**

- **The public lists and the daily bundle:** which lists may be checked in is the owner's to say (064 D6). Until then Guard's rules are a suite's or a person's own.
- **Hiding what is left of a page, and scripts that mend one** (page fixes): later in W4. WebKit's lists can hide by selector; Guard takes in no such rule yet on any engine (064 §2).
- **The mark, its count and the panel.** WebKit does not say what a list refused: the count on Apple's systems is a question for that step.
- **A blocked page of the top frame:** as on Android, the top frame's own document is always allowed (064 D5).

## 3. The rule

**One set of rules, two ways of acting.** Android asks the blocker about each request. WebKit is given the same rules, compiled. Where the two cannot agree, this document says where and why (§8); it is not left to be found.

**What is compiled.** The rules for requests (064): those that refuse, and the exceptions to them. After them, one rule that undoes them all for a page's own document, which the public lists' syntax never blocks and WebKit's form has no other way to say.

**The list never refuses what the rules do not say.** A rule WebKit's form cannot say (a pattern its matcher does not take, an option it has no word for) is left out whole, and not approximated: half a rule blocks things nobody wrote a rule against. Where the form can say a rule for some of the kinds of request it names, the rule is kept for those: that refuses less, and never more. Each list says how many rules went in and how many were left out.

**One rule WebKit will not compile is a list it will not compile,** and a list it will not compile is Guard off. So nothing goes into a list but patterns of the few shapes the core makes, and sites that are hosts: the core checks each rule as it comes out, and leaves out what it would not vouch for.

**Whose site a request goes to** is WebKit's to decide there, by its own list of public suffixes: an app cannot tell it otherwise. On Android it is the core's (064 D2). The two lists are the same list at different dates. *As measured (§5.2):* for names under no suffix either knows (`a.localhost`), the two do not agree, and WebKit's way is its own.

**The switches.** Guard is on or off for a page by the nearest switch that says anything (067). On WebKit a list is attached to a web view or not: so the adapter asks the core, when a web view is about to go to a page, whether Guard is on for that page there, and attaches or takes away the list before the page loads. A site's switch reloads its tab (067), and the reload is where the change takes hold: one reload, as the plan says.

**It fails open.** A list WebKit will not compile, a core that does not answer: nothing is attached, and pages load as they do today. The failure is said with a code, and never with a rule's text.

**Rules that change.** A new list is compiled off the main thread while the old one stays in force, and takes its place in every web view at a stroke. A page already on the screen keeps what it has fetched; what it asks for next is under the new list at once (§5.2).

**Where a compiled list is kept.** WebKit keeps compiled lists in a store on disk, by a name. The name is made from the rules themselves, so that the same rules are compiled once and found again at the next start, and other rules never find a stale list. In fake mode the store is a folder of the run's own, which is emptied: a test leaves nothing, and touches nothing of a person's.

## 4. The contract

**Designed; not in the contract yet.** With what the first two steps found:

- **A host request, `GuardRuleList { name, rules, kept, left_out }`:** the core to a shell whose engines include WebKit (the shell says its engines as it starts). `rules` is the list as WebKit reads it, and is not for a log; `name` is made from it. With no rules there is no list: `name` and `rules` are then empty, and the shell takes away what it had. Answered with `Ack` when the list is in force, or `guard.rule_list` when the engine would not take it: nothing is then attached. A shell with no such engine is not sent it.
- **When:** as the core starts, if it starts with rules; and each time the rules change, in the request that changed them. The Apple shell answers host requests one after the other, in the order the core made them: so a list handed over as the core starts is in force before the first web view is made, and one handed over when rules change before whatever the core asks for next.
- **One list, for now.** There is one text of rules in force (a suite's in fake mode, a person's own otherwise). The second list of D4 comes with the public lists, and the request then says which of the two it is.
- **The fast path, `wt_guard_on(core, web_view, page_url)`:** whether Guard is on for a page in a web view, by the switches (067). From any thread, as the fast path's other questions. A core that does not answer says "off": nothing is attached. The adapter asks as a navigation of the main frame is decided, as a redirect takes it elsewhere, and as its page commits; and attaches the list to that web view or takes it away (§5.2: it then holds for that very page).
- **`FakeOptions.guard_rules`** (1.53) is unchanged; the Apple shell begins to hand it on (`WEBTIGER_FAKE_GUARD`).

## 5. In what order

1. **The compiler, in the core** (`wt-guard`): rules in, a list and its two counts out. Held by the corpus (064): every request of the corpus is put to the compiled list by a reading of WebKit's rules written for the test, and the answers are compared with the blocker's own; where they differ, the difference is listed by rule, and is either a rule that was left out or a finding.
2. **WebKit, measured** in the adapter's suite, against the test site: a list compiles; a request it refuses is never made (the site counts what it is asked); an exception undoes a rule; what "another site's" means between this device's two names; a list attached or taken away as a navigation is decided, and whether it holds for that very page; how long a list of the corpus' size takes to compile, and to be found again.
3. **The contract and the adapter:** the list handed over, compiled, kept and attached; the switches, by the fast path's question.
4. **The apps' tests,** in fake mode with rules of the test's own: a page's request is refused on the Mac and the iPhone simulator; a site's switch turned off lets it through after one reload.

### 5.1 The first step, as built (2026-11-29)

`wt-guard` makes the list: `RuleList::of_rules`, rules in; the list as JSON, its name, and how many rules are in it and how many were left out. No rule is in what it offers but as that text. With no rule kept there is no list (WebKit takes none of nothing).

**A rule's pattern and its sites are converted by the blocker library (D1), a rule at a time. Its kinds of request, the mends, the checks and the list's order are the core's.** The order, which is the meaning: the rules that refuse; the exceptions, which undo them; the rules nothing undoes (`$important`); and last one rule that undoes everything for a page's own document, and for no frame.

**The library's conversion turned out looser than the blocker it comes with.** Each of these was found by putting the same requests to the blocker and to the list, and is mended or left out:

| What the conversion does | What the list would have done | What is done |
|---|---|---|
| Writes `||host^` as a pattern that ends with the host | Held for every host that begins like it: a rule for `t.co` refused `t.com` | Mended: after the host comes its port or its path |
| Writes `||host` the same | The blocker reads it as the host and hosts with more labels after it, not more letters | Mended: after the host comes a dot, a port or a path |
| Drops a `^` at a pattern's end | `/ads^` refused `/adsense` | Mended: two rules, one for what stands between an address's parts and one for the address's end, since WebKit's patterns have no "or" |
| Writes a `^` inside a pattern as the character itself | The rule held for nothing | Mended: the characters that stand between an address's parts |
| Writes what a script fetches (`$xmlhttprequest`) as every load with no kind of its own | Refused a web socket and a beacon under a rule for neither | The core names the kinds (below) |
| Has no word for a web socket or a ping, and refuses a rule for those alone | Such rules were left out | The core names the kinds |
| Writes a frame as any document, and ends the list with a rule that lets through every document of the page's own site | A frame of the page's own site was never refused | The core names the kinds, and writes the last rule for the page's own document alone |
| Writes a rule for a page's own document alone (`$document`) as a rule for no kind, which WebKit reads as every kind | Refused, or excepted, everything the pattern matched | Left out: Guard acts on such a rule nowhere (064 D5) |
| Drops a method (`$method=`) | A rule for one method held for all | Left out |
| Writes a rule that holds only when a shell says so (`$tag=`) as one that holds | Refused what the blocker does not | Left out |
| Lets a host with a `*` in it run on into the path | Refused addresses of other hosts | Left out |
| Writes a host with a port as a pattern | The blocker holds such a rule for no request | Left out |
| Does not carry `$important` | An exception undid a rule nothing undoes | The order |
| Reads a rule's sites from its text, at the first `domain=` after the first `$` | The wrong sites, for a rule that says `domain=` twice | Left out, unless it is said once |
| Stops the thread at a site's name that is no host's | The core's thread, at a rule a person typed | Such a rule is not handed to it; and the conversion is fenced, so that a rule it stops at is left out |
| Keeps the kinds a rule is for in no order | The same rules made another text each time, and so another name (D6) | The core names the kinds, in one order |

**A rule's kinds, in WebKit's own words,** as WebKit was measured to hold each (§5.2):

| The lists' word | WebKit's | |
|---|---|---|
| none | none | Every kind. The page's own document too, which the list's last rule lets through |
| `subdocument` | `child-document` | A frame, and not the page's own document |
| `script`, `image`, `stylesheet`, `font`, `media` | `script`, `image`, `style-sheet`, `font`, `media` | |
| `xmlhttprequest` | `fetch` | What a script fetches, either way there is |
| `websocket` | `websocket` | |
| `ping` | `ping` | Not a beacon, which to WebKit has no kind: less is refused than the rule says |
| `other`, with `ping` | `other` | To WebKit a beacon is "other": only a rule for both is for all of it. `other` alone is left out |
| `object` | | WebKit has none to load. A rule for objects alone is left out |
| `document` | | Never: Guard does not refuse a page's own document |

A rule for several kinds of which WebKit names some is kept for those (D5).

**And a failure of the blocker's own was found on the way,** which was there before this: a rule that names where a request goes (`$to=`) stopped the core's thread. Mended on its own ([064](064-guards-request-engine.md) §7).

### 5.2 WebKit, measured (2026-11-29)

In the adapter's suite, with web views and a store of compiled lists of the tests' own, against the test site; on this Mac (macOS 27) and on the iPhone simulator (iOS 27), which agree in everything below. Each line is a test, and a WebKit that changes its mind about one fails it.

| What | What WebKit does |
|---|---|
| The core's own lists | **Compiled:** the list of the corpus's rules, and the list of rules of every shape, as the core made them (kept in `Fixtures/guard`, and held by the core's test to be what it makes now) |
| A list of nothing | Refused. The core makes none |
| Patterns | Taken: a host alone, a host that may go on, a separator, an end, both, every mark said as itself, a scheme, a space. Refused, and the list with it: an "or", a count, a class by letter, a word's edge, a beginning or an end in the middle, what is not ASCII, nothing. **What the core's gate lets through, WebKit takes; what WebKit refuses, the gate refuses** |
| Sites | Taken: a host in small ASCII letters, with a `*` or without, an IP address, a name with `_` or `-`. Refused: capitals, what is not ASCII, nothing; and a rule with sites it is for and sites it is not, at once |
| Kinds | Known: `top-document`, `child-document`, `document`, `image`, `style-sheet`, `script`, `font`, `media`, `fetch`, `websocket`, `ping`, `other`, `raw`. A kind it does not know, or an action, and the list is refused |
| What each kind holds for | A page that loads one of each: a rule for a kind refuses that load and no other, for a frame, a picture, a stylesheet, a script, a font. `document` is a frame too. `fetch` is what a script fetches, by `fetch` and by `XMLHttpRequest`. `websocket` is a web socket. **A beacon is `other`, and not `ping`.** `raw` is all of fetch, web socket and beacon. A rule that names no kind refuses every one of them. (A film could not be tried: WebKit fetches none for a web view nobody sees) |
| A page's own document | A rule that names no kind and matches the page refuses the page: the site is not asked. With the list's last rule it is shown. That rule, written for `top-document`, leaves a frame of the page's own site refused; written as the library writes it, it lets the frame through |
| The order | An exception after a rule undoes it; before it, nothing. A rule after the exception holds. A pattern is found whatever the address's case, unless the rule says otherwise |
| Two lists | **An exception of one list undoes no rule of another,** in whichever order they are attached (D4's cost) |
| Whose site | `127.0.0.1` and `localhost` are each other's other site, either way round, and each its own. **Under no known suffix WebKit has its own way:** to a page at `localhost`, `a.localhost` is its own site; to a page at `a.localhost`, `localhost` is another's. (To the core both of a pair are one site or two.) Names of the public web could not be tried here |
| A rule's sites | With a `*`: the page's host and every host under it. Without: that host alone |
| Attached as a navigation is decided | **Holds for that very page,** and one taken away then does not: the rule for the switches (§3) stands. Attached under a page that is on the screen, it holds at once for what the page asks for next; taken away, at once not. A reload with it attached is under it |
| Kept | A compiled list is found again by its name by another store on the same folder, and is the list. A name nothing was compiled under is an error that says so. A list can be removed, and the store says what it has |
| How many | 150,000 rules are taken, and 150,001 are not |

**Times,** by hand on this Mac, for rules of one shape (a host alone), and not held by a test: 10,000 rules compiled in 0.04 s, 50,000 in 0.11 s, 150,000 in 0.31 s; a compiled list found again in a tenth of a millisecond. On the iPhone simulator the two compiles of the last line took under four seconds together. What a public list of many shapes costs is not known from this.

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The blocker library's own conversion, behind its switch for it, a rule at a time, for a rule's pattern and its sites; the kinds, the order, and a check and a mend of each rule are the core's | The library (the one 000 WT-D10 chose, pinned in 064) already turns its rules into WebKit's form, and is used so by a shipping browser; a compiler of our own would be the largest piece of W4, and wrong in new ways. *As tried (§5.1):* its conversion is looser than its blocker in a dozen ways and knows fewer kinds than WebKit; each was small to mend or to leave out, and the tests that found them hold the result | Our own from the start: every choice ours, and every mistake. The library's as it comes: a rule for `t.co` refuses `t.com` |
| D2 | The list crosses the contract, as a host request | The core decides and the shell acts, as everywhere; a suite's rules and a person's own are small. A file of megabytes can be handed over by its place on disk when the public lists come | A file from the start: one more thing the core writes, before there is anything large to write |
| D3 | The switches by attaching the list to a web view or not, asked for each page | The list need not be compiled again when a switch is turned. *As measured (§5.2):* a list attached as a navigation is decided holds for that page | Exceptions for each site switched off, compiled into the list: exact, and every turn of a switch a compile |
| D4 | A person's own rules are a second, small list | They change while the app runs (066); the large list is then not compiled again for them | One list: an exception of a person's can then undo a rule of the lists', which two lists cannot do for each other (*measured*, §5.2). Compiling is quicker than was feared (§5.2), which makes one list the less costly than it looked |
| D5 | A rule WebKit cannot say is left out whole, and counted; one it can say for some of its kinds is kept for those | Half a rule refuses what nobody wrote a rule against. A rule kept for fewer kinds refuses less, never more | The nearest rule WebKit can say: more is refused, and some of it wrongly |
| D6 | The compiled list is kept by a name made from the rules | Compiled once, found at the next start (*measured*, §5.2), never stale | Compile at every start: simple, and, as measured for rules of one shape, a third of a second for the most rules a list may have |

## 7. Tests

| Where | What |
|---|---|
| A reading of WebKit's rule lists (`wt-guard`, `tests/support/webkit.rs`) | Written for the core's tests, first from WebKit's documentation and then held against WebKit (§5.2): the rules that hold for a request are acted on from the last to the first, and one that undoes ends that; a rule holds by its pattern, its kinds, whose site the request goes to, and the page's host; a page's own document is always its own site's; `*name` is a host and those under it; the kinds are WebKit's, as measured. It fails the test at a key, a kind, an action, a site or a pattern it does not know: a list it reads is one WebKit compiles. **It is a reading, and not WebKit:** whose site a request goes to, for names of the public web, is taken from the documentation |
| The corpus through the list (`wt-guard`, `rule_list`, 1) | The corpus's twelve rules: eleven in the list; the one left out is for a page's own document. Its forty-five requests, each put to the blocker (064) and to the list: **they differ in three,** which are Android's guess at a kind the engine could not name (065), and WebKit names a request's kind itself |
| Rules of every shape against the blocker (`rule_list`, 2) | Forty texts of rules, of every shape the list takes; thirty-eight addresses that are, begin like, end like and are not what the rules name; four pages (another site's, the same site by another host, the same host, nobody's); nine kinds: over forty-six thousand requests, each put to both. **The list refuses nothing the blocker allows.** It allows one thing the blocker refuses: a web socket in the clear under a rule for addresses in the clear (the blocker reads `ws:` as `http:`). A page's own document is refused at no address by any of them. Every rule of every shape is kept, and its list is one the reading takes |
| The list (`rule_list`, 12) | No rules, in every way of having none, and rules all left out: no list, and the count. The rules of several lists are one list, and an exception of one undoes a rule of another. The order, whatever order they were written in. The same rules are the same list under the same name fifty times; other rules, one more rule, one changed rule: another name; a comment or a line that is no rule: the same. A host alone: that host, those under it, its ports, and no host that begins or ends like it; without its `^`, hosts with more labels as well. A separator at a pattern's end, after a host's path, and inside: what stands between parts and the address's end, and not a letter, a digit, `-`, `_`, `.` or `%`; each also asked of the blocker, which says the same. **A rule's kinds in WebKit's words:** a rule for each of nine kinds refuses that kind of ten and no other; a rule for none, every one, and never the page's own document; all but one; what has no kind only with a ping. **Thirty-two rules WebKit's form cannot say,** each left out and counted, alone and beside a rule that is kept. What is no rule to the blocker is none here. A rule that takes another away leaves neither. A rule for a script and an object is kept for the script. Eleven rules of sites that are no hosts stop nothing; sites in other letters and in capitals are said as an address has them |
| The lists kept for WebKit (`rule_list`, 1) | `Fixtures/guard/rules.list.json` and `shapes.list.json` are what the core makes now of the corpus's rules and of the rules of every shape: the adapter's suite has WebKit compile them |
| The list, before any blocker (`rule_list_alone`, 1, in a process of its own) | A list is made of rules that name where a request goes in a process that has made no blocker: the library is told whose sites as a list is made, too |
| The gate (`wt-guard`, in the crate, 4) | A name is FNV-1a of 128 bits by its published values, as long whatever the hash. Fifteen patterns of the shapes made pass, and thirty-two others do not: an "or", a count, a class by letter, a beginning or an end in the middle, nothing repeated, an open group, what cannot be printed. Sites in WebKit's form are hosts in small ASCII letters behind a `*`. A rule's sites are read only from options that say them once, and are hosts |
| **WebKit itself** (`WebKitRuleListTests`, 9, and `WebKitRuleListSiteTests`, 6; on the Mac and the iPhone simulator) | §5.2, a line to a test or a part of one |
| The test site | A page that makes one load of each kind that has no kind of its own (`/loads`): what a script fetches, both ways; a web socket; a beacon |
| The list broken, a part at a time | §7.1 |

### 7.1 The list broken, a part at a time

**67 parts, 65 caught.** Each a change to the code that makes the list, with the blocker crate's tests run against it: a rule that takes another away taking nothing; the counts; each change of the order; the last rule gone, first, for every document, for a frame, or refusing; a list of nothing; each word for a kind wrong or gone (a frame as any document, what a script fetches as every load with no kind, no word for a web socket or a ping, what has no kind said without a ping or never, a rule of no kind naming them all, the kinds not put in the rule, the library asked for the rule's own kinds); each of the rules left out kept instead (tagged, with a port, for a method, a host with a `*`, for kinds WebKit names none of); each mend undone or wrong (a host alone, a host that may go on, a separator inside, at the end, only the end, never the end; each of the three sets of characters); the name shorter, of half the text, the same for every list; the checks of a rule's sites; nine holes in the gate for patterns; and the library not told whose sites before a list is made.

**The two not caught are second lines of defence,** which nothing known reaches while the first stands: the fence round the library's conversion, and the second look at the sites that come out of it. With the first look taken out together with the fence, a rule of a site that is no host stops the test.

At the first run of the first step, of 56 parts, five were not caught. Two of them were checks that other checks made needless, and are gone. One (a site's name of letters that are a name's and make no host) had no test of its own, and has one.

## 8. What is not verified

- **No shell is handed a list, and nothing is refused on Apple's systems.** The list is made and WebKit is measured; the two are not joined (steps 3 and 4).
- **Whose site a request goes to, for names of the public web.** The tests' site is this device, by its two names and names under `localhost`; there WebKit was measured, and has its own way. That two hosts under one registration are one site to WebKit, as they are to the core, is from its documentation.
- **A film, and a ping.** WebKit fetches no film for a web view nobody sees, so a rule for media was not seen to refuse one. And nothing the test site does is a ping to WebKit (a beacon is not): what its `ping` holds for was not seen.
- **The public lists.** Every rule here was written here (064 D6). What part of a public list is kept, and how long WebKit takes to compile one, is not known from any of this: the times of §5.2 are for rules of one shape. A list of more than 150,000 rules is refused whole, and nothing here keeps a list under that: no rules there are yet come near it.
- **What else the library's conversion does that it should not.** A dozen things were found by putting requests to the list and to the blocker; the requests were chosen, not drawn at random, and what nobody thought to ask was not asked.
- **The fence round the conversion, and the second look at the sites that come out of it:** nothing known reaches either once the first look is there (§7.1).
- **D4's cost** is measured (§5.2): two lists do not undo each other's rules, so a person's own exception does not let through what the lists refuse. On Android it does (one blocker). Whether that is acceptable is a choice, and is listed.
- **The count of what was refused** (for the mark, later) has no source on WebKit that this design knows.
- **A device.** What ran on the iPhone simulator is not thereby tested on a phone.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The compiler, and the corpus through it (§5.1).
- [x] WebKit, measured (§5.2).
- [ ] The contract and the adapter.
- [ ] The apps' tests.
- [x] The gate over the list and the measuring of WebKit: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-11-29: `lint`, `core` (902, and the strings tool's 24), `unit` (467 on the Mac), `build`, the Mac's UI suite (74), `ios` (448 on the iPhone simulator), the iPhone's UI suite (63), `android` (568 and 40 on the JVM) and `android-device` (244 on the emulator).
- [ ] The gate, over the whole.
