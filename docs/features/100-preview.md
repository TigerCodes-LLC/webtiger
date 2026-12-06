# 100 — Preview: a link from a Site opens over it (W7)

| | |
|---|---|
| **Status** | **Built: the core (step 1) and the Mac (step 2).** The core says which link opens a Preview and which goes back out of one (the fast path's `wt_nav_preview`), opens the Preview as a tab of its own, keeps it as a tab of the row or closes it, and closes it when it is a look no longer (contract 1.88). On a Mac, WebKit's adapter asks the question and says what it is told, and the window draws the Preview in a panel over the Site, with "Open as Tab" (⌘O) and "Close Preview" (Esc). The iPad, the iPhone and Android draw none yet, and ask nothing: there a Site's links go where they lead, as before (§8). |
| **Phase** | W7 of [000](000-master-plan.md) §9: "Preview". 000 §6.2: "A link clicked in a Site opens over it; one key keeps it as a tab, another dismisses it." It is what Arc calls Peek (000 §3) |
| **Contract** | 1.88: the fast path's question, two events, a window's Preview, and two requests (§4) |
| **Builds on** | [039](039-sites.md): a Site, its home, and a Site away from it. [042](042-favourites.md): Favourites. [018](018-link-in-new-tab.md): a link in a tab of its own, and where that tab goes. [068](068-link-cleaning.md), [072](072-whose-navigation-it-is.md) and [073](073-the-frame-a-link-is-in.md): a link to another site loaded clean, as a page's navigation, held against the document that has it. [006](006-new-windows.md): a web view a tab takes over. [084](084-split-view.md): more than one page drawn in a window |
| **Last updated** | 2026-12-06 |

## 1. User story

My mail is a Site. A message has a link to a shop's page for my order. I press it: the page opens over my mail, which stays where it was, dimmed behind. I read it and press Esc: it is gone, and my mail is as I left it. Another time I want to keep the page: ⌘O, and it is a tab of its own, in front, as it was, loaded once.

## 2. What is in it, and what is not

**In:**

- **A link a person presses in a Site's page, or a Favourite's, that leads to another site, opens in a Preview** over that tab, in its window, where until now the Site would have gone there and been away from its home (039).
- **The Preview:** the page, with its title and its address (once it has committed, as an address is everywhere), that it is loading while it is, a way to keep it as a tab and a way to close it. The tab behind is as it was, dimmed, and takes no press: a press on it closes the Preview.
- **The window's commands for a page act on the Preview while it is shown:** Back, Forward, Reload and Stop, zoom and Find; and the window's bar asks what its page asks (D9). Its links take it on, within the Preview.
- **Kept as a tab:** the Preview's page becomes a tab of the row, in front, with its history, and is not loaded again.
- **Closed:** its page is gone, and is in the history as any page that was shown.
- **Back to the Site:** a Preview whose page goes to the site the link was pressed in (a sign-in that comes back, a link back) closes, and the Site goes there.
- **Every system with a window:** a panel over the page on the Mac, the iPad and Android's wide windows; a sheet on a phone.

**Not in, each with why:**

- **A tab that is no Site:** its links go where they lead, as in any browser. A Preview keeps what was kept where it is (Arc's Peek is for its pinned tabs and Favorites). A Preview of any link, by a key held or a menu's item, is for later.
- **A link opened in a tab or a window of its own** (018, 006): a tab was asked for.
- **A form sent, a page that goes on by its own script, and a frame's link:** none is a link a person pressed. (Android's WebView does not tell a link from a script that a press set off: there, both are taken as a link, §8.)
- **Two Previews at once:** the page behind takes no press while one is shown.
- **A Preview that outlives its look:** it closes when the tab in front changes or loads, when its tab sleeps, at a quit, and when the window closes. Nothing of it is kept.
- **Split view from a Preview** (Arc offers it): later, from a kept tab as now.
- **A private window:** it keeps no Sites (039 D7), and so has no Preview.

## 3. The rule

**When.** A navigation opens a Preview when all of these hold:

1. A person pressed a link that takes the whole page somewhere: the engine says it is a link, pressed, for the page and not a frame, and not a form.
2. The page is a Site's (a Favourite is a Site marked as one, 042), and is no Preview's.
3. The link leads to another site than the page's, as 073 tells a site: another part of the name that someone registered (or another host, where nothing is registered), or the same in the clear where the page is secure, or the other way.
4. The core allows the navigation (`wt_nav_check`), and it is not a link asked for in a tab of its own (⌘ held, 018), which that rule takes first.
5. The shell asked (§4): a shell that has no Preview yet never asks, and its Sites go where their links lead, as now.

The navigation is then refused in the Site's page, which stays where it was, and the shell says so to the core (`PreviewRequested`).

**What a Preview is.** A tab of the core's own (D3): it has a web view of its own, made in the tab's logins, and none of the row's places; it is kept nowhere and is in no list of the Space's tabs. The link is loaded in it as a link to another site is loaded in a tab of its own: without what is there to follow a click from one site to another (068), and as a page's navigation, not the person's own (072). Guard, its switches and every other rule of a page are a page's in that Space. What it shows is in the history, as any page's. The fast path is told which web view is a Site's and which a Preview's, with the site its link was pressed in, as it is told Guard's switches (067): before the shell is asked to make a Preview's web view, so that its first navigation is asked about as a Preview's.

**While it is shown.** The window says its Preview (`WindowSnapshot.preview`), whole, as it says its tab in front. Back, Forward, Reload and Stop are sent with the Preview's own tab, and act on it. So are zoom, Find and the answer to what a page asks (D9): the window's bar asks what the Preview's page asks (a page's message, a sign-in, a permission, a download), and the Site's page keeps what it asks, waiting, until the Preview is gone. A find stops, and its bar closes, when a Preview comes or goes, as when another tab comes in front. On a Mac the keyboard is the Preview's page's while it is shown; closed, it is the Site's page's again, and kept, the kept tab's. The address field and the row are the tab's: anything done there that changes the tab in front, or loads anything in it, closes the Preview first.

