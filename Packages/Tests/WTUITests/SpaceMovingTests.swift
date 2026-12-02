// A tab moved to another Space (090), against a scripted core: when the page that asks which
// Space opens and for which tab, what it offers, what a press asks of the core, and what is
// said when the core will not.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SpaceMovingTests: XCTestCase {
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
                throw CoreError.refused(code: code, field: "tab_id")
            case .another:
                return .spacesPage(WTSpacesPage())
            }
        }
    }

    private let told = Told()

    private static func space(_ id: UInt64, _ name: String = "", logins: UInt32) -> WTSpaceSummary {
        var space = WTSpaceSummary()
        space.spaceID = id
        space.name = name
        space.logins = logins
        return space
    }

    /// What the scripted core lists: the Space the window shows, one that shares its logins,
    /// and one with logins of its own.
    private static let spaces = [space(1, logins: 1), space(2, "Work", logins: 2), space(3, "Project", logins: 1)]

    /// A model over a core that opens a window with the tab 2 in front, whose window shows the
    /// Space 1: a private window's, where `private` says so.
    private func aWindow(private isPrivate: Bool = false) async -> (BrowserModel, ScriptedCore) {
        let told = told
        let spaces = Self.spaces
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
                page.spaces = spaces
                return .spacesPage(page)
            case .moveTabToSpace:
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
        window.spaceID = 1
        window.privateWindow = isPrivate
        core.emit(window, subscription: 3)
        for _ in 0 ..< 200 {
            if model.tab.tabID == 2, model.spaceID == 1, model.isPrivate == isPrivate {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        return (model, core)
    }

    /// The moves the core was asked for, in order: each "tab to space".
    private func moves(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request -> String? in
            guard case let .moveTabToSpace(ask) = request else { return nil }
            return "\(ask.tabID) to \(ask.spaceID)"
        }
    }

    /// How often the core was asked for the Spaces.
    private func listings(_ core: ScriptedCore) -> Int {
        core.requests.count(where: { request in
            if case .querySpaces = request {
                true
            } else {
                false
            }
        })
    }

    private func settle(until done: () -> Bool) async {
        for _ in 0 ..< 200 where !done() {
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    func testThePageOpensForTheTabAndAsksForTheSpacesAnew() async {
        let (model, core) = await aWindow()
        XCTAssertTrue(model.canMoveToSpace)
        XCTAssertNil(model.spaceMoveAsked)
        XCTAssertEqual(listings(core), 0)

        model.askToMoveToSpace(7)

        XCTAssertEqual(model.spaceMoveAsked, SpaceMoveAsk(tab: 7))
        await settle { model.spaces != nil }
        XCTAssertEqual(model.spaces?.map(\.spaceID), [1, 2, 3], "the Spaces there are now")
        XCTAssertEqual(listings(core), 1)

        // Opened again, they are asked for again: one may have been made or deleted since.
        model.spaceMoveAsked = nil
        model.askToMoveToSpace(8)
        XCTAssertEqual(model.spaceMoveAsked, SpaceMoveAsk(tab: 8))
        XCTAssertEqual(listings(core), 2)
        XCTAssertEqual(moves(core), [], "opening the page moves nothing")
    }

    func testTheTabInFrontIsTheOneTheMenuBarsCommandMoves() async {
        let (model, _) = await aWindow()
        XCTAssertTrue(model.canMoveTheTabInFrontToSpace)

        model.askToMoveTheTabInFrontToSpace()

        XCTAssertEqual(model.spaceMoveAsked?.tab, 2)
    }

    func testASpacePressedIsWhereTheTabGoesAndThePageCloses() async {
        let (model, core) = await aWindow()
        model.askToMoveToSpace(7)

        let moved = await model.moveTab(toSpace: 3)

        XCTAssertTrue(moved)
        XCTAssertEqual(moves(core), ["7 to 3"], "the tab the page was opened for, to the Space pressed")
        XCTAssertNil(model.spaceMoveAsked, "the page closes")
    }

    func testAMoveTheCoreWillNotDoSaysWhyHoweverTheCoreSaysNo() async {
        let (model, core) = await aWindow()
        model.askToMoveToSpace(7)
        // The core's own code, said as an answer or thrown; an answer that is neither a yes
        // nor a no is a move that failed; and so is a code the page has no words of its own for.
        for (way, code) in [
            (Told.Way.error("space.unknown"), "space.unknown"), (.thrown("tab.unknown"), "tab.unknown"), (.another, "space.move_failed"),
            (.error("store.query"), "space.move_failed"), (.thrown("tab.private"), "space.move_failed"),
        ] {
            told.answer(way)
            let moved = await model.moveTab(toSpace: 2)
            XCTAssertFalse(moved, code)
            XCTAssertEqual(model.spaceMoveAsked, SpaceMoveAsk(tab: 7, refusal: code), "the page stays, and says why")
        }
        XCTAssertEqual(moves(core), Array(repeating: "7 to 2", count: 5))

        // Tried again and done, the page closes.
        told.answer(.ack)
        let moved = await model.moveTab(toSpace: 2)
        XCTAssertTrue(moved)
        XCTAssertNil(model.spaceMoveAsked)

        // And a page opened after says nothing of before.
        model.askToMoveToSpace(7)
        XCTAssertEqual(model.spaceMoveAsked, SpaceMoveAsk(tab: 7))
    }

    func testNothingLeavesAPrivateWindowForASpace() async {
        let (model, core) = await aWindow(private: true)
        XCTAssertFalse(model.canMoveToSpace)
        XCTAssertFalse(model.canMoveTheTabInFrontToSpace)

        model.askToMoveToSpace(2)
        model.askToMoveTheTabInFrontToSpace()

        XCTAssertNil(model.spaceMoveAsked, "no page opens")
        XCTAssertEqual(listings(core), 0)
        // Nor is the core asked, were a page there all the same.
        model.spaceMoveAsked = SpaceMoveAsk(tab: 2)
        let moved = await model.moveTab(toSpace: 3)
        XCTAssertFalse(moved)
        XCTAssertEqual(moves(core), [])
    }

    func testWithNoPageOpenNothingIsMoved() async {
        let (model, core) = await aWindow()

        let moved = await model.moveTab(toSpace: 3)

        XCTAssertFalse(moved)
        XCTAssertEqual(moves(core), [])
    }

    func testTheChoicesAreTheOtherSpacesEachWithWhetherItsLoginsAreOthers() {
        let choices = SpaceMoving.choices(from: 1, among: Self.spaces)
        XCTAssertEqual(choices.map(\.id), [2, 3], "every Space but the tab's own, in the core's order")
        XCTAssertEqual(choices.map(\.hasOtherLogins), [true, false])

        // From a Space with logins of its own, every other has other logins.
        XCTAssertEqual(SpaceMoving.choices(from: 2, among: Self.spaces).map(\.id), [1, 3])
        XCTAssertEqual(SpaceMoving.choices(from: 2, among: Self.spaces).map(\.hasOtherLogins), [true, true])

        // The only Space has nowhere to send a tab.
        XCTAssertTrue(SpaceMoving.choices(from: 1, among: [Self.space(1, logins: 1)]).isEmpty)
        // A Space the core did not list: nothing is known of its logins, and every Space is
        // said to have others.
        XCTAssertEqual(SpaceMoving.choices(from: 9, among: Self.spaces).map(\.hasOtherLogins), [true, true, true])
    }

    func testARefusalsWords() {
        let english = Locale(identifier: "en")
        XCTAssertEqual(SpaceMoving.words(for: "space.unknown", locale: english), "That Space isn’t there any more.")
        XCTAssertEqual(SpaceMoving.words(for: "tab.unknown", locale: english), "That tab isn’t there any more.")
        XCTAssertEqual(SpaceMoving.words(for: "space.move_failed", locale: english), "The tab couldn’t be moved.")
        XCTAssertEqual(SpaceMoving.words(for: "space.no_such_code", locale: english), "The tab couldn’t be moved.")
        // What the page says is one of the codes it has words for.
        XCTAssertEqual(SpaceMoving.refusal("tab.unknown"), "tab.unknown")
        XCTAssertEqual(SpaceMoving.refusal("space.unknown"), "space.unknown")
        XCTAssertEqual(SpaceMoving.refusal("space.only"), "space.move_failed")
    }
}

/// The same model against a core whose answer to a move the test holds back: what is said, and
/// closed, when the answer comes after the page was opened for another tab.
@MainActor
final class SpaceMovingHeldTests: XCTestCase {
    /// A core that opens a window at once, and whose answer to a move waits until the test
    /// lets it go.
    private final class HeldCore: CoreClient, @unchecked Sendable {
        private let lock = NSLock()
        private var asked: [WTRequest.OneOf_Kind] = []
        private var waiting: [CheckedContinuation<WTResponse.OneOf_Kind, any Error>] = []
        let events = AsyncStream<WTEvent.OneOf_Kind> { _ in }

        /// How many moves wait for their answers.
        var held: Int {
            lock.withLock { waiting.count }
        }

        func send(_ kind: WTRequest.OneOf_Kind) -> CoreAnswer {
            lock.withLock { asked.append(kind) }
            switch kind {
            case .moveTabToSpace:
                return Task {
                    try await withCheckedThrowingContinuation { continuation in
                        lock.withLock { waiting.append(continuation) }
                    }
                }
            case .openWindow:
                var opened = WTWindowOpened()
                opened.windowID = 1
                opened.tabID = 2
                return Task { .windowOpened(opened) }
            case .subscribe:
                var subscribed = WTSubscribed()
                subscribed.subscriptionID = 3
                return Task { .subscribed(subscribed) }
            default:
                return Task { .ack(WTAck()) }
            }
        }

        /// Answers the move that has waited longest.
        func answer(with answer: WTResponse.OneOf_Kind) {
            lock.withLock { waiting.isEmpty ? nil : waiting.removeFirst() }?.resume(returning: answer)
        }

        func report(_: WTEngineEvent) {}

        func navigationVerdict(for _: String, webViewID _: UInt64, mainFrame _: Bool, userGesture _: Bool) -> NavigationVerdict {
            .allow
        }

        func stop() {}
    }

    private func settle(until done: () -> Bool) async {
        for _ in 0 ..< 200 where !done() {
            try? await Task.sleep(for: .milliseconds(2))
        }
    }

    private let core = HeldCore()

    /// A page open for the tab 7, a move asked of the core and not yet answered, the page put
    /// away and opened for the tab 8: the model, and the wait for the move's end.
    private func aMoveOnItsWayAndAnotherPage() async -> (BrowserModel, Task<Bool, Never>) {
        let core = core
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine()))
        await model.open()
        model.askToMoveToSpace(7)
        let moving = Task { await model.moveTab(toSpace: 3) }
        await settle { core.held == 1 }
        XCTAssertEqual(core.held, 1, "the move is asked, and waits")
        model.spaceMoveAsked = nil
        model.askToMoveToSpace(8)
        return (model, moving)
    }

    func testARefusalThatComesLateIsNotSaidOnAPageOpenedForAnotherTab() async {
        let (model, moving) = await aMoveOnItsWayAndAnotherPage()
        var refused = WTError()
        refused.code = "space.unknown"

        core.answer(with: .error(refused))

        let moved = await moving.value
        XCTAssertFalse(moved)
        XCTAssertEqual(model.spaceMoveAsked, SpaceMoveAsk(tab: 8), "the other tab's page says nothing of it")
    }

    func testAMoveThatIsDoneLateDoesNotCloseAPageOpenedForAnotherTab() async {
        let (model, moving) = await aMoveOnItsWayAndAnotherPage()

        core.answer(with: .ack(WTAck()))

        let moved = await moving.value
        XCTAssertTrue(moved)
        XCTAssertEqual(model.spaceMoveAsked, SpaceMoveAsk(tab: 8), "the other tab's page stays open")
    }
}
