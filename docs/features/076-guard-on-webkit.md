# 076 — Guard on WebKit: rule lists (W4)

| | |
|---|---|
| **Status** | **The first step is built: the core makes of Guard's rules a list as WebKit reads one (§5.1). Nothing of WebKit is measured yet, and no shell is handed a list:** nothing is refused on Apple's systems. The list is held by Guard's corpus and by rules of every shape, put to a reading of WebKit's rule lists that was written for the tests; what WebKit itself does with it is the second step's to find out. The choices of §6 are recommendations, built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "the WebKit compiler". 000 §5.8: "One blocker, acting where each engine allows." W4's exit: "the corpus passes at its targets on every engine; a site's switch takes effect in one reload" |
| **Contract** | Designed (§4): the core hands a shell its rules as WebKit reads them, and answers the fast path whether Guard is on for a page |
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

**Whose site a request goes to** is WebKit's to decide there, by its own list of public suffixes: an app cannot tell it otherwise. On Android it is the core's (064 D2). The two lists are the same list at different dates.

**The switches.** Guard is on or off for a page by the nearest switch that says anything (067). On WebKit a list is attached to a web view or not: so the adapter asks the core, when a web view is about to go to a page, whether Guard is on for that page there, and attaches or takes away the list before the page loads. A site's switch reloads its tab (067), and the reload is where the change takes hold: one reload, as the plan says.

**It fails open.** A list WebKit will not compile, a core that does not answer: nothing is attached, and pages load as they do today. The failure is said with a code, and never with a rule's text.

**Rules that change.** A new list is compiled off the main thread while the old one stays in force, and takes its place in every web view at a stroke. A page already on the screen keeps what it has fetched.

**Where a compiled list is kept.** WebKit keeps compiled lists in a store on disk, by a name. The name is made from the rules themselves, so that the same rules are compiled once and found again at the next start, and other rules never find a stale list. In fake mode the store is a folder of the run's own, which is emptied: a test leaves nothing, and touches nothing of a person's.

## 4. The contract

**Designed.**

- **A host request, `GuardRuleList { name, rules, kept, left_out }`:** the core to a shell whose engine reads such lists, as it starts and whenever the rules change. `rules` is the list as WebKit reads it; `name` is made from it. Answered with `Ack` when the list is in force, or `guard.rule_list` when the engine would not take it. A shell with no such engine is not sent it.
- **The fast path, `wt_guard_on(core, web_view, page_url)`:** whether Guard is on for a page in a web view, by the switches (067). From any thread, as the fast path's other questions.
- **`FakeOptions.guard_rules`** (1.53) is unchanged; the Apple shell begins to hand it on.

## 5. In what order

1. **The compiler, in the core** (`wt-guard`): rules in, a list and its two counts out. Held by the corpus (064): every request of the corpus is put to the compiled list by a reading of WebKit's rules written for the test, and the answers are compared with the blocker's own; where they differ, the difference is listed by rule, and is either a rule that was left out or a finding.
2. **WebKit, measured** in the adapter's suite, against the test site: a list compiles; a request it refuses is never made (the site counts what it is asked); an exception undoes a rule; what "another site's" means between this device's two names; a list attached or taken away as a navigation is decided, and whether it holds for that very page; how long a list of the corpus' size takes to compile, and to be found again.
3. **The contract and the adapter:** the list handed over, compiled, kept and attached; the switches, by the fast path's question.
4. **The apps' tests,** in fake mode with rules of the test's own: a page's request is refused on the Mac and the iPhone simulator; a site's switch turned off lets it through after one reload.

### 5.1 The first step, as built (2026-11-29)

`wt-guard` makes the list: `RuleList::of_rules`, rules in; the list as JSON, its name, and how many rules are in it and how many were left out. No rule is in what it offers but as that text. With no rule kept there is no list (WebKit takes none of nothing).

**The conversion is the blocker library's (D1), a rule at a time; the list is put together here.** In this order, which is the meaning: the rules that refuse; the exceptions, which undo them; the rules nothing undoes (`$important`); and last one rule that undoes everything for a page's own document.

**The library's conversion turned out looser than the blocker it comes with.** Each of these was found by putting the same requests to the blocker and to the list, and is mended or left out:

