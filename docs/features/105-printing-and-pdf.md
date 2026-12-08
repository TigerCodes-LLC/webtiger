# 105 — Printing a page, and saving it as a PDF (W7)

| | |
|---|---|
| **Status** | **The core and the contract built (step 1); Apple's adapter and commands built (step 2).** The core says which page may be printed, names the job and the file, makes a PDF a download, and honours a page's own asks within §3.4's limits (contract 1.90). On Apple's systems a page's `print()` is said to the core, a print is shown with the system's panel (in fake mode, said to have been closed at once), and a page is saved as a PDF: Save as PDF and Print… are at the foot of the Mac's File menu (⌘P), and in the command bar on the Mac, the iPhone and the iPad (⌘P on an iPad's keyboard). Android answers the core's two host requests with `host.unsupported` until its step. The recommendations of §6 are put to the owner in 000 §11.1, and built on until they say otherwise. |
| **Phase** | W7 of [000](000-master-plan.md) §9: "print and PDF". [016](016-page-dialogs.md) §2 left printing for later; [034](034-the-macs-menus.md) §2 lists print among the commands there were not yet |
| **Builds on** | [013](013-downloads.md): a file's name, the place downloads go, their records and their list. [016](016-page-dialogs.md): what a page asks of the person, and when it is shown. [006](006-new-windows.md): a page that closes the tab it opened. [037](037-private-windows.md): what a private window keeps. [084](084-split-view.md): the page that has the focus. [048](048-the-command-bar.md): the command bar |
| **Last updated** | 2026-12-07 |

## 1. User story

On my Mac I press ⌘P on my bank's statement, and the system's print panel comes down from the window's title bar: I print it, or keep it as a PDF from the panel's own menu. On an airline's page I press "Print boarding pass", and the same panel comes. Save as PDF, in the File menu, puts the page in my Downloads, in pages, named by its title, and it is in the Downloads list as anything I download is. On my iPhone, "print" typed in the field at the top offers Print and Save as PDF. On my Android phone, Print… opens the system's printing, where "Save as PDF" is one of the printers.

## 2. What is in it, and what is not

In it:

- **The person's two commands,** Print… and Save as PDF, for the page the window shows: over a Site, its Preview's page while there is one, as zoom and Find are the Preview's ([100](100-preview.md) D9). On a Mac, in the File menu (⌘P for Print…) and the command bar ([048](048-the-command-bar.md)); on the iPhone and the iPad, in the command bar, since a phone's row of buttons has no room for two more; on Android, Print… in the menu and the command bar, and the system's printing saves a PDF itself (§3.6).
- **A page's own `window.print()`,** which neither engine acts on for an app (§3.4), honoured within limits.
- **The core decides** which page may be printed, the names of the job and of the file, and which of a page's asks are honoured.

Not in it:

- **A print preview of WebTiger's own,** and choices beyond the system's panel. Page ranges, copies and paper are the panel's. Headers and footers are not printed, and nor are backgrounds: WebKit's `shouldPrintBackgrounds` keeps its default, which is Safari's.
- **A frame printed alone.** The engines' public interfaces print the whole page: a frame's ask, where it is honoured, prints the page it is in.
- **On Android, Save as PDF as a command of its own.** The WebView gives its pages to the system's printing and to nothing else through a public interface (§3.6).
- **Several tabs at once, or a selection.**
- **Windows.** No code is written for it until it can be built there.

## 3. The design

### 3.1 What may be printed

