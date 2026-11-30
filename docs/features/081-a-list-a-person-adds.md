# 081 — A list a person adds (W4)

| | |
|---|---|
| **Status** | **Designed; nothing is built.** Guard refuses and hides by a person's own rules ([066](066-a-persons-own-rules.md), [079](079-the-page-of-your-rules.md), [080](080-what-a-rule-hides.md)), on every engine there is. It has no lists: which public lists WebTiger ships, and on what terms, is the owner's to say first ([064](064-guards-request-engine.md) D6), and has not been said. This is the part of "the lists" that does not wait for that: a list a person adds themselves, by its address, which WebTiger fetches and keeps fresh for them. It is also nearly all of the machinery the lists WebTiger ships will run on. The choices of §6 are recommendations, to be built on by the owner's word of 2026-11-24 (use what is suggested where something waits on a choice, and go on), and stay the owner's to change |
| **Phase** | W4 of [000](000-master-plan.md) §9: "lists and the daily bundle". 000 §5.8: "The user can add lists and write rules" |
| **Contract** | Designed (§4): the lists a person has, asked for and changed; a host request by which a shell fetches a list for the core; and Guard's list for WebKit in parts. Nothing is built |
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

To be measured before it is built on (§5, step 0): what tens of thousands of selectors cost a document on Android, in case the answer is "little".

**Two things of 080's that a list outgrows,** to be put right as the core is built:

- **The bound on the sites WebKit's list names** (080 D9: a hundred thousand) counts every site a rule that hides names. It was set against what exceptions multiply, with a person's rules in mind, which cannot name so many themselves. A public list's rules for named sites name about as many by themselves, and would be left out for nothing. The bound is to count what multiplies (the sites a rule for every site is "not for"), which is what it was for.
- **What is hidden in a page is found by going through every rule that hides** (080 §3.4): a part of a millisecond for a person's rules, and too long for tens of thousands, at every document's start. Rules for named sites are to be found by the page's site.

### 3.4 WebKit's list, in parts

One list of everything is too much twice over: the contract carries four megabytes a message, and a public list as WebKit reads it is more; and WebKit takes no more than 150,000 rules in a list.

**So Guard's rules reach WebKit as several lists,** each within both limits, all on a web view together or none. WebKit lets a rule of one list undo only rules of the same list. So **each part carries every exception,** and the rule for a page's own document (076), after its share of the rules that refuse; and rules that hide go after those (080 §3.3).

To be measured first (§5, step 0): that several lists on one web view act as one where no rule undoes another; what a part costs to compile on the iPhone simulator; and how many parts a list of a public list's size comes to.

## 4. The contract

**Designed.**

- **A topic, the lists** (the second there is, after a window): a shell that subscribes is sent them at once and each time anything of them changes (a list added, turned, taken away; a fetch that arrived, or failed). Of each list: its id, its address (not for a log), its name, whether it is on, its two counts on the shell's engine (079), when its text last arrived, and the code of what went wrong at the last try, if anything did.
- **`AddGuardList { address }`,** answered with the list's id once it is kept: the fetch follows by itself, and what comes of it is in the topic. Refused with a code where the address is none, is not secure, or is one already there; and past the most lists there may be.
- **`RemoveGuardList { id }`, `SetGuardListOn { id, on }`, `RefreshGuardLists { id }`** (every list, with no id). Each is in force when it is answered, as a person's rules are (066): the blocker is made again, and a shell whose engine reads a list has been handed it.
- **A host request, `Fetch { fetch_id, url, etag, last_modified, most_bytes }`:** the shell fetches as nobody (§3.2), and answers at once that it has begun, or with a code that it cannot. What comes of it the shell sends as it comes, each naming the fetch: **parts of the body,** in order, none longer than a message may be; then **its end,** with what the answer said of itself; or **not changed;** or **a code** (not reached, not found, too long, not secure). The core puts the parts together and takes nothing that was cut short. Nothing is waited for: the core acts on each as it arrives, and a fetch that never ends is given up after a time.
- **`GuardRuleList`** (1.63) says which part of how many it is. A shell compiles each, and puts them on a web view together.
- **In fake mode** the core asks for no address that is not this device's: a suite's lists come from the suite's own site.

## 5. In what order

0. **Measured first:** how long the blocker takes to be made of 100,000 rules, and of a list's worth that hide (it is made at every start, and whenever a list arrives, on the core's own thread as things are); what is hidden in a page, asked of so many; what selectors by the ten thousand cost an Android document (§3.3); and WebKit with a list in parts (§3.4), with how long it takes over lists of that size and where its ceiling is. With made-up rules of the public lists' shapes: no public list is fetched or checked in.
1. **The core:** lists kept in the store, with their text; Guard made of them and of a person's rules; the counts of each; the requests that add, remove and turn; the topic; and the fetch as the core's side has it, with the test's shell answering in the engine's place (when the core asks, what arrives in parts, what a failure leaves).
2. **The shells' fetching:** the host request in both shells, against the test's own site.
3. **WebKit's list in parts.**
4. **The page of lists,** in both shells: reached from Guard's panel beside "Your Rules…", and from the command bar.
5. **The gate.**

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
| D9 | The page says, where a list is added, that its host will see this device ask for it once a day | It is the one thing adding a list tells anybody | Say nothing: every browser fetches lists so |

## 7. Tests

To be written with each step.

## 8. What is not verified

- **Everything.** Nothing is built, and nothing measured.
- **The public lists themselves.** No public list is fetched or checked in by anything here until the owner has said which, and on what terms: the measures of step 0 are of made-up rules of their shapes, and say what the machinery does, not what a public list does.

## 9. Done checklist

- [ ] The owner's word on §6.
- [ ] Measured first (step 0).
- [ ] The core.
- [ ] The shells' fetching.
- [ ] WebKit's list in parts.
- [ ] The page of lists.
- [ ] The gate.
