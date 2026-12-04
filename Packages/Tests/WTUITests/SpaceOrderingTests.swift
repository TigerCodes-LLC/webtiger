// The Spaces in another order (091), against a scripted core: what a press on the page that
// edits a Space asks of the core, what is said when the core will not, and what the page says
// of a Space's place.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SpaceOrderingTests: XCTestCase {
    /// How the scripted core answers a move: with Ack, with an error of this code, by throwing
    /// it, or with an answer that is neither.
    private final class Told: @unchecked Sendable {
        enum Way {
            case ack
            case error(String)
            case thrown(String)
            case another
        }

        private let lock = NSLock()
        private var way = Way.ack

        func answer(_ way: Way) {
            lock.withLock { self.way = way }
        }

        func said() throws -> WTResponse.OneOf_Kind {
            switch lock.withLock({ way }) {
            case .ack:
                return .ack(WTAck())
            case let .error(code):
                var refused = WTError()
                refused.code = code
                return .error(refused)
            case let .thrown(code):
                throw CoreError.refused(code: code, field: "space_id")
            case .another:
                return .tabOpened(WTTabOpened())
            }
        }
    }

    private let told = Told()

    private static func space(_ id: UInt64) -> WTSpaceSummary {
        var space = WTSpaceSummary()
        space.spaceID = id
        space.logins = UInt32(id)
        return space
    }

    /// A model over a core that opens a window, whose window shows the Space `id`: a private
    /// window's, where `private` says so.
    private func showing(_ id: UInt64, private isPrivate: Bool = false) async -> (BrowserModel, ScriptedCore) {
        let told = told
        let listed = [5, 2, 7].map { Self.space($0) }
        let core = ScriptedCore { request in
            switch request {
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = 1
                opened.tabID = 2
                return .windowOpened(opened)
            case .subscribe:
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return .subscribed(subscribed)
            case .querySpaces:
                var page = WTSpacesPage()
                page.spaces = listed
                return .spacesPage(page)
            case .moveSpace:
                return try told.said()
            default:
                return .ack(WTAck())
            }
        }
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine()))
        await model.open()
        var window = WTWindowSnapshot()
        window.windowID = 1
        window.tab.tabID = 2
        window.spaceID = id
        window.privateWindow = isPrivate
        core.emit(window, subscription: 3)
        for _ in 0 ..< 200 {
            if model.tab.tabID == 2, model.spaceID == id, model.isPrivate == isPrivate {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        return (model, core)
    }

    /// What the core was asked of the Spaces' order and of their list, in order: each move as
    /// "space back" or "space forward", and each asking for the list as "list".
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request -> String? in
            switch request {
            case let .moveSpace(ask):
                "\(ask.spaceID) \(ask.by == .back ? "back" : ask.by == .forward ? "forward" : "nowhere")"
            case .querySpaces:
                "list"
            default:
                nil
            }
        }
    }

    func testAPressMovesTheSpaceTheWindowShowsAndTheListIsAskedForAgain() async {
        let (model, core) = await showing(2)

        let up = await model.moveSpace(.back)

        XCTAssertTrue(up)
        XCTAssertEqual(asked(core), ["2 back", "list"], "the Space the window shows, towards the start; and then the list, anew")
        XCTAssertNil(model.spaceRefusal)
        for _ in 0 ..< 200 where model.spaces == nil {
            try? await Task.sleep(for: .milliseconds(2))
        }
        XCTAssertEqual(model.spaces?.map(\.spaceID), [5, 2, 7], "the page has the order the core now says")

        let down = await model.moveSpace(.forward)

        XCTAssertTrue(down)
        XCTAssertEqual(asked(core), ["2 back", "list", "2 forward", "list"])
    }

    func testAMoveTheCoreWillNotMakeSaysWhyHoweverTheCoreSaysNo() async {
        let (model, core) = await showing(2)
        // That the Space is not there, said as an answer or thrown; and for anything else,
        // and for an answer that is neither a yes nor a no, that the Space could not be
        // changed: the page has no other words for it.
        for (way, code) in [
            (Told.Way.error("space.unknown"), "space.unknown"), (.thrown("space.unknown"), "space.unknown"),
            (.another, "space.rename_failed"), (.error("move.nowhere"), "space.rename_failed"),
            (.thrown("store.query"), "space.rename_failed"),
        ] {
            told.answer(way)
            let moved = await model.moveSpace(.back)
            XCTAssertFalse(moved, code)
            XCTAssertEqual(model.spaceRefusal, code)
        }
        XCTAssertEqual(asked(core), Array(repeating: "2 back", count: 5), "what was refused moved nothing: the list is not asked for")

        // Tried again and done, it says nothing of before.
        told.answer(.ack)
        let moved = await model.moveSpace(.back)
        XCTAssertTrue(moved)
        XCTAssertNil(model.spaceRefusal)
    }

    func testNothingIsAskedOfAPrivateWindowNorBeforeTheCoreHasSaidWhichSpace() async {
        let (hidden, hiddenCore) = await showing(2, private: true)
        let moved = await hidden.moveSpace(.back)
        XCTAssertFalse(moved)
        XCTAssertEqual(asked(hiddenCore), [], "a private window's row has no place in the list")

        let (early, earlyCore) = await showing(0)
        let sooner = await early.moveSpace(.forward)
        XCTAssertFalse(sooner)
        XCTAssertEqual(asked(earlyCore), [])
    }

    func testWhereASpaceIsAndWhichWayItCanGo() {
        let spaces = [5, 2, 7].map { Self.space($0) }
        // The first has nowhere up to go, the last nowhere down, and the one between both.
        XCTAssertEqual(SpaceOrdering.place(of: 5, among: spaces), SpacePlace(place: 1, count: 3))
        XCTAssertEqual(SpaceOrdering.place(of: 2, among: spaces), SpacePlace(place: 2, count: 3))
        XCTAssertEqual(SpaceOrdering.place(of: 7, among: spaces), SpacePlace(place: 3, count: 3))
        XCTAssertEqual([1, 2, 3].map { SpacePlace(place: $0, count: 3).canGoUp }, [false, true, true])
        XCTAssertEqual([1, 2, 3].map { SpacePlace(place: $0, count: 3).canGoDown }, [true, true, false])
        // A Space the list has not has no place; nor has the only Space, which has no order
        // to be in.
        XCTAssertNil(SpaceOrdering.place(of: 9, among: spaces))
        XCTAssertNil(SpaceOrdering.place(of: 5, among: [Self.space(5)]))
        XCTAssertNil(SpaceOrdering.place(of: 5, among: []))
    }

    func testThePlaceInWordsAndWhatARefusalIsSaidBy() {
        let english = Locale(identifier: "en")
        XCTAssertEqual(Words.spaceOrderPlace.filled(2, 4, locale: english), "Place in the list: 2 of 4")
        XCTAssertEqual(Words.spaceOrderUp.string(english), "Move Up")
        XCTAssertEqual(Words.spaceOrderDown.string(english), "Move Down")
        XCTAssertEqual(BrowserModel.moveRefusal("space.unknown"), "space.unknown")
        XCTAssertEqual(BrowserModel.moveRefusal("move.nowhere"), "space.rename_failed")
        XCTAssertEqual(BrowserModel.moveRefusal("space.only"), "space.rename_failed")
    }
}
