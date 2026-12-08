# 107 — Sharing in (W7)

| | |
|---|---|
| **Status** | **Built on Android (steps 1 and 2, contract 1.92): the core's rule, `OpenShared`, and WebTiger in Android's share sheet.** Apple's systems are later steps. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise |
| **Phase** | W7 of [000](000-master-plan.md) §9: "share in and out". This is the "in": another app sharing a page, or some words, with WebTiger by the system's own way of sharing. The "out" is [106](106-sharing-a-page.md) |
| **Builds on** | [031](031-links-from-other-apps.md): an address from another app, opened as a link pressed there; with [087](087-link-rules.md)'s rules, [068](068-link-cleaning.md)'s cleaning and [101](101-the-quick-window.md)'s Quick window. [028](028-search-from-other-apps.md): another app's words, always searched for, and the way Android's window is handed what comes from outside |
| **Last updated** | 2026-12-08 |

## 1. User story

In a news app on my Android phone I am reading an article and press Share. WebTiger is among the apps the system offers. I choose it, and WebTiger comes forward with the article in a new tab, as if I had pressed a link to it. When what I share is a few words and no link (a line of a message, a name), WebTiger searches for them with the engine I chose.

## 2. What is in it, and what is not

**In:** on Android, the system's share sheet offers WebTiger for anything shared as plain text. What is shared goes to the core, which opens the first address of the web in it, as a link from another app is opened; or, where there is none, searches for the text, as another app's words are searched for.

**Not in:**