**Keeping it** (`KeepPreview`): the Preview becomes a tab of the row, a tab that is no Site, where a link of the tab it came from opened in a tab of its own would go (018), and in front. Its web view, its page and its history go with it; nothing is loaded again. The tab it came from is as it was. Until it is kept, its tab is none of the row's, and cannot be kept as a Site (`tab.unknown`).

**Closing it** (`ClosePreview`): its web view is destroyed. The window shows the tab behind as it was. Nothing is written to the journal of closed tabs: nothing was closed that was ever in the row. A Preview also closes when its tab is no longer in front, when the person sends that tab anywhere (however soon that load ends; what the page behind does by itself does not close it), when the tab sleeps or closes, when the window closes, and at a quit.

**Back to the Site** (D5). In a Preview's page, a navigation of the whole page to the site its link was pressed in, by any means (a link, a script, an address a server sends the load on to), is refused there, and the shell says so (`PreviewCameBack`). The Preview closes, and the tab it came from loads that address, as a page's navigation. The site is the one the link was pressed in, held when the Preview opened.

**A press the core cannot put in a Preview.** The fast path answers from what it was last told, and the core looks again when the shell's report comes. Where the tab can have no Preview by then (it was let go as a Site, has left the front, has a Preview over it already, has no page that committed, or is being sent somewhere by the person), the link is loaded in the tab, where it would have gone without Preview, held against the document that had it (072, 073). A Preview over the tab closes first: a press that a shell let through to the page behind (D8) ends the Preview, as a load in its tab does.

## 4. The contract

**1.88.**

