// Printing a page (105), on WebKit: the system's panel for a web view's page, and what a page's
// own print() asks.
//
// WebKit hands an app nothing of a page's print(): the delegate method it calls is not public,
// and an app's WKUIDelegate has none. So print() is given a body of the adapter's own, in the
// page's world, where the page calls it: it says the page asked, and nothing else. The core
// decides whether the panel is shown (105 §3.4). A page could always ask to be printed; it is
// given nothing more.
import WebKit
import WTContract
#if os(macOS)
    import AppKit
#else
    import UIKit
#endif

/// Whether the engine shows the system's printing (105 §3.7): only where the app gives it. With
/// none, nothing of the system's is shown: a print is answered as a panel shown, and said to
/// have been closed without printing at once, as fake mode has it.
public struct Printing: Sendable {
    let showsTheSystems: Bool

    /// Nothing of the system's: for fake mode, and for the adapter suite.
    public static let none = Printing(showsTheSystems: false)
    /// The system's print panel on a Mac, its printing on an iPhone and an iPad.
    public static let system = Printing(showsTheSystems: true)
}

/// The adapter's ear for a page's own print() (105 §3.4). Two scripts, in every page and every
/// frame. One is in the page's world, where the page calls print(): its print() fires an event at
/// the frame's window, and that is all a page's script can see of it. The other is in a world of
/// the adapter's own, which a page's scripts cannot see or call: it hears the event and says the
/// frame asked. Which frame it is, and its origin, WebKit says: none for a document with no origin
/// of its own, such as a sandboxed frame's (the adapter suite holds it to that).
@MainActor
final class PrintAsks: NSObject, WKScriptMessageHandler {
    static let world = WKContentWorld.world(name: "WebTigerPrint")
    static let name = "asks"
    /// The event the page's print() fires. A page that fires it itself asks as print() does.
    static let event = "webtiger:print"

    static let pagesScript = """
    (function () {
        'use strict';
        window.print = function print() { window.dispatchEvent(new Event('\(event)')); };
    }());
    """

    static let script = """
    (function () {
        'use strict';
        var tell = window.webkit.messageHandlers.\(name);
        window.addEventListener('\(event)', function () { tell.postMessage(null); });
    }());
    """

    /// The page each web view is, to be told what its frames ask. A web view that has gone takes
    /// its own away.
    private let pages = NSMapTable<WKWebView, Page>.weakToWeakObjects()

    /// Puts the scripts, and this ear, in what a web view's pages are given. Web views a page
    /// opens are given the same by the engine.
    func listen(in controller: WKUserContentController) {
        controller.addUserScript(
            WKUserScript(source: Self.pagesScript, injectionTime: .atDocumentStart, forMainFrameOnly: false, in: .page)
        )
        controller.addUserScript(
            WKUserScript(source: Self.script, injectionTime: .atDocumentStart, forMainFrameOnly: false, in: Self.world)
        )
        controller.add(self, contentWorld: Self.world, name: Self.name)
    }

    /// What a page's frames ask is told to that page from now.
    func attend(_ page: Page) {
        pages.setObject(page, forKey: page.webView)
    }

    func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) {
        guard let webView = message.webView, let page = pages.object(forKey: webView) else { return }
        var asked = WTPrintAsked()
        asked.origin = Self.origin(of: message.frameInfo.securityOrigin)
        asked.topFrame = message.frameInfo.isMainFrame
        page.engine?.report(page.id, .printAsked(asked))
    }

    /// The origin of the frame that asked, as the contract writes one; "null" for a document with
    /// no origin of its own, which is no site's.
    static func origin(of who: WKSecurityOrigin) -> String {
        guard !who.protocol.isEmpty, !who.host.isEmpty else { return "null" }
        return Permissions.origin(scheme: who.protocol, host: who.host, port: who.port)
    }
}

/// The system's printing for a page (105 §3.5), as the app gives it to the engine.
@MainActor
final class Printer: NSObject {
    /// Where the closing of a panel is said: the web view, and whether it printed.
    private let ended: @MainActor (UInt64, Bool) -> Void
    #if os(macOS)
        /// The print operations that are open, each held until it is done (so that no other is
        /// taken for it), with the web view it is of.
        private var open: [ObjectIdentifier: (operation: NSPrintOperation, webView: UInt64)] = [:]
        /// The PDFs that are being made, each held until it is done, with what is to be told then.
        private var saving: [ObjectIdentifier: (operation: NSPrintOperation, done: @MainActor (Bool) -> Void)] = [:]
    #endif