| What the conversion does | What the list would have done | What is done |
|---|---|---|
| Writes `||host^` as a pattern that ends with the host | Held for every host that begins like it: a rule for `t.co` refused `t.com` | Mended: after the host comes its port or its path |
| Writes `||host` the same | The blocker reads it as the host and hosts with more labels after it, not more letters | Mended: after the host comes a dot, a port or a path |
| Drops a `^` at a pattern's end | `/ads^` refused `/adsense` | Mended: two rules, one for what stands between an address's parts and one for the address's end, since WebKit's patterns have no "or" |
| Writes a `^` inside a pattern as the character itself | The rule held for nothing | Mended: the characters that stand between an address's parts |
| Writes a rule for a page's own document alone (`$document`) as a rule for no kind, which WebKit reads as every kind | Refused, or excepted, everything the pattern matched | Left out |
| Drops a method (`$method=`) | A rule for one method held for all | Left out |
| Writes a rule that holds only when a shell says so (`$tag=`) as one that holds | Refused what the blocker does not | Left out |
| Lets a host with a `*` in it run on into the path | Refused addresses of other hosts | Left out |
| Writes a host with a port as a pattern | The blocker holds such a rule for no request | Left out |
| Does not carry `$important` | An exception undid a rule nothing undoes | The order |
| Reads a rule's sites from its text, at the first `domain=` after the first `$` | The wrong sites, for a rule with a `$` in its pattern or two `domain=` | Left out, unless the options are plain |
| Stops the thread at a site's name that is no host's | The core's thread, at a rule a person typed | Such a rule is not handed to it; and the conversion is fenced, so that a rule it stops at is left out |
| Keeps the kinds a rule is for in no order | The same rules made another text each time, and so another name (D6) | Sorted |
| Has no name for a web socket, a ping, an object, or what has no kind | | Left out when a rule is for those alone; kept for its other kinds otherwise |

**Two things are found and not mended, for the second step,** where WebKit's own words for kinds are measured:

- **A rule for what a script fetches** (`$xmlhttprequest`) is written as a rule for every load with no kind of its own (`raw`). By the tests' reading of WebKit that is a web socket too: the list refuses a web socket the blocker allows. It is the one place known where the list refuses more. The corpus has it.
- **A frame of the page's own site** is let through by the list's last rule, with the page's own document: the form as the conversion writes it says "a document" of both. The blocker refuses it. The corpus has it.

**And a failure of the blocker's own was found on the way,** which was there before this: a rule that names where a request goes (`$to=`) stopped the core's thread. Mended on its own ([064](064-guards-request-engine.md) §7).

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The blocker library's own conversion, behind its switch for it, a rule at a time; each rule checked and mended as it comes out, and the list put together by the core | The library (the one 000 WT-D10 chose, pinned in 064) already turns its rules into WebKit's form, and is used so by a shipping browser; a compiler of our own would be the largest piece of W4, and wrong in new ways. *As tried (§5.1):* its conversion is looser than its blocker in a dozen ways, each small to mend or to leave out, and the tests that found them hold the result | Our own: every choice ours, and every mistake. The library's as it comes: a rule for `t.co` refuses `t.com` |
| D2 | The list crosses the contract, as a host request | The core decides and the shell acts, as everywhere; a suite's rules and a person's own are small. A file of megabytes can be handed over by its place on disk when the public lists come | A file from the start: one more thing the core writes, before there is anything large to write |
| D3 | The switches by attaching the list to a web view or not, asked for each page | The list need not be compiled again when a switch is turned, which for a large list is seconds | Exceptions for each site switched off, compiled into the list: exact, and every turn of a switch a compile |
| D4 | A person's own rules are a second, small list | They change while the app runs (066); the large list is then not compiled again for them | One list: an exception of a person's can then undo a rule of the lists', which two lists cannot do for each other |
| D5 | A rule WebKit cannot say is left out whole, and counted; one it can say for some of its kinds is kept for those | Half a rule refuses what nobody wrote a rule against. A rule kept for fewer kinds refuses less, never more | The nearest rule WebKit can say: more is refused, and some of it wrongly |
| D6 | The compiled list is kept by a name made from the rules | Compiled once, found at the next start, never stale | Compile at every start: simple, and seconds of every start with real lists |

## 7. Tests

