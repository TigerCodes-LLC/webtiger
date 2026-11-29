# 076 — Guard on WebKit: rule lists (W4)

| | |
|---|---|
| **Status** | **Designed; not built, and nothing of WebKit measured yet.** The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "the WebKit compiler". 000 §5.8: "One blocker, acting where each engine allows." W4's exit: "the corpus passes at its targets on every engine; a site's switch takes effect in one reload" |
| **Contract** | Designed (§4): the core hands a shell its rules as WebKit reads them, and answers the fast path whether Guard is on for a page |
| **Builds on** | [064](064-guards-request-engine.md): the blocker, its rules and its corpus. [066](066-a-persons-own-rules.md): rules that change while the app runs. [067](067-guards-switches.md): Guard's three switches, and a site's switch that reloads its tab. [065](065-a-requests-kind-on-android.md): what Android does with the same rules, which is the bar |
| **Last updated** | 2026-11-28 |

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

**What cannot be compiled is left out, whole.** A rule WebKit's form cannot say (a pattern its matcher does not take, an option it has no word for) is not approximated: half a rule blocks things nobody wrote a rule against. Each list says how many rules went in and how many were left out.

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

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | The blocker library's own conversion, behind its switch for it | The library (the one 000 WT-D10 chose, pinned in 064) already turns its rules into WebKit's form, and is used so by a shipping browser; a compiler of our own would be the largest piece of W4, and wrong in new ways | Our own: every choice ours, and every mistake |
| D2 | The list crosses the contract, as a host request | The core decides and the shell acts, as everywhere; a suite's rules and a person's own are small. A file of megabytes can be handed over by its place on disk when the public lists come | A file from the start: one more thing the core writes, before there is anything large to write |
| D3 | The switches by attaching the list to a web view or not, asked for each page | The list need not be compiled again when a switch is turned, which for a large list is seconds | Exceptions for each site switched off, compiled into the list: exact, and every turn of a switch a compile |
| D4 | A person's own rules are a second, small list | They change while the app runs (066); the large list is then not compiled again for them | One list: an exception of a person's can then undo a rule of the lists', which two lists cannot do for each other |
| D5 | A rule WebKit cannot say is left out whole, and counted | Half a rule refuses what nobody wrote a rule against | The nearest rule WebKit can say: more is refused, and some of it wrongly |
| D6 | The compiled list is kept by a name made from the rules | Compiled once, found at the next start, never stale | Compile at every start: simple, and seconds of every start with real lists |

## 7. Tests

To be written with each step: §5 says what each is to hold.

## 8. What is not verified

- **Everything.** Nothing is built, and nothing of WebKit has been tried: §5's second step is where what WebKit does is found out, and this design changes with what it finds.
- **D4's cost:** two lists cannot undo each other's rules, so a person's own exception does not let through what the lists refuse. On Android it does (one blocker). Whether that is acceptable is a choice, and is listed.
- **Whether a list attached as a navigation is decided holds for that page** is assumed by the rule for the switches. If it does not, the switches need another way, and the rule in §3 is wrong.
- **The count of what was refused** (for the mark, later) has no source on WebKit that this design knows.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] The compiler, and the corpus through it.
- [ ] WebKit, measured.
- [ ] The contract and the adapter.
- [ ] The apps' tests.
- [ ] The gate.