    init(ended: @escaping @MainActor (UInt64, Bool) -> Void) {
        self.ended = ended
    }

    /// The name the system gives a job where the core gives none (a private window's, 105 D3):
    /// the app's, never anything of the page's.
    private static var appsName: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleName") as? String ?? ProcessInfo.processInfo.processName
    }

    #if os(macOS)
        /// Shows the system's print panel for a web view's page, as a sheet on its window. False
        /// where it cannot be: a web view that is in no window.
        func show(_ webView: WKWebView, id: UInt64, named jobName: String) -> Bool {
            guard let window = webView.window else { return false }
            let info = (NSPrintInfo.shared.copy() as? NSPrintInfo) ?? NSPrintInfo()
            let operation = webView.printOperation(with: info)
            // Named always: an operation with no name of its own takes its window's title, which
            // is the page's.
            operation.jobTitle = jobName.isEmpty ? Self.appsName : jobName
            // The operation's view has no frame of its own, and on macOS 26 the app is stopped
            // where it has none (thread 811901 of Apple's developer forums): it is given the web
            // view's.
            operation.view?.frame = webView.bounds
            operation.showsPrintPanel = true
            operation.showsProgressPanel = true
            operation.printPanel.options.formUnion([.showsPaperSize, .showsOrientation, .showsScaling, .showsPreview])
            open[ObjectIdentifier(operation)] = (operation, id)
            operation.runModal(for: window, delegate: self, didRun: #selector(printed(_:success:contextInfo:)), contextInfo: nil)
            return true
        }

        /// Said when the panel was closed and what it printed is done, on the thread the
        /// operation finished on, which is one of its own when it printed: the rest is done on
        /// the main actor.
        @objc private nonisolated func printed(_ operation: NSPrintOperation, success: Bool, contextInfo _: UnsafeMutableRawPointer?) {
            let which = ObjectIdentifier(operation)
            Task { @MainActor in
                guard let printed = self.open.removeValue(forKey: which) else { return }
                self.ended(printed.webView, success)
            }
        }

        /// Saves a web view's page as a PDF at `place` (105 §3.3): the print operation, on the
        /// system's paper, told to save to the file, with neither its panel nor its progress
        /// shown. `done` is told whether it was made. False where it cannot be begun: a web view
        /// that is in no window.
        func savePDF(of webView: WKWebView, to place: URL, done: @escaping @MainActor (Bool) -> Void) -> Bool {
            guard let window = webView.window else { return false }
            let info = (NSPrintInfo.shared.copy() as? NSPrintInfo) ?? NSPrintInfo()
            info.jobDisposition = .save
            info.dictionary()[NSPrintInfo.AttributeKey.jobSavingURL] = place
            let operation = webView.printOperation(with: info)
            operation.jobTitle = place.deletingPathExtension().lastPathComponent
            operation.view?.frame = webView.bounds
            operation.showsPrintPanel = false
            operation.showsProgressPanel = false
            saving[ObjectIdentifier(operation)] = (operation, done)
            operation.runModal(for: window, delegate: self, didRun: #selector(saved(_:success:contextInfo:)), contextInfo: nil)
            return true
        }

        /// Said when the PDF is made, on a thread of the operation's own (with no panel, it runs
        /// on one): the rest is done on the main actor.
        @objc private nonisolated func saved(_ operation: NSPrintOperation, success: Bool, contextInfo _: UnsafeMutableRawPointer?) {
            let which = ObjectIdentifier(operation)
            Task { @MainActor in
                self.saving.removeValue(forKey: which)?.done(success)
            }
        }
    #else
        /// Shows the system's printing for a web view's page: from the page on an iPad, as a
        /// sheet on an iPhone. False where it cannot be: another print is being shown.
        func show(_ webView: WKWebView, id: UInt64, named jobName: String) -> Bool {
            let controller = UIPrintInteractionController.shared
            let info = UIPrintInfo.printInfo()
            info.jobName = jobName.isEmpty ? Self.appsName : jobName
            info.outputType = .general
            controller.printInfo = info
            controller.printFormatter = webView.viewPrintFormatter()
            let ended = ended
            let closed: UIPrintInteractionController.CompletionHandler = { _, completed, _ in
                MainActor.assumeIsolated { ended(id, completed) }
            }
            if webView.traitCollection.userInterfaceIdiom == .pad {
                return controller.present(from: webView.bounds, in: webView, animated: true, completionHandler: closed)
            }
            return controller.present(animated: true, completionHandler: closed)
        }

        /// Saves a web view's page as a PDF at `place` (105 §3.3): the page laid out in pages by
        /// its print formatter, on the region's paper, drawn once the answer has gone. `done` is
        /// told whether it was made.
        func savePDF(of webView: WKWebView, to place: URL, done: @escaping @MainActor (Bool) -> Void) -> Bool {
            let pages = PaperPages()
            pages.addPrintFormatter(webView.viewPrintFormatter(), startingAtPageAt: 0)
            Task { @MainActor in
                done((try? pages.pdf().write(to: place)) != nil)
            }
            return true
        }
    #endif
}

#if os(iOS)
    /// A page laid out in pages on paper (105 §3.3), with a margin of half an inch all round. The
    /// system says no paper of its own here, as a Mac's printing does: US Letter in the regions
    /// that use it, and A4 everywhere else.
    final class PaperPages: UIPrintPageRenderer {
        /// The regions whose paper is US Letter, as the Unicode locale data (CLDR) has them, and
        /// the system's ICU says.
        static let letterRegions: Set<String> = ["BZ", "CA", "CL", "CO", "CR", "GT", "MX", "NI", "PA", "PH", "PR", "SV", "US", "VE"]

        /// A region's paper, in points: US Letter where it is used, A4 everywhere else, and where
        /// the system names no region.
        static func paper(for region: String?) -> CGRect {
            letterRegions.contains(region ?? "")
                ? CGRect(x: 0, y: 0, width: 612, height: 792)
                : CGRect(x: 0, y: 0, width: 595.28, height: 841.89)
        }

        private let paper = PaperPages.paper(for: Locale.current.region?.identifier)

        override var paperRect: CGRect {
            paper
        }

        override var printableRect: CGRect {
            paper.insetBy(dx: 36, dy: 36)
        }

        /// The pages, as a PDF.
        func pdf() -> Data {
            UIGraphicsPDFRenderer(bounds: paper).pdfData { context in
                prepare(forDrawingPages: NSRange(location: 0, length: numberOfPages))
                for page in 0 ..< numberOfPages {
                    context.beginPage()
                    drawPage(at: page, in: context.pdfContextBounds)
                }
            }
        }
    }
#endif

extension WebKitEngine {
    /// The system's panel for a web view's page (105), which the core has decided may be printed
    /// now. Answered once it is shown, or with a code where it cannot be; its closing is said as
    /// an event, whether the page printed or not, and even where the web view has gone since.
    func showPrint(_ show: WTShowPrint) -> WTHostResponse.OneOf_Kind {
        guard let webView = webView(for: show.webViewID) else { return failure("webview.unknown") }
        let id = show.webViewID
        guard printing.showsTheSystems else {
            // Nothing of the system's (fake mode): shown, and closed without printing, once the
            // answer has gone.
            Task { @MainActor [weak self] in self?.printEnded(id, printed: false) }
            return .ack(WTAck())
        }
        return printer.show(webView, id: id, named: show.jobName) ? .ack(WTAck()) : failure("print.failed")
    }

    /// Saves a web view's page as a PDF (105 §3.3), a download the shell named: answered once
    /// begun; it ends as a download does. A file of that name already there is not touched: the
    /// PDF is given the next free name.
    func savePDF(_ save: WTSavePdf) -> WTHostResponse.OneOf_Kind {
        guard let webView = webView(for: save.webViewID) else { return failure("webview.unknown") }
        let id = save.downloadID
        guard let place = downloads.beginPDF(id, of: save.webViewID, named: save.fileName) else {
            return failure("download.failed")
        }
        let begun = printer.savePDF(of: webView, to: place) { [weak self] made in
            self?.downloads.pdfEnded(id, made: made)
        }
        guard begun else {
            downloads.pdfNotBegun(id)
            return failure("print.failed")
        }
        return .ack(WTAck())
    }

    /// A name for a download of the shell's own (105): a page the person saves as a PDF, which
    /// is named before the core is asked, as every download is the shell's to name.
    public func newDownloadID() -> UInt64 {
        downloads.nameOne()
    }

    /// A panel shown for a web view's page was closed.
    func printEnded(_ id: UInt64, printed: Bool) {
        var ended = WTPrintEnded()
        ended.printed = printed
        report(id, .printEnded(ended))
    }
}
