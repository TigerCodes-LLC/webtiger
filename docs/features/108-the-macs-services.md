# 108 — The Mac's Services menu (W7)

| | |
|---|---|
| **Status** | **Built (no contract change): the two services in the Mac app's `Info.plist`, the app's object given to AppKit as it finishes launching, and fake mode's handing to it.** The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise; the iPhone's and the iPad's share sheet are not built (§2) |
| **Phase** | W7 of [000](000-master-plan.md) §9: "share in and out", on a Mac. What [107](107-sharing-in.md) and [028](028-search-from-other-apps.md) do on Android, done by the Mac's own way of handing what is selected in one app to another: its Services menu |
| **Builds on** | [107](107-sharing-in.md): text another app shares, and the core's rule for it (`OpenShared`). [028](028-search-from-other-apps.md): another app's words, always searched for (`SearchWords`). [103](103-shortcuts-from-outside.md): what the system asks of the app from outside it, and the window that takes it. [101](101-the-quick-window.md): on a Mac, an address from another app opens in a Quick window |
| **Last updated** | 2026-12-08 |

## 1. User story

In Mail on my Mac I select a line with a link in it, and in the Services menu (in the app's menu, or the menu a right-click opens on the selection) I choose "Open in WebTiger": WebTiger comes forward with the page, in a Quick window, as when I press a link in another app. When I select a few words instead and choose "Search With WebTiger", WebTiger searches for them with the engine I chose.

## 2. What is in it, and what is not

**In:** two services in the Mac's Services menu, for text selected in any app that offers its selection to services:

- **"Open in WebTiger"**: the text is shared with WebTiger as 107 shares it. The first address of the web in it is opened as a link from another app is, and with none the words are searched for. It is offered where the selection has an address in it.
- **"Search With WebTiger"**: the text is searched for as 028 searches for another app's words: always a search, whatever it looks like. It is offered for any text.

**Not in:**

- **The Mac's share menu** (Share… in other apps). It takes a share extension, a small program of its own that the app carries: a step of its own.
- **An iPhone's and an iPad's share sheet.** That too takes a share extension, and how what it is given reaches the app's window is a question for the owner (000 §11.1). The iPad has no Services menu.
- **A link in rich text whose address is not among its words** ("the report", linked to the report's address). Only the text is read; Safari's "Add to Reading List" reads links too, from rich text.
- **Anything handed back** to the app the text was selected in: the selection stays as it was.
- **A key for either service.** Services' keys are the whole system's, and are left to the person.

## 3. The design

### 3.1 What the system is told

The Mac app's `Info.plist` declares the two services (`NSServices`), as Safari declares its own:

| | "Open in WebTiger" | "Search With WebTiger" |
|---|---|---|
| `NSMessage` | `openShared` | `searchWords` |
| `NSSendTypes` | `public.utf8-plain-text` | `public.utf8-plain-text` |
| `NSRequiredContext` | `NSTextContent` `URL`: offered where the system finds an address in the selection | none of its own (an empty one): offered for any text |
| `NSPortName` | `WebTiger` | `WebTiger` |

Apple's documents ask for `NSRequiredContext` always, with nothing in it where a service is for any text: "Otherwise the system registers your service, but does not automatically present it in the Services menu." With `NSTextContent`, "the service is available only if the selected text contains one of the specified data types", and all the text selected is handed over, not only the address. No return types, and no key.

### 3.2 What the app does

- As it finishes launching, where Apple's documents say to, the app gives AppKit the object that answers the two messages (`NSApplication.servicesProvider`), asking the session the app's intents ask (103 §3.4). It waits for that moment by AppKit's notification of it, so that SwiftUI's own delegate of the app is left as it is. AppKit starts the app for a service if it is not running, and hands the object the pasteboard of what was selected. Where the core did not start, no object is given, and the services do nothing.
- **The system's list of services** is made from the `Info.plist`s of the apps it knows, and the app asks nothing of it: AppKit's header says that `NSUpdateDynamicServices` "will only be necessary if your program adds dynamic services to the system (i.e. services not found in mach-o segments of executables)", and these are declared.
- **The object reads the text at once**, as the pasteboard is the app's only while it answers: the plain text, as it was selected. A longer text than is carried (8,000 characters, counted as Android counts them, 107 §5) is cut where a word ends, never in a word. With no text, nothing is asked.
- **It asks the session** on the main thread, where AppKit asks for a service (and on the main actor if it is ever asked on another), as the app's intents ask it (103 §3.1), with two asks more: the text shared (`OpenShared`, saying the Mac draws Quick windows) or the words to search for (`SearchWords`). The window that takes them is 103's (§3.2): the browser window in front, or else the one that was in front last, neither private nor a Quick window; where none is open, a new one. It comes forward.
- **Nothing is decided here.** What opens, where, and what is searched for, are the core's (107 §3, 028).

### 3.3 The core

Nothing new: `OpenShared` (107, contract 1.92) and `SearchWords` (028, contract 1.21), as they are. On a Mac an address with no link rule opens in a Quick window (101); a search opens in a new tab in front. Where the system takes for an address what the core does not, such as `example.com` with no scheme, "Open in WebTiger" searches for it, as for any text with no whole address of the web in it (107 D2).

### 3.4 Words

"Open in WebTiger" and "Search With WebTiger", in Apple's capitals for a menu (as Safari's "Search With Google"), are in `Localization/strings.json`. The `Info.plist`'s titles are written in `project.yml`, and the strings tool checks that they are the catalogue's, as it checks the App Shortcuts' phrases (103). In other languages (W10) the tool will write `ServicesMenu.strings`.

### 3.5 Fake mode

Fake mode's asks from outside (103's `WEBTIGER_FAKE_ASK`) take the two asks more: `shared:<text>` and `words:<text>`, with what is in a text written as in an address (`%20` for a space), since the list is one ask to a word. On a Mac, fake mode hands each to the app's services as AppKit hands them what another app's selection gave: on a pasteboard of the app's own, never the person's, let go once read. So a suite sees the whole of the app's way from AppKit, which no test can have another app start: the object given to AppKit as the app finished launching, its reading, and the ask. Where the app gave AppKit no services, nothing is asked.