| Where | What |
|---|---|
| A reading of WebKit's rule lists (`wt-guard`, `tests/support/webkit.rs`) | Written for these tests, from WebKit's documentation: the rules that hold for a request are acted on from the last to the first, and one that undoes ends that; a rule holds by its pattern, its kinds, whose site the request goes to, and the page's host; a page's own document is always its own site's; `*name` is a host and those under it; `raw` is what a script fetches, a web socket, and what has no kind. It fails the test at a key, a kind, an action, a site or a pattern it does not know: a list it reads is one it takes WebKit to compile. **It is a reading, and not WebKit** |
| The corpus through the list (`wt-guard`, `rule_list`, 1) | The corpus's twelve rules: ten in the list, two left out. Its forty-five requests, each put to the blocker (064) and to the list: **they differ in six, each known.** A web socket, whose rule is left out. Three requests of no kind, which Android guesses a kind for (065) and WebKit names itself. A frame of the page's own site. And, the other way, a web socket under a rule for what a script fetches (§5.1) |
| Rules of every shape against the blocker (`rule_list`, 2) | Forty texts of rules, of every shape the list takes; thirty-eight addresses that are, begin like, end like and are not what the rules name; four pages (another site's, the same site by another host, the same host, nobody's); nine kinds: over forty thousand requests, each put to both. **The list refuses nothing the blocker allows but the one finding.** What it allows and the blocker refuses is each for a reason the test names: a web socket or a ping under a rule that names kinds; a frame of the page's own site; a web socket in the clear under a rule for addresses in the clear. A page's own document is refused at no address by any of them. Every rule of every shape is kept, and its list is one the reading takes |
| The list (`rule_list`, 11) | No rules, in every way of having none, and rules all left out: no list, and the count. The rules of several lists are one list, and an exception of one undoes a rule of another. The order, whatever order they were written in. The same rules are the same list under the same name fifty times, though a rule's kinds are kept in no order; other rules, one more rule, one changed rule: another name; a comment or a line that is no rule: the same. A host alone: that host, those under it, its ports, and no host that begins or ends like it; without its `^`, hosts with more labels as well. A separator at a pattern's end, after a host's path, and inside: what stands between parts and the address's end, and not a letter, a digit, `-`, `_`, `.` or `%`; each also asked of the blocker, which says the same. **Thirty-four rules WebKit's form cannot say,** each left out and counted, alone and beside a rule that is kept. What is no rule to the blocker is none here. A rule that takes another away leaves neither. A rule for a script and a web socket is kept for the script. Eleven rules of sites that are no hosts stop nothing; sites in other letters and in capitals are said as an address has them |
| The list, before any blocker (`rule_list_alone`, 1, in a process of its own) | A list is made of rules that name where a request goes in a process that has made no blocker: the library is told whose sites as a list is made, too |
| The gate (`wt-guard`, in the crate, 4) | A name is FNV-1a of 128 bits by its published values, as long whatever the hash. Fifteen patterns of the shapes made pass, and thirty-two others do not: an "or", a count, a class by letter, a beginning or an end in the middle, nothing repeated, an open group, what cannot be printed. Sites in WebKit's form are hosts in small ASCII letters behind a `*`. A rule's sites are read only from options that are plain |
| The list broken, a part at a time | §7.1 |

### 7.1 The list broken, a part at a time

**54 parts, 52 caught.** Each a change to the code that makes the list, with the blocker crate's tests run against it: a rule that takes another away taking nothing; the counts; each change of the order, and the last rule gone or first; a list of nothing; the kinds in no order; each of the rules left out kept instead (tagged, with a port, for a method, a host with a `*`, for no kind); each mend undone or wrong (a host alone, a host that may go on, a separator inside, at the end, only the end, never the end; each of the three sets of characters); the name shorter, of half the text, the same for every list; the checks of a rule's sites; nine holes in the gate for patterns; and the library not told whose sites before a list is made.

**The two not caught are second lines of defence,** which nothing known reaches while the first stands: the fence round the library's conversion, and the second look at the sites that come out of it. With the first look taken out together with the fence, a rule of a site that is no host stops the test.

At the first run five were not caught. Two of them were checks that other checks made needless, and are gone. One (a site's name of letters that are a name's and make no host) had no test of its own, and has one.

## 8. What is not verified

- **WebKit.** Nothing of it has been tried. Every answer of §7 is the answer of a reading of WebKit's rule lists written for the tests, from its documentation. Whether WebKit compiles the list, and whether it reads it as the reading does, is the second step's to find out, against the engine; this design changes with what it finds.
- **Which kinds of request WebKit names,** and what its `raw` is. The two findings of §5.1 wait on it.
- **The public lists.** Every rule here was written here (064 D6). What part of a public list is kept, how many rules WebKit will take in one list, and how long it takes to compile them, is not known from any of this.
- **What else the library's conversion does that it should not.** A dozen things were found by putting requests to the list and to the blocker; the requests were chosen, not drawn at random, and what nobody thought to ask was not asked.
- **The fence round the conversion, and the second look at the sites that come out of it:** nothing known reaches either once the first look is there (§7.1).
- **D4's cost:** two lists cannot undo each other's rules, so a person's own exception does not let through what the lists refuse. On Android it does (one blocker). Whether that is acceptable is a choice, and is listed.
- **Whether a list attached as a navigation is decided holds for that page** is assumed by the rule for the switches. If it does not, the switches need another way, and the rule in §3 is wrong.
- **The count of what was refused** (for the mark, later) has no source on WebKit that this design knows.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The compiler, and the corpus through it (§5.1).
- [ ] WebKit, measured.
- [ ] The contract and the adapter.
- [ ] The apps' tests.
- [ ] The gate.