- **A page of the web that has committed:** an `http` or `https` page, once the address field shows it as the page's ([001](001-foundations.md): the address field never lies). Not a tab with no page yet, nor a page that is not the web's (`about:blank`), nor anything the app draws in a page's place: a failure, a certificate's error ([021](021-certificate-errors.md)), a page whose renderer has gone. Nor a tab asleep, or on its way back from a sleep ([053](053-sleeping-tabs.md), [059](059-a-sleeping-tabs-picture.md)): no page has committed in its web view yet, whatever its picture shows.
- **While it is still loading,** as Safari and Chrome allow: the engine prints what is there.
- **The page the window shows:** its tab in front; in split view, the page that has the focus, as ⌘L and ⌘F take it; over a Site, its Preview's page while there is one ([100](100-preview.md) D9: what is done to a page is done to the page in sight), and the Site's page again once the Preview is gone; in a Quick window ([101](101-the-quick-window.md)), its one page.
- **One at a time in a window, and a page one job at a time.** While a print, or a PDF being made, is open in a window, the commands there are refused (`print.busy`), and a page's ask is dropped. A tab moved to another window while its page is printed ([097](097-a-tab-moved-to-another-window.md); with the same logins its page goes with it, alive) is not printed there until that print is closed: a WebView prints one job at a time (§3.6), and no engine is asked for two of one page. The window it is in says when it may be. A print ends when the shell says its panel was closed (`PrintEnded`), a PDF when its download ends; and either when its page's tab is closed meanwhile, or loses its web view (moved to a Space of other logins, [090](090-a-tab-moved-to-another-space.md)), which leaves the window free to print.
- **Said in the window's snapshot:** whether the page the window shows may be printed now (`printable`), so that a shell makes its commands unavailable without asking. Asked all the same, the core refuses with `print.no_page`, or `print.busy`.

### 3.2 The names

- **The job's name,** which the system shows in its panel and keeps in its list of jobs, is the page's title as its tab shows it; where it has none, its site (the registrable domain). Never the whole address: an address can hold what a person typed, or a token.
- **In a private window, the job has no name of the page's** (decision D3): the system keeps a list of what it printed, and a private window must not add a page's title to it. The shell names the job with a word of its own, "WebTiger".
- **The PDF's file** is named by the page as the job is, in a private window too: the person saves the file, as they save any file in one, and keeps it or not; what D3 keeps a private page's title from is the system's own list. The name is made safe by 013 §4's rules (`page_file_name` in `wt-core`): a slash in a title is no folder, and is kept as a dash; it ends `.pdf`, unless it ends so already (a PDF's own page is titled by its file); where nothing of the title is left, it is named as a download with nothing suggested is. Where a file of that name is there already, the shell adds " (2)", as for a download.

### 3.3 Save as PDF is a download

The core writes a download's record, as 013 does for a file a page offers: named as §3.2 says, of kind `application/pdf`, from the page's site, in the list of the window's login set (a private window's in its own list, in memory, never written: 037). The download is named by the shell, as every download is (its own number, given in the request), and the core asks the shell to save the page as that file (`SavePdf`). The shell has its engine lay the page out in pages, as for printing, on the system's paper (A4 or US Letter, as the system says), writes the PDF into the system's place for downloads (in fake mode, a folder of the engine's own among the temporary files, as 013's are), and says how it ended as for any download: `DownloadFinished`, with the name it was saved under, or `DownloadFailed`, with a code. The person finds it in Downloads, opens it from there ([030](030-open-a-download.md)), and takes it off the list as any other. Its row says no size, as a download's whose site said none: the core takes a download's size from what is said as it starts, and a PDF has said nothing then.

The person asked for it: nobody is asked whether the site may download ([015](015-first-download.md)), and no page's limit of a download a second counts it ([013](013-downloads.md) §2), as for a file chosen in a menu ([022](022-context-menus.md) §3). A name of the shell's that is of a download it has already asked about, coming or waiting for the person, is refused (`download.exists`). Where the shell cannot begin, the download ends as failed, and the request is refused with the shell's code.

### 3.4 A page's own print()

Neither engine does anything with a page's `window.print()` for an app, through its public interfaces. WebKit hands it to a delegate method that is not public, and an app's `WKUIDelegate` has nothing for it. Android's guide to printing says that a page's script cannot start printing. So each adapter adds a script, at the start of every document and in the page's own world, that makes `window.print` a function asking the shell; the engine says so to the core (`PrintAsked`), with the origin of the frame that asked and whether it is the page's top frame. Nothing new is given to a page: it could always ask, by calling `print()`.