- **The fast path's question:** `wt_nav_preview(core, navigation, page_url, out)`, asked by a shell that draws a Preview, for each navigation of the whole page that the core has allowed. Its answer: `WT_PREVIEW_NONE` (load it), `WT_PREVIEW_OPEN` (a link to another site, pressed in a Site's page: refuse it, and report `PreviewRequested`) or `WT_PREVIEW_BACK` (in a Preview's page, to the site its link was pressed in: refuse it, and report `PreviewCameBack`). `page_url` is the page's own address, as the engine has it, as `wt_nav_clean` takes it (074). On any error `NONE`: a Preview that fails must not stop a page. Android's `CoreLibrary.navPreview`.
- **Two engine events:** `PreviewRequested { url, from }` and `PreviewCameBack { url }`, each address redacted.
- **A window's Preview:** `WindowSnapshot.preview`, a `TabView` (the tab in front's own message): its tab, its web view, its title and address, loading, and the ways back and forward. Absent where there is none.
- **Two requests:** `KeepPreview { window_id }` and `ClosePreview { window_id }`, each answered with Ack, also where the window has no Preview (nothing happens), or `window.unknown`.

Nothing is added to the store.

## 5. In what order

1. **The core:** the rule, the Preview as a tab of the core's own, keeping and closing it, coming back; the fast path's question; contract 1.88.
2. **The Mac:** WebKit's adapter asks the question and reports what it is told; the panel, its buttons, its keys and the menus' items.
3. **The iPad and the iPhone:** the panel on the iPad's wide windows, the sheet on a phone.
4. **Android:** the adapter asks the question; the panel on a wide window, the sheet on a phone; the keys.
5. **The gate.**

## 6. Decisions

**All of these are recommendations.** The first column is the recommendation.