- **Apple's systems.** The Mac takes text from other apps by its Services menu ([108](108-the-macs-services.md)), and an iPhone or an iPad by a share extension: a small program of its own that the app carries, which the system runs in the other app's place. Each is a step of its own, after this one; the core's rule (§3) is theirs too.
- **Anything but text:** a file, a picture, several things at once (`ACTION_SEND_MULTIPLE`, or a stream). The share sheet does not offer WebTiger for them.
- **The subject** another app gives what it shares (a page's title, often). Nothing of the text but the address, or the words, is used.
- **A choice of where it opens:** a private window, another Space. It opens where a link from another app opens: by the link rules, or in the window's Space.
- **Handing anything back** to the app that shared.

## 3. The rule

**The shell** hears that another app shares text with WebTiger, and hands the text to the core as it was given, with the window it is for (`OpenShared`). It decides nothing: not whether there is an address in it, and not where it opens.

**The core** decides:

- **The first address of the web in the text is opened, and nothing else of the text is used.** The text is taken word by word, a word being what lies between white space. A word is an address of the web when, without the marks that wrap a word or end a sentence, it is an address of the web as 031 says (`http` or `https`, whole, with a host): the marks are `(`, `[`, `<`, `"`, `'`, `“`, `‘` and `«` at its start, and `)`, `]`, `>`, `"`, `'`, `”`, `’`, `»`, `.`, `,`, `;`, `:`, `!` and `?` at its end; a closing bracket is kept where the address opens one of its own (`https://en.wikipedia.org/wiki/Mercury_(planet)`).
- **That address is opened exactly as a link from another app is (031):** in the Space a link rule names for it (087), or in a new tab after the tab in front, in front, in the Space the window shows; without what follows a click where Guard is on for that Space (068); in a Quick window where the shell draws one and no rule names a Space (101). The same answers, and the same refusals.
- **With no address of the web in it, the text is searched for exactly as another app's words are (028):** tidied, cut at 500 characters, always a search with the engine the person chose, in a new tab in front. Nothing left of it is refused (`search.no_words`), and nothing opens.
- **An address that is not whole is a word.** `example.com`, `www.example.com` and `javascript:alert(1)` are not addresses of the web: shared alone, each is searched for, as 028 searches for it.
- A window the core does not have is refused (`window.unknown`), and that is said first. Nothing from outside opens in a private window (037): what is shared for one is refused (`window.private`), as a link and words from another app are.

**What is shared is another app's.** Any app on the device can share any text with WebTiger: that is what being in the share sheet means. So nothing is done with it but opening an address of the web, as any app can already have WebTiger do (031), or a search, as any app can already ask for (028). It is never run, never written in a log, and kept only as the visit it becomes.

## 4. The contract (1.92)

Added; nothing is changed or removed.

```proto
// browser.proto
// Since 1.92. Text another app shared with WebTiger (107), handed over as
// it was given. The first address of the web in it is opened as OpenAddress
// opens one: a word that, without the marks that wrap a word or end a
// sentence, is an address of the web (http or https, whole, with a host).
// With none, the text is searched for as SearchWords searches for words.
// Nothing else of the text is used. Answered as each is: TabOpened, or
// QuickWindowOpened; "window.unknown"; "window.private", as nothing from
// outside opens in a private window (037); "search.no_words" where the text
// has no address and no words. A refusal opens nothing.
message OpenShared {
  uint64 window_id = 1;
  string text = 2 [(wt.redact) = true];
  // As OpenAddress's (101): where the address opens in a Quick window.
  bool draws_quick_window = 3;
}
```

In the core the rule that finds the address (`Address::first_web_in`) is one function of `wt-core`'s, beside `Address::web`, and the request is answered by the code that answers `OpenAddress` and `SearchWords`.

## 5. Android

- **The share sheet's entry** is an activity of the app's that other apps can start (`SharedTextActivity`, exported), which answers the system's "send" (`ACTION_SEND`) of plain text. Its name in the sheet is the app's, "WebTiger", with its icon.
- **It shows nothing**, as 028's item shows nothing. It reads the text (`EXTRA_TEXT`), starts the app's window with it (bringing the window the app has to the front, or starting it), and is gone. With no text it starts nothing. It carries at the most 8,000 characters: an address of that length is opened (031), and another app's whole document is not handed on.
- It has no task of WebTiger's and is kept out of the list of recent apps, for 028's reasons (§5 there): the share sheet starts it inside the other app's task, and each share is a new request.
- **The window** is told of the text when it is started with it, or when it arrives while it is there, and hands it to the window's model, which asks the core once the window is open. Texts that arrive before then wait, in order: none is dropped for a later one. When the system makes the window again from the list of recent apps, the text it was first started with is not handed over a second time (028, 031).
- Android draws no Quick window yet: the request says so.

## 6. Decisions

Recommendations, put to the owner in 000 §11.1 and built on until they say otherwise.

| # | Decision | Recommended | Not chosen |
|---|---|---|---|
| D1 | Text with an address and other words | The first address of the web in it is opened; the rest is not used. A news app shares "A headline https://…": the article is what was meant | Searching for the whole text unless it is nothing but an address; asking the person |
| D2 | What counts as an address | Only an address of the web that is whole, as 031 says. `example.com` alone is searched for, as 028 searches for it | Mending a host into an address, as typed text is: another app's text is not typed text |
| D3 | The core's own request | `OpenShared`: the core finds the address and chooses between 031 and 028 | The shell finding it and sending `OpenAddress` or `SearchWords`: a decision about browsing in Kotlin |
| D4 | The entry's name | The app's own, "WebTiger", as browsers appear in the sheet | A name of its own ("Open in WebTiger"); a second entry for a private window |

## 7. Tests

- **The core:** the address in a text, as a table (`wt-core`): alone, after words, before them, between two; wrapped in brackets, quotes and marks at the end of a sentence; with a bracket of its own; two addresses, the first taken; `http` and `https` and nothing else (`ftp:`, `javascript:`, `data:`, `file:`, `mailto:`); a host, `www.` and a path with no scheme; empty text and white space. Through `FakeShell` (`wt-app`): text with an address opens it in a new tab in front, by a link rule in its Space, cleaned where Guard is on, in a Quick window where the shell draws one; text with none is searched for, tidied; nothing left is refused and opens nothing; a window the core does not have is refused first.
- **Android, on the JVM:** the text read only from the system's "send" of plain text, and only when there is some, cut at 8,000; the entry starting the window with it, in the window's own task, and gone; the window handing it to the model, and the model to the core with its window, in order, waiting for the window to open; not again from the list of recent apps. Through the real core (`ThroughTheCoreTest`): an address among words opens; words are searched for. The web view is the test's: nothing is fetched.
- **Android, on a device in fake mode:** the entry started by the test, as the share sheet starts it, with the test site's page among words: a new tab in front, on that page. Only the test site's pages are loaded: no test makes a search.

## 8. What is not verified

- **The share sheet itself**, on any device: no test may show it, and it was not shown by hand either. **By hand, on the emulator (Android 16), on 2026-12-08, with its network off:** the system's list of who answers a "send" of plain text named WebTiger's entry, the app's only activity in it, among ten; none of the app's answered a "send" of a page's markup, or of several texts at once. Started as the system starts the app chosen in the sheet, with a headline and an address with a stop after it, the entry brought the window forward with the address, without the stop, in a new tab in front, and was gone: the app's task held the window alone. Started so again with the app stopped, it started the window, which put the session back and opened the address, out of its brackets, in a third tab. The addresses were the loopback's, on a port where nothing listens.
- **What real apps share.** Some share an address alone, some a headline and an address, some a sentence around it; the rule is tested on such texts, not on what a given app sends.
- **A search itself**, on a device (028 §8).
- **Apple's systems:** not built (§2).

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core and the contract (step 1): `Address::first_web_in`, with its table of 38 texts in `wt-core`; `OpenShared`, answered by the code that answers `OpenAddress` and `SearchWords`, with five tests through `FakeShell` (`wt-app/tests/open_shared.rs`). Thirteen mutants of the rule and of the request, each killed by the test meant for it.
- [x] Android (step 2): `SharedTextActivity` in the manifest for a "send" of plain text; the window's `ACTION_OPEN_SHARED`; the model's `openShared`, with what waits for the window. On the JVM, nine tests (`SharedTextTest`) and one through the real core (`ThroughTheCoreTest`); on a device, one (`AppSharedTextTest`). Fifteen mutants of the entry, the window, the model and the manifest, each killed by the test meant for it.
- [x] The gate over each step: Steps 1 and 2's, gate 139, on 2026-12-08, every stage on its first run: `lint`, `core` (1335, 6 of them new, and the strings tool's 30), `unit` (707 on the Mac), `build`, the Mac's UI suite (118), `ios` (678 on the iPhone simulator), the iPhone's UI suite (89), `android` (806 and 45 on the JVM, 10 new, as Gradle's cache had them from a run before the commits over the same inputs) and `android-device` (295 on the emulator, 1 new).
- [x] 000's W7 paragraph and 001, as each step is built.