The core honours an ask, by asking the shell for its panel as Print… does, only when all of these hold:

1. **The tab is the one its window shows** (in front, or the focused page of a split): the person sees the page that asked. A tab behind is not kept waiting, as its dialogs are (016): its ask is dropped.
2. **The ask is from the page's top frame, or from a frame of the page's own site.** Never from a frame of another site (an advertisement's), nor from an origin that is no site's (a sandboxed frame, which HTML forbids to print without `allow-modals`). The origin the engine says must be of the page's site, scheme and all (`https://cdn.example.com` for a page of `https://www.example.com`; not `http://www.example.com`): a top frame's is the page's own, unless the ask is of a page that has gone.
3. **Nothing else is open in the window:** no print, no PDF being made, and nothing a page asks the person ([014](014-permissions.md)'s prompts, [016](016-page-dialogs.md)'s dialogs, [017](017-http-sign-in.md)'s sign-ins) in any page the window draws: the other panes of a split, and a Preview.
4. **The page has not asked too often.** After a page's first ask, each must come a while after the last print it asked for was closed: 2 seconds for its second, third and fourth, then 4, 8 and 16, and 32 from then on. The count begins again when the person prints, whoever asked for the panel. A print the person asked for themselves, closed without printing, changes nothing of the page's count or its wait. These are Chromium's waits, kept for the same reason (a page that asks in a loop must leave the person time to leave it); here they are measured from the panel's closing rather than from the ask, since a page's `print()` here does not wait for the panel (below), and begun again by another page as well.

A dropped ask is said to nobody: the page is not told, and nothing of it is logged. Nor is it counted: only the asks honoured are, as in Chromium, so a page that asks in a tight loop has the panel at each wait's end, not at a wait made longer by every ask.

**`print()` returns at once.** In a browser it waits until the panel is closed; an adapter's script cannot make a page wait. Two things follow:

- **A page that closes itself after asking** (`print(); close();`, common in a receipt opened in a window of its own) is closed only when its print is done: the core holds the close (006) until the shell says the panel was closed, and, while its PDF is made, until the PDF's download ends; in whichever window its tab is by then. A tab moved meanwhile to a Space of other logins arrives there asleep, with nothing of the page that asked, and is not closed.
- **A page that changes itself just after asking** (a class put on for printing, and taken off on the next line) is printed as it is when the engine lays it out. Not mended; said in §8.

### 3.5 On Apple's systems

- **Both:** each command can be chosen where the core says the page the window shows may be printed now (`WindowSnapshot.printable`), and is grey, or not offered, otherwise. A refusal is not said, as the window says nothing of a refused command elsewhere: wherever the core would refuse one it cannot be chosen, so a refusal is a moment's difference, and the system's panel not shown. A PDF the core could not begin is in Downloads as failed, with its reason in the words downloads have.
- **A Mac:** Save as PDF and Print… (⌘P) at the foot of the File menu, as Safari has them, in the place of the system's own Page Setup… and Print…; and in the command bar. Print… runs WebKit's print operation for the web view (`printOperation(with:)`), on the system's print settings, as a sheet on the window (`runModal(for:…)`), which says when it is closed and whether it printed. The operation's view is given the web view's frame before it runs: without it the view has none, and on macOS 26 the app is stopped there (thread 811901 of Apple's developer forums, where an Apple engineer suggested it, and it mended the stop). Save as PDF runs the same operation told to save to the file (`jobDisposition` `.save`, with its address), with neither the print panel nor the progress panel shown. An operation that runs (one with no panel at once, one with its panel once Print is pressed) runs on a thread of its own, and says on that thread that it is done: the adapter takes what it says to the main actor, where its own state is kept. Said there unmoved, Swift's check of isolation stops the app; the adapter suite found it the first time it saved a PDF.
- **The iPhone and the iPad:** Print and Save as PDF in the command bar, and ⌘P on an iPad's keyboard, as on a Mac. Print hands the web view's print formatter (`viewPrintFormatter()`) to the system's printing (`UIPrintInteractionController`), shown from the button on an iPad and as a sheet on an iPhone. Save as PDF draws the same formatter page by page (`UIPrintPageRenderer`) into a PDF (`UIGraphicsPDFRenderer`), with a margin of half an inch all round. The system says no paper of its own there, as a Mac's printing does: the PDF is on US Letter in the regions that use it, as the Unicode locale data (CLDR) has them and the system's ICU says (Belize, Canada, Chile, Colombia, Costa Rica, El Salvador, Guatemala, Mexico, Nicaragua, Panama, the Philippines, Puerto Rico, the United States and Venezuela), and on A4 everywhere else.
- **A page's print():** two scripts in every frame, at the start of every document. In the page's world, where the page calls it, `print` is a function (named `print`, taking nothing, giving nothing back) that fires an event at the frame's window. In a world of the adapter's own, which a page's scripts cannot see, a script hears that event and tells the adapter's message handler. The page is given no handler of the adapter's (`window.webkit` is not there for it), and firing the event itself asks as `print()` does. The frame's origin, and whether it is the top frame, are WebKit's (`WKFrameInfo`): for a document with no origin of its own, a sandboxed frame's, WebKit gives none, and the adapter says `null`.

### 3.6 On Android

- **Print…** hands the WebView's print adapter (`createPrintDocumentAdapter(jobName)`) to the system's printing (`PrintManager.print`), which offers "Save as PDF" among its printers. The WebView is kept until the job is made, as Android's guide asks, and a WebView prints one job at a time.
- **No Save as PDF of WebTiger's own.** The adapter's pages are written only through callbacks whose makers are hidden from apps; no private interface is used.
- **When the system's printing is done** is not said to an app: the shell says the print closed when the app's window is in front again, with the job's state as `PrintJob` gives it.
- **A page's print():** a web message listener (`WebViewCompat.addWebMessageListener`) and a script at the start of every document (`addDocumentStartJavaScript`), as the adapter already hears which link a person pressed. A WebView without them leaves a page's `print()` doing nothing, as it does today.

### 3.7 Fake mode

No test may put a dialog of the system's on the screen, or start another app: the print panel and the system's printing on Apple's systems are such dialogs, and Android's printing is another app. So **fake mode never shows them.** Print… and an honoured ask are answered by the shell at once, as a panel shown (`Ack`) and closed without printing (`PrintEnded`, not printed). The UI suites test the commands and Save as PDF from end to end; the adapter suite tests Print's operation itself, run to a file with no panel; the panels are seen by hand (§8). Save as PDF in fake mode writes into fake mode's folder for downloads, as any download does there.

## 4. The contract

Contract 1.90, adding only:

| What | Kind | What it carries |
|---|---|---|
| `PrintPage` | Request | `tab_id`. The core asks for the panel (`ShowPrint`), and nothing else is printed in the window until the shell says it was closed. Answered `Ack` once the panel is shown, or with the shell's code where it could not be; refused: `print.no_page`, `print.busy`, `tab.unknown` |
| `SavePageAsPdf` | Request | `tab_id`, and `download_id`: the shell's own name for the download it will be, as in `DownloadRequested` (013). The core writes the download's record and asks for the file (`SavePdf`). Answered `Ack` once the shell has begun, or with its code where it could not (the download then ends as failed); refused as `PrintPage` is, and `download.exists` |
| `ShowPrint` | Host request | `web_view_id`, `job_name` (redacted; empty in a private window). Answered `Ack` once the panel is shown, or `print.failed`; its closing is an event |
| `SavePdf` | Host request | `download_id`, `web_view_id`, `file_name` (redacted). Answered `Ack` once begun; it ends as a download does, with `DownloadFinished` or `DownloadFailed` |
| `PrintAsked` | Engine event | `origin` (redacted), and whether the frame that asked is the page's top frame (`top_frame`). Its web view is the event's |
| `PrintEnded` | Engine event | `printed`: the panel `ShowPrint` asked for was closed, the page printed or not. Its web view is the event's, said even where it has been destroyed since |
| `WindowSnapshot.printable` | Field | Whether the page the window shows may be printed now |

Changed from the design as it stood before it was built: `ShowPrint` was to be answered when the panel was closed. The core gives every host request thirty seconds (`HOST_TIMEOUT`), since a shell that is alive answers in milliseconds, and a person may leave a panel open for as long as they like; so the panel's closing is an event of its own, as a download's end is.

## 5. In what order

1. **The core and the contract:** the rules of §3.1–§3.4, tested headless through `FakeShell`.
2. **Apple's adapter:** the print operation, the PDF and a page's ask, in the adapter suite on the Mac and the iPhone simulator; then the Mac's commands, then the iPhone's and the iPad's, each with its UI tests.
3. **Android:** the adapter, the menu and the command bar, with the device suite.

## 6. Decisions

| # | Question | Recommended | Other choices |
|---|---|---|---|
| D1 | Where Save as PDF puts the file | In Downloads, as a download, without asking: one place, one list, and no dialog of the system's. On a Mac, the print panel's own PDF menu still asks where | The system's save panel on a Mac and its picker on an iPhone, for every PDF |
| D2 | A page's `print()` | Honoured, within the four conditions of §3.4 | Never, as today; or only just after a press in the page, which cannot be known: the script runs in the page's world, where the page can say anything |
| D3 | A private window's job's name | "WebTiger", never the page's title | The title, as in an ordinary window |
| D4 | Save as PDF on Android | Through the system's printing only, whose printers include "Save as PDF" | None other exists without hidden interfaces |
| D5 | An ask from a frame of another site | Dropped: an advertisement's frame cannot bring the panel | Honoured, the whole page printed |
| D6 | A page that is still loading | May be printed | Refused until it has loaded |
| D7 | A PDF saved from a private window (chosen while building) | Named by the page's title, as in any other: the person keeps the file or not, as any file saved in one; D3 keeps the title from the system's list only | Named "WebTiger", as its job is |
| D8 | A Preview's page (chosen while building) | Printed while it is shown, as zoom and Find are its own (100 D9) | Printed only once kept as a tab, as this design had it |

## 7. Tests

Steps 1 and 2's, built; Android's planned.

- **The core** (`Core/crates/wt-app/tests/print.rs`, 26, through `FakeShell`): a page of the web in front is printed with the system's panel, one thing at a time (a second print and a PDF refused `print.busy` while it is open; free again once it is closed, printed or not); what is no committed page of the web may not be printed (an empty tab, a failed load over a page, a certificate's error, a tab there is none of); nor a page that is not the web's (`about:blank`), nor one whose renderer has gone; nor a tab asleep, or on its way back from a sleep with the shell slow to begin, until its page arrives; a page still loading may be, and a tab behind may not; of a split the page in use, and not the other; over a Site its Preview's page, and the Site's once the Preview is closed; a Quick window's one page; a tab closed while its page is printed leaves its window free; a tab moved to another window while its page is printed is not printed there, by the person or at its own ask, until that print is closed, and the window it is in then says it may be, with nothing more asked of it; a panel that cannot be shown is said (`print.failed`), and nothing is printing. The names: the title, trimmed, or the site where there is none, never the address; nothing in a private window. Save as PDF: a download of `application/pdf` from the page, named by its title, coming while it is made and nothing else printed meanwhile, ended as the shell says (finished under the shell's name, or failed); a private window's on its own list; one the shell cannot begin ends as failed; a name of a download coming, or waiting for the person, is refused. A page's asks: from its top frame and a frame of its own site, and never another site's, no site's, the site's in the clear, or a host that only ends like the page's; only from the page the window shows, with nothing else open (the person's print, a dialog in the page, in a split's other pane, in a Preview); the waits, from the panel's closing, to the millisecond (2, 2, 2, 4, 8, 16, 32, then 32 again); dropped asks not counted; the count begun again by a print and by another page; the person's own print holding up nothing; a close held while its print is open, and while its PDF is made, and in another window than the print's where its tab has gone there meanwhile; a page moved to other logins meanwhile not closed; an ask whose panel cannot be shown leaving the window free, and counted.
- **The core's own** (`print.rs`'s, 1): the waits, by how many asks were honoured. **`wt-core`'s** (1): a page's file's name, by what it is called (`page_file_name`).
- **The core's thread** (`Core/crates/wt-ffi/tests/answered.rs`, 1, through the C ABI): what the core changed once a shell answered is published at once, with nothing else sent. Before this step the thread published at the next message only, and the test failed so (it waits ten seconds): what waited on an answer ran after the thread had published. The thread now lets it run first (`yield_now` before it publishes), and the test passes in milliseconds; twenty runs in a row passed.
- **Mutants** (step 1's, on 2026-12-07): 50 changes to its code, one at a time, each against the tests that should see it (the printing tests and `print.rs`'s own; `wt-core`'s for the file's name; `answered.rs` for the thread). 49 were caught; the compiler would have refused one more as first written, and it was written again so that it compiled. The one that lived notes no time at an honoured ask: the panel's closing notes one before any ask is weighed again, so no test can tell. It is kept so that a page whose print ended unseen is not shut out. One had lived once a page was printed one job at a time (the window's own rule, which the page's hid where both were of one page), and a test was added for it: another page brought in front in a window while one is printed.
- **The adapter suite** (`Packages/Tests/WTWebKitTests/WebKitPrintTests.swift`, 12 on the Mac and 12 on the iPhone simulator, one of each its system's own; real WebKit, against `/prints` and `/long` of the test site):
  - **A page's asks:** its `print()` from its top frame, from a frame of its own origin, from one of another (the same server by its other name) and from a sandboxed one, each said with its origin (`null` for the sandboxed one) and whether it is the top frame, and its own button the same; `print` a function of the page's own, named `print`, taking nothing and giving nothing back, with no handler of the adapter's for the page to see.
  - **A print:** with nothing of the system's, answered as shown and said to have been closed without printing; one for a web view there is none of refused.
  - **A page saved as a PDF:** answered at once, and ended as a download is, under the core's name; of more than one page, on the system's paper (a Mac's printing's; on the iPhone, the region's), with the page's words as words from its first line to its last (PDFKit reads them). A name that is taken is given the next free one, and the file there is left alone. One the core drops while it is made leaves nothing, and is said no more of. One for a web view there is none of is refused, with nothing held. On a Mac, a page in no window is refused (`print.failed`), with nothing held; on the iPhone, the paper of a few regions (US Letter in the United States, Canada, Mexico and the Philippines; A4 in Britain, Germany and Japan, and where the system names no region).
  - **What no page can be made to do at will,** through the adapter's own bookkeeping: a PDF not made, or said to be made and not there, is said to be a file that could not be saved (`download.disk`), with nothing of it kept; two of one name at once are given two places; a download that is being made is not begun again, and one asked for under its name is refused (`download.failed`).
  - **Broken on the Mac** eight ways for the asks and the panel (the page's script in the top frame only, every ask said to be the top frame's, no `null` for a document with no origin, the adapter's own script silent, a page left unheard, no closing said, another code for an unknown web view, printed said for not printed) and thirteen for the PDF (a page in no window let through; what was not begun held; a drop forgotten; a PDF not made, or not there, kept; what was written of one not removed; another code for a file not saved, for an unknown web view, for a download in use, for a PDF not begun; the name it was saved under not said; a name being made given twice; a download begun twice): all caught. Not on the iPhone simulator, where one of the first eight would show the system's printing. None changed where a PDF goes, or that it is saved: without them the job would go to the Mac's printer, or open a panel. On the iPhone simulator, broken two ways for the paper (the United States left out of US Letter; A4 made US Letter): both caught.
- **The adapter suite on Android, planned** (on a device): each ask reaches the listener; the print adapter is made for the job's name, with the system's printing never opened.
- **The window's model** (`Packages/Tests/WTUITests/PrintModelTests.swift`, 3, against `ScriptedCore`): the commands ask nothing where the core says the page may not be printed, and ask for the tab whose page the window shows, the Preview's while there is one; each PDF is a download of its own number, from the engine's one count; the command bar offers Save as PDF and Print…, in the File menu's order, where the page may be printed, and neither otherwise.
- **The UI suites, Apple's** (`Apps/WebTiger/UITests/PrintTests.swift`, 3 on the Mac and 1 on the iPhone simulator, in fake mode, with the real core and the real engine): Save as PDF and Print… from the command bar, the PDF in Downloads under the page's title and finished, the page still the page, and no panel; on a Mac, Save as PDF from the File menu, the same; ⌘P showing nothing, and Print… to be chosen again once the core was told the panel closed; both grey for an empty tab.
- **The UI suite on Android, planned:** the commands there for a page and unavailable for a new tab; Save as PDF through the system's printing, which fake mode does not open.
- **The words:** the commands' two (`print.print`, `print.save_pdf`), one line each in `Localization/strings.json`. No `error.print.*`: no shell says a refused print (§3.5), and a PDF that failed says why in Downloads, in the words downloads have.

## 8. What is not verified

- **Android:** prints nothing yet (step 3).
- **⌘P on an iPad's keyboard:** written, and run by no test: the iPad is not in the gate.
- **The system's panels and printing,** on every system: seen by hand, never by a test. On Apple's systems the code that shows them is written (the Mac's sheet, the iPhone's and the iPad's printing), and no test runs it; it has not been seen by hand yet.
- **A real printer.**
- **A page that changes itself just after asking** (§3.4).
- **Android's printing on a phone,** and on any WebView but the emulator's.

## 9. Done checklist

- [ ] The owner's word on §6.
- [x] The core and the contract (step 1): contract 1.90; `print.rs` in `wt-app`, the model's rules, the PDF as a download, the core thread's publishing after an answer; 26 + 3 tests; 50 mutants.
- [x] Apple's adapter, the Mac, the iPhone and the iPad (step 2): a page's asks, the system's panels, the PDF as a download; the commands in the Mac's File menu, the command bar and an iPad's keyboard; 12 + 12 adapter tests, 3 of the model's, 3 + 1 UI tests; 23 mutants.
- [ ] Android (step 3).
- [ ] The gate over each step. Step 1's, gate 133, on 2026-12-07 and 2026-12-08: every stage of `Tools/test.sh all` green, and `android-device`: `lint`, `core` (1318, 29 of them new, and the strings tool's 30), `unit` (684 on the Mac), `build`, the Mac's UI suite (112; it ran twice, the first time failing one test whose click on a window landed on the edge of another app's window floating over the screen, which XCUITest named; that test then passed alone, and the whole suite again), `ios` (658 on the iPhone simulator), the iPhone's UI suite (87), `android` (783 and 45 on the JVM) and `android-device` (288 on the emulator). Step 2's, gate 134, on 2026-12-08, every stage on its first run: `lint`, `core` (1318, and the strings tool's 30), `unit` (699 on the Mac, 15 of them new), `build`, the Mac's UI suite (115, 3 new), `ios` (673 on the iPhone simulator, 15 new), the iPhone's UI suite (88, 1 new), `android` (783 and 45 on the JVM) and `android-device` (288 on the emulator).
- [ ] 000's W7 paragraph and 001, as each step is built (step 1's written).