## 4. The contract

Nothing is added.

## 5. Tests

- **The app's object (WTUITests, on a Mac):** the text read from a pasteboard of the test's own (never the person's), as it was selected; none for no text or white space; a long one cut where a word ends; each message asks its ask, on the main actor even where it is asked on another thread; and the object answers to the two messages the `Info.plist` names.
- **The asks (WTUITests):** each new ask reaches the core as its request, with the window of 103 §3.2: `OpenShared` saying the Mac draws Quick windows, and `SearchWords`, whose refusal of no words is the answer; fake mode's words for them. On a Mac: the object given to AppKit asks the session, none is given where the core did not start, and fake mode hands the services' asks to it.
- **The strings tool:** the services' titles in `project.yml` are the catalogue's words, and the tool stops before writing anything where they are not.
- **The Mac's UI suite, in fake mode:** a page of the test site, among words, handed by fake mode to the app's services as AppKit hands it, opens in a Quick window, and the browser window is as it was. No test makes a search.

## 6. Decisions

Recommendations, put to the owner in 000 §11.1 and built on until they say otherwise.

| # | Decision | Recommended | Not chosen |
|---|---|---|---|
| D1 | One service or two | Two: "Open in WebTiger", 107's rule, and "Search With WebTiger", 028's. Selected words with an address among them can be searched for all the same | One, with 107's rule; "Search With WebTiger" alone |
| D2 | Where each is offered | "Open in WebTiger" where the selection has an address; "Search With WebTiger" for any text, as Safari's | Both for any text |
| D3 | Whether they are offered at first | Yes: each says where it is offered, as Apple's documents ask | Registered only, until the person turns them on in the system's settings |

## 7. What is not verified

- **The Services menu itself**, in another app. No test may start another app, and none was tried by hand: a build for tests is not where a person's apps are. That the services are offered at first (§3.1), which selections the system finds an address in, and how soon a new install's services are listed, are from Apple's documents, not seen.
- **AppKit's own call** of the object, and its starting the app for a service: the suite hands the object a pasteboard as AppKit does, from inside the app.
- **The iPhone and the iPad:** not built (§2).

## 8. Done checklist

- [ ] The owner's word on §6.
- [x] The words, `project.yml` and the strings tool's check.
- [x] The app's object, the two asks, and fake mode's.
- [x] Unit tests, the strings tool's test, and the Mac's UI test. Thirty-five mutants, each caught by the test meant for it: 26 of the app's part, against the three Swift suites on the Mac, and 9 of the strings tool's check, against its own tests. One survived a first run (fake mode asking the session itself where it hands the services' asks to AppKit's object), and a test of fake mode with no object given, when nothing is asked, was added for it; the strings tool's nine were run again from the tool's own folder, after a first run that had not built them. And 2 of the app's launch, against the Mac's UI test, each caught.
- [x] 000's W7 paragraph and §11.1, 001, 103's list of asks, and fake mode's in the repository's notes for contributors.
- [x] The gate: gate 140, on 2026-12-08, every stage on its first run: `lint`, `core` (1335, and the strings tool's 34, 4 of them new), `unit` (715 on the Mac, 8 new), `build`, the Mac's UI suite (119, 1 new), `ios` (680 on the iPhone simulator, 2 new), the iPhone's UI suite (89), `android` (806 and 45 on the JVM, the 45 as Gradle's cache had them from a run before the commit over the same inputs) and `android-device` (295 on the emulator).
