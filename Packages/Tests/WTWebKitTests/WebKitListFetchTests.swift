// A list of rules fetched for the core (081 §3.2), against the test site: the adapter fetches
// what the core asks for and says what came of it, in parts, as it comes. The fetch is made as
// nobody, which is tested as a security property: it carries no cookie and keeps none it is
// given, it asks only for what has changed since the answer the core names, it takes no more
// than the core said, and it follows a server only where it may ask.
//
// Every fetch here is of the test's own site, in the test's own process: the engine is let
// ask this device and nothing beyond it.
import WebKit
import WTContract
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitListFetchTests: AdapterTestCase {
    /// What came of a fetch, as it was said, in order.
    private final class Said: @unchecked Sendable {
        private let lock = NSLock()
        private var all: [WTFetched.OneOf_What] = []

        func say(_ what: WTFetched.OneOf_What) {
            lock.withLock { all.append(what) }
        }

        var said: [WTFetched.OneOf_What] {
            lock.withLock { all }
        }
    }

    /// The list of the suite's own, as the site serves it.
    private var suitesList: String {
        let pieces = TestSitePages.all.first { $0.path == "/lists/suite" }?.body ?? []
        return pieces.map { piece in
            if case let .text(words) = piece {
                words
            } else {
                ""
            }
        }.joined()
    }

    private func address(_ path: String) -> URL {
        URL(string: site.url(path)) ?? URL(fileURLWithPath: "/")
    }

    private func asking(_ path: String, etag: String = "", lastModified: String = "", most: UInt64 = 16 * 1024 * 1024) -> WTFetch {
        var fetch = WTFetch()
        fetch.fetchID = 7
        fetch.url = site.url(path)
        fetch.etag = etag
        fetch.lastModified = lastModified
        fetch.mostBytes = most
        return fetch
    }

    /// Runs a fetch of a path of the site, and gives what came of it.
    private func fetched(
        _ path: String, etag: String = "", lastModified: String = "", most: UInt64 = 16 * 1024 * 1024, partBytes: Int = ListFetch.partBytes
    ) async -> [WTFetched.OneOf_What] {
        let said = Said()
        let asked = asking(path, etag: etag, lastModified: lastModified, most: most)
        await ListFetch.run(asked, at: address(path), reach: .thisDevice, partBytes: partBytes) { said.say($0) }
        return said.said
    }

    /// What came of a fetch that brought a body: the body its parts make, put together; how
    /// many parts there were; and its end, when one followed them, last.
    private struct Body {
        let text: String
        let parts: Int
        let end: WTFetchedEnd?
    }

    private func body(of said: [WTFetched.OneOf_What]) -> Body {
        var bytes = Data()
        var parts = 0
        var end: WTFetchedEnd?
        for (index, what) in said.enumerated() {
            switch what {
            case let .part(part):
                bytes.append(part)
                parts += 1
            case let .end(ended) where index == said.count - 1:
                end = ended
            default:
                break
            }
        }
        return Body(text: String(bytes: bytes, encoding: .utf8) ?? "not text", parts: parts, end: end)
    }

    /// What the core was sent of the fetches the engine made, once one has ended.
    private func sentToTheCore() async -> [WTFetched] {
        func sent() -> [WTFetched] {
            core.requests.compactMap {
                if case let .fetched(fetched) = $0 {
                    fetched
                } else {
                    nil
                }
            }
        }
        for _ in 0 ..< Patience.steps {
            if let last = sent().last?.what, case .part = last {
                // Still coming.
            } else if !sent().isEmpty {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        return sent()
    }

    func testAListArrivesInPartsAndEndsWithWhatTheAnswerSaidOfItself() async {
        XCTAssertFalse(suitesList.isEmpty, "the suite's list is a page of the site")
        // Whole, in one part: it is shorter than a part may be.
        var came = await body(of: fetched("/lists/suite"))
        XCTAssertEqual(came.text, suitesList)
        XCTAssertEqual(came.parts, 1)
        XCTAssertEqual(came.end?.etag, "\"suite-1\"")
        XCTAssertEqual(came.end?.lastModified, "Sun, 29 Nov 2026 10:00:00 GMT")

        // In parts of sixteen bytes: each no longer, in order, and the same list put together.
        let said = await fetched("/lists/suite", partBytes: 16)
        came = body(of: said)
        XCTAssertEqual(came.text, suitesList)
        XCTAssertEqual(came.parts, (suitesList.utf8.count + 15) / 16)
        for what in said {
            if case let .part(part) = what {
                XCTAssertLessThanOrEqual(part.count, 16)
            }
        }
        XCTAssertNotNil(came.end, "and then its end, last")
    }

    func testTheFetchIsMadeAsNobodyAndAsksOnlyForWhatHasChanged() async throws {
        _ = await fetched("/lists/suite")
        var asked = try XCTUnwrap(site.headers(of: "/lists/suite").last)
        // It says nothing of who asks, or where from; and with nothing known of an answer
        // before, it asks for the list whatever it is.
        for header in ["cookie", "authorization", "referer", "origin", "if-none-match", "if-modified-since"] {
            XCTAssertNil(asked[header], "the fetch sent \(header)")
        }
        // It says whose fetch it is, and nothing of the device it is made on.
        XCTAssertEqual(asked["user-agent"], "WebTiger")
        // The answer set a cookie: the next fetch does not send it. And it asks only for what
        // has changed since the answer the core names.
        _ = await fetched("/lists/suite", etag: "\"suite-1\"", lastModified: "Sun, 29 Nov 2026 10:00:00 GMT")
        asked = try XCTUnwrap(site.headers(of: "/lists/suite").last)
        XCTAssertNil(asked["cookie"], "a cookie the answer set was kept, and sent")
        XCTAssertEqual(asked["if-none-match"], "\"suite-1\"")
        XCTAssertEqual(asked["if-modified-since"], "Sun, 29 Nov 2026 10:00:00 GMT")
        XCTAssertEqual(site.headers(of: "/lists/suite").count, 2)
    }

    func testWhatHasNotChangedAndWhatFailsIsSaidOnceAndLast() async {
        func only(_ said: [WTFetched.OneOf_What]) -> String {
            guard said.count == 1 else { return "\(said.count) things" }
            switch said[0] {
            case .notChanged: return "not changed"
            case let .failed(code): return code
            case .part: return "a part"
            case .end: return "an end"
            }
        }
        // Not changed: what a server says to a fetch that asked only for what has.
        var said = await fetched("/lists/unchanged", etag: "\"suite-1\"")
        XCTAssertEqual(only(said), "not changed")
        // A page that is not there.
        said = await fetched("/lists/no-such-list")
        XCTAssertEqual(only(said), "fetch.status")
        // Nobody listening: a port of this device that nothing has.
        let nobody = Said()
        let nowhere = URL(string: "http://127.0.0.1:1/list.txt") ?? address("/")
        await ListFetch.run(asking("/"), at: nowhere, reach: .thisDevice) { nobody.say($0) }
        XCTAssertEqual(only(nobody.said), "fetch.unreachable")
        // More than the core said it would take: nothing of it is an end. Just as much is.
        let bytes = UInt64(suitesList.utf8.count)
        said = await fetched("/lists/suite", most: bytes - 1)
        if case let .failed(code) = said.last {
            XCTAssertEqual(code, "fetch.too_long")
        } else {
            XCTFail("a list longer than was asked for ended as \(said.count) things")
        }
        XCTAssertFalse(said.contains {
            if case .end = $0 {
                true
            } else {
                false
            }
        })
        said = await fetched("/lists/suite", most: bytes)
        XCTAssertEqual(body(of: said).text, suitesList)
        XCTAssertNotNil(body(of: said).end)
    }

    func testAFetchFollowsAServerOnlyWhereItMayAsk() async {
        // A list that has moved within the site is followed to.
        var said = await fetched("/lists/moved")
        XCTAssertEqual(body(of: said).text, suitesList)
        XCTAssertNotNil(body(of: said).end)
        XCTAssertEqual(site.requests.filter { $0.hasPrefix("/lists/") }, ["/lists/moved", "/lists/suite"])
        // One that has moved to an address in the clear, elsewhere, is not: the fetch ends
        // there, and says why. (That address is asked nothing: it is not this device's.)
        said = await fetched("/lists/moved-away")
        XCTAssertEqual(said.count, 1)
        if case let .failed(code) = said.first {
            XCTAssertEqual(code, "fetch.not_secure")
        } else {
            XCTFail("a list that moved away ended as \(said)")
        }
        // And the fetch itself asks nothing of an address it may not ask, whoever calls it:
        // one that is not this device's, by a fetch that is let ask this device.
        let before = site.requests.count
        let elsewhere = Said()
        let away = URL(string: "https://lists.example.org/suite.txt") ?? address("/")
        await ListFetch.run(asking("/"), at: away, reach: .thisDevice) { elsewhere.say($0) }
        XCTAssertEqual(elsewhere.said.count, 1)
        if case let .failed(code) = elsewhere.said.first {
            XCTAssertEqual(code, "fetch.not_secure")
        } else {
            XCTFail("an address that may not be asked ended as \(elsewhere.said)")
        }
        XCTAssertEqual(site.requests.count, before)
    }

    func testTheEngineBeginsAFetchAndSendsTheCoreWhatCameOfItInOrder() async {
        engine.listFetching = .thisDevice
        let begun = await engine.answer(.fetch(asking("/lists/suite")))
        guard case .ack = begun else { return XCTFail("the fetch was not begun: \(begun)") }
        let sent = await sentToTheCore()
        // Each names the fetch; the parts make the list; and its end is last.
        XCTAssertTrue(sent.allSatisfy { $0.fetchID == 7 })
        let came = body(of: sent.compactMap(\.what))
        XCTAssertEqual(came.text, suitesList)
        XCTAssertEqual(came.end?.etag, "\"suite-1\"")
        XCTAssertEqual(sent.count, 2, "one part, and its end")
    }

    func testAnEngineNotLetFetchBeginsNoneAndAnAddressItMayNotAskIsNotAsked() async {
        func refusal(_ answer: WTHostResponse.OneOf_Kind) -> String {
            if case let .error(error) = answer {
                return error.code
            }
            return "begun"
        }
        // An engine nobody made otherwise fetches nothing.
        XCTAssertEqual(WebKitEngine().listFetching, .never)
        let before = site.requests.count
        var answer = await engine.answer(.fetch(asking("/lists/suite")))
        XCTAssertEqual(refusal(answer), "fetch.unavailable")

        // Let ask this device, it asks no other, in the clear or not; nor an address that
        // names somebody; nor what is no address.
        engine.listFetching = .thisDevice
        for url in [
            "https://lists.example.org/list.txt",
            "http://lists.example.org/list.txt",
            "http://ada:secret@127.0.0.1:\(site.port)/lists/suite",
            "not an address",
            "",
        ] {
            var asked = asking("/lists/suite")
            asked.url = url
            answer = await engine.answer(.fetch(asked))
            XCTAssertEqual(refusal(answer), "fetch.not_allowed", url)
        }
        // And one let ask the web asks nothing in the clear but this device.
        engine.listFetching = .web
        var asked = asking("/lists/suite")
        asked.url = "http://lists.example.org/list.txt"
        answer = await engine.answer(.fetch(asked))
        XCTAssertEqual(refusal(answer), "fetch.not_allowed")
        try? await Task.sleep(for: .milliseconds(200))
        XCTAssertEqual(site.requests.count, before, "nothing was asked of anybody")
        XCTAssertTrue(core.requests.isEmpty, "and the core was sent nothing")
    }
}