| # | Recommendation | Why | Other ways |
|---|---|---|---|
| D1 | A Site's and a Favourite's links alone | What was kept stays where it is; a tab that is no Site goes where its links lead, as in every browser | Every tab's links to another site; any link with a key held |
| D2 | A link to another site, as 073 tells one | A link within the site is the Site at work (another message, another card of the board); another site's page is what is looked at and left | By the Site's home, not the page; any link at all |
| D3 | The Preview a tab of the core's own, with no place in the row and kept nowhere | Back, Forward, Reload, Stop, loading, history and a page's questions are a tab's already, by its id; nothing new is kept | A web view of the window's, with requests of its own |
| D4 | "Open as Tab", ⌘O (Ctrl+O on Android, a button everywhere); "Close Preview", Esc (a button; a press on the page behind; a phone's sheet swiped down) | The two keys 000 §6.2 asks for; ⌘O opens nothing else in WebTiger, which opens no files | ⌘↩ for the first |
| D5 | A Preview comes back to its Site when its page goes to the site the link was pressed in | A sign-in begun in a Site, and a link back, end in the Site, signed in, and not in a page over it | The Preview goes there itself |
| D6 | One Preview, over the tab it came from, closed by whatever changes or loads that tab, by sleep, by a quit and by the window's close | A Preview is a look, not a place: there is nothing in it to come back to | Kept with its tab until closed |
| D7 | A panel over the page on the Mac, the iPad and Android's wide windows; a sheet on a phone | A phone has no room round a panel, and a sheet is how each system shows a page over another | A sheet everywhere |
| D8 | The page behind takes no press while a Preview is shown: a press on it closes the Preview | One look at a time; two pages to press is two places | A press acts on the page behind and closes the Preview |
| D9 | While a Preview is shown, zoom, Find and the window's bar for what a page asks are the Preview's, as Back, Forward, Reload and Stop are | One look at a time (D8): what is done to a page, and what is asked, are of the page in sight; and the bars are not drawn over by the Preview | They are the tab's, behind the Preview |

## 7. Tests

- **The rule** (`Core/crates/wt-core/src/preview.rs`, six): in a Site's page, a link a person pressed to another site opens a Preview (another registered name; the same name in the clear; a name of this device and an address by its number, each a site of its own), and one within the site does not, whatever its host; a frame's, one with no press, and a form's or a script's, none; a web view that is neither a Site's nor a Preview's, none; an address that is not of the web's, and a page that has none, none; in a Preview's page, the whole page sent to the site its link was pressed in, by that scheme and by any means, back; to another site, to the same in the clear, and a frame's, not.
- **The core** (`Core/crates/wt-app/tests/preview.rs`, eighteen, through `FakeShell`): a Site's link to another site opens a Preview, and the Site is as it was, in front, the row's one tab; the Preview a tab of its own, with a web view of its own made in the Site's logins, sent to the link as a page's navigation, and no Site; a Favourite's link too; a link within the site loaded in the Site as its own navigation, one from a tab that is no Site loaded there as a page's, and one whose document was not said held to lead elsewhere; the link loaded clean (068); Back, Forward, Reload and Stop sent to the Preview's web view, and none to the Site's; what the Preview's page says shown in the Preview and answered for its tab, not in the moment it appeared, and the page told; what the Site's page says meanwhile kept in the Site, not to be answered while the Preview is over it, and before the person from the moment the Preview has gone; kept, a tab after the Site, in front, with its web view and its page, nothing loaded again, and the Site where it was; closed, its web view destroyed, the Site in front, and nothing in the journal; closed by another tab chosen, by an address the person sends the Site to, by its own tab closed (and not the Site), and by the Site closed; gone with its window; its page going back to the Site's site loaded in the Site, as a page's navigation, and the Preview closed, and the same said of a web view that is no Preview's, nothing; `KeepPreview` and `ClosePreview` with no Preview, nothing, and of a window there is not, `window.unknown`; its tab not kept as a Site until it is kept as a tab; a second press reported from the Site loaded there, and the Preview closed; a press from a Site that is not in front loaded there, and no Preview made; not asleep after an hour shown; the fast path told which web view is a Site's and which a Preview's, the Preview's before its web view is asked for, and neither once it is closed or the Site let go; and nothing of it there after a quit.
- **The fast path** (`Core/crates/wt-ffi/tests/preview.rs`, three, through the C ABI of a real core): `wt_nav_preview` answers OPEN for a link pressed in a Site's page to another site, and NONE within the site, for a frame, with no press, for a form or a script, and in a web view the core has said nothing of; in a Preview's page, BACK to the site its link was pressed in, with a press or none, and NONE to another site and for a frame; and NONE on an address that is not UTF-8, a NULL navigation, a NULL page with a length, a page of no address, a NULL answer, and no core, or one stopped. Android's `navPreview` (`CoreLibraryTest`, on the JVM, in a test that was there): NONE with no core, for a web view the core has said nothing of, and for flags that cannot be flags.
- **WebKit's adapter suite** (`Packages/Tests/WTWebKitTests/WebKitPreviewTests.swift`, six, against real WebKit and the test site, with a core whose answers the test scripts; on the Mac and on the iPhone, whose window draws no Preview yet but whose adapter is the same): a link pressed to another host, which the core says goes to a Preview, refused there and said, with the origin of the document that had it, and asked about as a link a person pressed, with the page's address; the page stays where it is, nothing is asked of the link's host, and nothing is begun or ended; a link within the site, of which the core says nothing, loaded, and asked about once, as a link; a form sent by a press and a script's navigation asked about as no link, the form with the press and the script without; an address a server sends a page on to, which the core says goes back, refused and said, asked about with no press and as no link, and nothing of it asked for or committed; a link that opens a window of its own, and a frame's navigation (the frame's page loading, and on a Mac its link pressed, sending the frame on), not asked about; and where the shell draws no Preview, nothing asked, and the link goes where it leads.
- **The Swift client** (`Packages/Tests/WTCoreClientTests/NativeCorePreviewTests.swift`, one, through the C ABI of a real core, as the adapter asks): in a Site's page, a link pressed to another site goes to a Preview, and the same sent by a form or a script, or a link within the site, does not; in the Preview's page, sent back to the Site's site with no press and no link, it goes back, and elsewhere it does not; and a stopped core says none.
- **The window's model** (`Packages/Tests/WTUITests/PreviewModelTests.swift`, four, against a scripted core): the Preview said as the core said it; Back, Stop and Reload sent to the Preview's tab while it is shown, and to the tab in front once it is gone, and the toolbar's Back and Stop the Preview's; its zoom said, and a change asked of its tab; Find in the Preview's page, said as the core says it of that page, and stopped, with its bar closed, when a Preview comes and when it goes; the Preview's question the one shown and answered for its tab, while the Site's page waits behind it, each page waiting or not by what it asks; and the Site's question shown once the Preview is gone; and `KeepPreview` and `ClosePreview` asked for the window, only while there is a Preview.
- **The page's place on a Mac** (`Packages/Tests/WTUITests/WebViewHostTests.swift`, two, with real web views in a window that is never shown): a Preview's page has the keyboard as it comes; a place that goes with the keyboard in its page leaves it to the page in use, and not to a page out of use that comes before it, and leaves a field's keyboard alone; a page shown in the place of one that had the keyboard has it, whether the Preview's place goes before or after (a Preview kept), and not where a field or no view has it.
- **The catalogue** (004): "A Preview over a Site", on the Mac, light and dark.
- **The app's UI tests** (fake mode; `Apps/WebTiger/UITests/PreviewTests.swift`, one, the Mac's): a tab kept as a Site, and its link to another host pressed: a Preview over it, titled as the link's page loaded clean says, with the other host's address, and the Site where it was, the row's one tab; Apple's audit of it; Esc closes it, and the Site is as it was; opened again, a press on the Site behind it, at its edge, closes it, and the Site is not sent anywhere; opened again and kept by ⌘O, a tab in front with the page, two tabs in the row, and the page not loaded again; and from the Site again, kept by the panel's button, a third tab, in front, with the page, not loaded again. The iPhone's sheet is step 3's.
- **Android** (step 4): the JVM through the real core: a Preview opened, kept and closed; on a device, the adapter asks for each link pressed, and a Site's link to another site is refused and reported (a Site a device test keeps is let go again).

