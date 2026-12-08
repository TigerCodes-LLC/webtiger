// Printing a page (105), through the adapter, against real WebKit and the test site: a page's own
// print() is said to the core, from whichever frame called it, with that frame's origin and
// whether it is the page's top frame; and a print with nothing of the system's is answered as a
// panel shown, and said to have been closed without printing. Whether an ask is honoured is the
// core's rule (105 §3.4), tested through its fake shell.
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
}
