// Printing a page (105), through the adapter, against real WebKit and the test site: a page's own
// print() is said to the core, from whichever frame called it, with that frame's origin and
// whether it is the page's top frame; a print with nothing of the system's is answered as a
// panel shown, and said to have been closed without printing; and a page is saved as a PDF of
// its words laid out on the system's paper, which ends as a download does. Whether an ask is
// honoured is the core's rule (105 §3.4), tested through its fake shell.
import PDFKit
import WebKit
import WTContract
import WTCoreClient
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitPrintTests: AdapterTestCase {
    /// What a web view's page has asked of print(), in order: each as its origin, and "top" or
    /// "frame".
    private func asks(_ id: UInt64) -> [String] {
        reports(id).compactMap { report in
            guard case let .printAsked(asked) = report else { return nil }
            return "\(asked.origin) \(asked.topFrame ? "top" : "frame")"
        }
    }

    /// The prints shown for a web view's page that have been closed, in order: "printed" or not.
    private func closings(_ id: UInt64) -> [String] {
        reports(id).compactMap { report in
            guard case let .printEnded(ended) = report else { return nil }
            return ended.printed ? "printed" : "not printed"
        }
    }

    /// /prints in web view 1, with its three frames loaded.
    private func printsPage() async {
        await create(1)
        await load(1, site.url("/prints"))
        await wait(1, "the page and its three frames", until: hasTitle("Prints ready"))
    }

    private func showPrint(_ id: UInt64, named name: String = "Prints") async -> WTHostResponse.OneOf_Kind {
        var show = WTShowPrint()
        show.webViewID = id
        show.jobName = name
        return await engine.answer(.showPrint(show))
    }

    func testAPagesOwnPrintIsSaidWithTheOriginOfTheFrameThatCalledIt() async {
        await printsPage()
        let page = "http://127.0.0.1:\(site.port)"

        // The page's top frame.
        await run("print()", in: 1)
        await wait(1, "the page's ask") { _ in self.asks(1).count == 1 }
        XCTAssertEqual(asks(1), ["\(page) top"])

        // A frame of its own origin; one of another (the same server by its other name); and
        // one sandboxed, whose document has no origin of its own: no site's.
        for (frame, said) in [("same", "\(page) frame"), ("other", "http://localhost:\(site.port) frame"), ("boxed", "null frame")] {
            let before = asks(1).count
            await run("ask('\(frame)')", in: 1)
            await wait(1, "the \(frame) frame's ask") { _ in self.asks(1).count == before + 1 }
            XCTAssertEqual(asks(1).last, said, "the \(frame) frame")
        }

        // Pressed, as a person presses the page's own button: the same.
        await run("document.getElementById('print').click()", in: 1)
        await wait(1, "the button's ask") { _ in self.asks(1).count == 5 }
        XCTAssertEqual(asks(1).last, "\(page) top")
        XCTAssertTrue(closings(1).isEmpty, "nothing is shown that the core did not ask for")
    }

    func testAPageSeesPrintAsAFunctionOfItsOwnAndNothingOfTheAdapters() async {
        await printsPage()
        // print() is a function, called print, that takes nothing and gives nothing back; and the
        // page is given no handler of the adapter's to call.
        let seen = await run(
            "[typeof print, print.name, print.length, String(print()), typeof window.webkit].join(' ')",
            in: 1
        ) as? String
        XCTAssertEqual(seen, "function print 0 undefined undefined")
    }

    func testAPrintWithNothingOfTheSystemsIsAnsweredAsShownAndSaidToBeClosedWithoutPrinting() async {
        await printsPage()
        XCTAssertFalse(engine.printing.showsTheSystems, "the engine shows nothing of the system's unless it is given it")

        guard case .ack = await showPrint(1) else {
            return XCTFail("answered as a panel shown")
        }
        await wait(1, "the panel's closing") { _ in !self.closings(1).isEmpty }
        XCTAssertEqual(closings(1), ["not printed"])
        XCTAssertTrue(asks(1).isEmpty, "the core's print is no ask of the page's")
    }

    func testAPrintForAWebViewThereIsNoneOfIsRefused() async {
        guard case let .error(error) = await showPrint(99) else {
            return XCTFail("refused")
        }
        XCTAssertEqual(error.code, "webview.unknown")
    }

    // MARK: A page saved as a PDF

    #if os(macOS)
        /// The window the page is in, on a Mac: a print operation runs as a sheet on one, as a
        /// tab's page is in its window when it is printed.
        private var shown: NSWindow?

        override func tearDown() async throws {
            shown?.close()
            shown = nil
            try await super.tearDown()
        }
    #endif

    /// /long in web view 1: 160 lines, some pieces of paper long.
    private func longPage() async throws {
        await create(1)
        await load(1, site.url("/long"))
        await wait(1, "the long page", until: hasTitle("A long page"))
        #if os(macOS)
            shown = try window(for: 1)
        #endif
    }

    private func savePDF(_ id: UInt64, as download: UInt64, named name: String) async -> WTHostResponse.OneOf_Kind {
        var save = WTSavePdf()
        save.downloadID = download
        save.webViewID = id
        save.fileName = name
        return await engine.answer(.savePdf(save))
    }

    /// How each download of a web view's page ended, in order: the name its file was saved
    /// under, or "failed" and its code.
    private func ends(_ id: UInt64) -> [String] {
        reports(id).compactMap { report in
            switch report {
            case let .downloadFinished(done): done.fileName
            case let .downloadFailed(gone): "failed \(gone.code)"
            default: nil
            }
        }
    }

    private func folder() -> [String] {
        ((try? FileManager.default.contentsOfDirectory(atPath: engine.downloadsFolder.path)) ?? []).sorted()
    }

    /// The PDF of that name in the engine's folder, as PDFKit reads it.
    private func pdf(_ name: String) throws -> PDFDocument {
        try XCTUnwrap(PDFDocument(url: engine.downloadsFolder.appendingPathComponent(name)), "a PDF called \(name)")
    }

    /// The system's paper, in points: what a Mac's printing is set to; on an iPhone or an iPad,
    /// the region's.
    private var systemsPaper: CGSize {
        #if os(macOS)
            NSPrintInfo.shared.paperSize
        #else
            PaperPages.paper(for: Locale.current.region?.identifier).size
        #endif
    }

    func testAPageIsSavedAsAPDFOfItsWordsLaidOutOnTheSystemsPaper() async throws {
        try await longPage()

        let asked = Date()
        guard case .ack = await savePDF(1, as: 7, named: "A long page.pdf") else {
            return XCTFail("answered once begun")
        }
        let answered = Date().timeIntervalSince(asked)
        await wait(1, "the PDF") { _ in !self.ends(1).isEmpty }
        XCTAssertEqual(ends(1), ["A long page.pdf"], "it ends as a download does, under the core's name")
        XCTAssertLessThan(answered, 0.5, "answered once begun, not once made")
        XCTAssertFalse(engine.downloads.isMakingPDF(7))

        let made = try pdf("A long page.pdf")
        XCTAssertGreaterThan(made.pageCount, 1, "laid out on several pieces of paper")
        let paper = try XCTUnwrap(made.page(at: 0)).bounds(for: .mediaBox).size
        XCTAssertEqual(paper.width, systemsPaper.width, accuracy: 1, "the system's paper")
        XCTAssertEqual(paper.height, systemsPaper.height, accuracy: 1, "the system's paper")
        // The page's own words, as words: neither a picture of them nor blank paper; from the
        // first line to the last.
        let words = made.string ?? ""
        XCTAssertTrue(words.contains("Line 1 of a page"), "the first line")
        XCTAssertTrue(words.contains("Line 160 of a page"), "the last line")
    }

    func testAPDFWhoseNameIsTakenIsGivenTheNextFreeOneAndTheFileThereIsLeftAlone() async throws {
        try await longPage()
        try FileManager.default.createDirectory(at: engine.downloadsFolder, withIntermediateDirectories: true)
        try Data("mine".utf8).write(to: engine.downloadsFolder.appendingPathComponent("A long page.pdf"))

        _ = await savePDF(1, as: 7, named: "A long page.pdf")
        await wait(1, "the PDF") { _ in !self.ends(1).isEmpty }
        XCTAssertEqual(ends(1), ["A long page (2).pdf"])
        XCTAssertEqual(try String(contentsOf: engine.downloadsFolder.appendingPathComponent("A long page.pdf"), encoding: .utf8), "mine")
        XCTAssertGreaterThan(try pdf("A long page (2).pdf").pageCount, 1)
    }

    func testAPDFTheCoreDropsWhileItIsMadeLeavesNothingAndIsSaidNoMoreOf() async throws {
        try await longPage()

        _ = await savePDF(1, as: 7, named: "A long page.pdf")
        var cancel = WTDownloadCancel()
        cancel.downloadID = 7
        _ = await engine.answer(.downloadCancel(cancel))
        await wait(1, "the PDF to be done with") { _ in !self.engine.downloads.isMakingPDF(7) }

        XCTAssertEqual(folder(), [], "what was made of it goes")
        XCTAssertEqual(ends(1), [], "the core ended it itself: nothing more is said")
    }

    func testAPDFForAWebViewThereIsNoneOfIsRefusedAndNothingIsHeld() async {
        guard case let .error(error) = await savePDF(99, as: 7, named: "Nothing.pdf") else {
            return XCTFail("refused")
        }
        XCTAssertEqual(error.code, "webview.unknown")
        XCTAssertFalse(engine.downloads.isMakingPDF(7))
        XCTAssertEqual(folder(), [])
    }

    // Where a PDF goes and how it ends, as the adapter keeps them: what no page can be made to
    // do at will (fail to be written; be made twice at once under one name).

    func testAPDFThatIsNotMadeIsSaidToBeAFileThatCouldNotBeSavedAndNothingOfItIsKept() throws {
        let failed = try XCTUnwrap(engine.downloads.beginPDF(7, of: 1, named: "Broken.pdf"))
        try Data("half".utf8).write(to: failed)
        engine.downloads.pdfEnded(7, made: false)

        // Said to be made, and not there after all: the same.
        _ = try XCTUnwrap(engine.downloads.beginPDF(8, of: 1, named: "Gone.pdf"))
        engine.downloads.pdfEnded(8, made: true)

        XCTAssertEqual(ends(1), ["failed download.disk", "failed download.disk"])
        XCTAssertEqual(folder(), [], "what was written of it goes")
        XCTAssertFalse(engine.downloads.isMakingPDF(7) || engine.downloads.isMakingPDF(8))
    }

    func testTwoPDFsOfOneNameAreGivenTwoPlacesAndADownloadIsMadeOnceAtATime() throws {
        let first = try XCTUnwrap(engine.downloads.beginPDF(7, of: 1, named: "Twice.pdf"))
        let second = try XCTUnwrap(engine.downloads.beginPDF(8, of: 1, named: "Twice.pdf"))
        XCTAssertEqual([first.lastPathComponent, second.lastPathComponent], ["Twice.pdf", "Twice (2).pdf"])
        XCTAssertNil(engine.downloads.beginPDF(7, of: 1, named: "Again.pdf"), "a download that is being made is not begun again")
        engine.downloads.pdfNotBegun(7)
        engine.downloads.pdfNotBegun(8)
        XCTAssertEqual(ends(1), [], "one not begun is the core's to end")
    }

    func testAPDFUnderTheNameOfADownloadThatIsBeingMadeIsRefused() async throws {
        await create(1)
        _ = try XCTUnwrap(engine.downloads.beginPDF(7, of: 1, named: "Held.pdf"))
        guard case let .error(error) = await savePDF(1, as: 7, named: "A long page.pdf") else {
            return XCTFail("refused")
        }
        XCTAssertEqual(error.code, "download.failed")
        engine.downloads.pdfNotBegun(7)
    }

    #if os(macOS)
        func testAPageInNoWindowIsNotSavedAsAPDFOnAMac() async {
            await create(1)
            await load(1, site.url("/long"))
            await wait(1, "the long page", until: hasTitle("A long page"))

            // A Mac's print operation runs as a sheet on a window: the page of a tab that is
            // shown is in one.
            guard case let .error(error) = await savePDF(1, as: 7, named: "A long page.pdf") else {
                return XCTFail("refused")
            }
            XCTAssertEqual(error.code, "print.failed")
            XCTAssertFalse(engine.downloads.isMakingPDF(7), "nothing is held: the core ends the download itself")
            XCTAssertEqual(folder(), [])
            XCTAssertEqual(ends(1), [])
        }
    #else
        func testThePaperIsUSLetterWhereItIsUsedAndA4EverywhereElse() {
            let letter = CGSize(width: 612, height: 792)
            let a4 = CGSize(width: 595.28, height: 841.89)
            for (region, paper) in [("US", letter), ("CA", letter), ("MX", letter), ("PH", letter), ("GB", a4), ("DE", a4), ("JP", a4)] {
                XCTAssertEqual(PaperPages.paper(for: region).size, paper, region)
            }
            XCTAssertEqual(PaperPages.paper(for: nil).size, a4, "where the system names no region")
        }
    #endif
}