**Changed on purpose:** forty-one changes to the rule, the fast path's question, the model's Preview and the app's, against their tests (the rule's, the core's through `FakeShell`, and the fast path's through the C ABI): thirty-eight caught. The rule (a frame's link, one with no press, and a form's opening one; a web view the core said nothing of taken for a Site's; a link within the site opening one, and none leading elsewhere; another site told by its name alone; back by the site alone, whatever its scheme, and back to anywhere); the fast path (the link's flag and the press's not read; OPEN said as NONE, and BACK as OPEN; a page whose address cannot be read taken for no page); the model (a tab that is no Site having one, and a link within the site; a tab not in front having one, for which a test was written after the run; two at once; kept behind its tab, or kept and still over it; never closing by itself; a tab left, and a load the person began, keeping it; the person's loads not counted; a Preview put to sleep; the window not saying it; the fast path not told of a Site, or told that a Preview is one; a closed window leaving its Preview's web view; its tab closed as a tab of the row; its tab kept as a Site); the app (the press lost; a Preview loaded as the person's own navigation; the link loaded with its tail; a press behind it keeping it; a document not said taken for the same site; a closed Preview's web view left; Previews never looked at again). Three were not, and no test can see any of them today: a closed Preview's web view left in the core's map of web views (each look-up through it passes over a tab that is gone, and no number is used twice: it would hold memory, and nothing more); a Site asleep keeping its Preview (no tab in front sleeps, and a Site closed in front brings another forward, which closes the Preview first; the check stays, for a day when a tab in sight can sleep); and, when a Preview comes back, the wait for the shell's answer to the Site's load left out (the load is asked for all the same; the wait only says a load the shell refused, and the fake shell refuses none in a web view it has).

**Changed on purpose, on the Mac (step 2):** thirty-one changes to WebKit's adapter, the Swift client's question, the window's model and the page's place, against their tests (the adapter's suite, the client's through a real core, the model's and the place's): all caught. The adapter (every press taken for a link; the document's origin not said; a Preview not said, and the way back loaded; a frame's navigation, and a link to a window of its own, asked about; asked where no Preview is drawn; the page's address not said); the client (the link's flag and the press's not sent; OPEN and BACK said as NONE); the model (the tab shown under a Preview, and the commands sent to it; kept with no Preview, and closed as kept; the window's Preview not read; a find not stopped when a Preview comes or goes, said of the tab, and asked of it; zoom said of the tab, and asked of it; the tab's question shown, and answered for it; the Site's page waiting as the page shown does, and the Preview's never); the place (the keyboard not given back, given back over a field, and given to a page out of use; not carried to the page that comes, and always carried). And four to the panel and the menu, against the app's UI test on the Mac: Esc no key, a press on the Site behind it doing nothing, ⌘O never on, and the panel's button keeping nothing: all caught.

## 8. What is not verified

**The Mac alone asks.** On a Mac the adapter asks `wt_nav_preview`, and the window draws a panel. The iPad, the iPhone and Android ask nothing yet: there a Site's links go where they lead, as before.

**Not seen on the Mac:**

- **A sign-in that comes back (D5)** from a real site. Only the test site's address that a server sends on has been tried, by the adapter's suite, with a core whose answer the test scripts.
- **A Preview's page that asks something** (a message, a sign-in, a permission, a download) in the app. That the window's bar asks what the Preview's page asks, and answers it for its tab, is the model's tests', against a scripted core.
- **Where the keyboard is, in the app.** It is tested against AppKit, with real web views in a window that is never shown (§7). In the app, Esc closes a Preview just opened by a press in the Site's page (the app's UI test), but no test there asks the window which view has the keyboard.
- **VoiceOver.** Apple's audit has looked at the panel; nobody has used it with VoiceOver. The Site's page behind it is still offered to assistive technologies: it is dimmed, and a press on it closes the Preview.

Known now: Android's WebView says that a navigation followed a press, but not whether a link or a script made it; a script that a press sets off, taking the page to another site, opens a Preview there and not on WebKit. Not known yet: whether Android's WebView asks about an address a server sends a sent form on to, which is how a sign-in comes back (D5); it does not ask about a form itself.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core (step 1): the rule and the fast path's question, the Preview as a tab of the core's own, kept, closed and come back; contract 1.88.
- [x] The gate over the core: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-06: `lint`, `core` (1231, and the strings tool's 24), `unit` (641 on the Mac), `build`, the Mac's UI suite (101), `ios` (617 on the iPhone simulator), the iPhone's UI suite (84), `android` (755 and 43 on the JVM) and `android-device` (273 on the emulator).
- [x] The Mac (step 2): WebKit's adapter asks the question and says what it is told; the panel, its two buttons, Esc and ⌘O, and the File menu's two items; Back, Forward, Reload, Stop, zoom, Find and the window's bar the Preview's while it is shown (D9); the keyboard the Preview's page's, and the Site's again once it has closed.
- [x] The gate over the Mac: every stage of `Tools/test.sh all` green, and `android-device`, on 2026-12-06: `lint`, `core` (1231, and the strings tool's 24), `unit` (654 on the Mac), `build`, the Mac's UI suite (102), `ios` (628 on the iPhone simulator), the iPhone's UI suite (84), `android` (755 and 43 on the JVM) and `android-device` (273 on the emulator).
- [ ] The iPad and the iPhone (step 3).
- [ ] Android (step 4).
- [ ] The gate.
