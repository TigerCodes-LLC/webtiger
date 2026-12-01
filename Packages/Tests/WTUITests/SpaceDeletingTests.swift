// What cannot be undone of a Space, against a scripted core: deleting it (088 §3.7) and clearing
// its data (089 §3.6). What the page offers, what each question says goes, and what saying yes
// asks of the core.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class SpaceDeletingTests: XCTestCase {
    /// How the scripted core answers a Space that is to be deleted: with Ack, with an error of
    /// this code, by throwing it, or with an answer that is neither.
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
                return .spacesPage(WTSpacesPage())
            }
        }
    }

    private let told = Told()

    /// A model over a core that opens a window, whose window shows the Space `id`: a private
    /// window's, where `private` says so.
    private func showing(_ id: UInt64, private isPrivate: Bool = false) async -> (BrowserModel, ScriptedCore) {
        let told = told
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
            case .deleteSpace, .forgetSpaceData:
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

    /// The Spaces the core was asked to delete, in order.
    private func deleted(_ core: ScriptedCore) -> [UInt64] {
        core.requests.compactMap { request -> UInt64? in
            guard case let .deleteSpace(ask) = request else { return nil }
            return ask.spaceID
        }
    }

    /// The Spaces whose data the core was asked to clear, in order.
    private func cleared(_ core: ScriptedCore) -> [UInt64] {
        core.requests.compactMap { request -> UInt64? in
            guard case let .forgetSpaceData(ask) = request else { return nil }
            return ask.spaceID
        }
    }

    private func space(_ id: UInt64, logins: UInt32) -> WTSpaceSummary {
        var space = WTSpaceSummary()
        space.spaceID = id
        space.logins = logins
        return space
    }

    func testTheSpaceTheWindowShowsIsTheOneDeleted() async {
        let (model, core) = await showing(2)

        let gone = await model.deleteSpace()

        XCTAssertTrue(gone)
        XCTAssertEqual(deleted(core), [2], "the Space the window shows, and no other")
        XCTAssertNil(model.spaceRefusal)
    }

    func testASpaceTheCoreWillNotDeleteSaysWhyHoweverTheCoreSaysNo() async {
        let (model, core) = await showing(2)
        // The core's own code, said as an answer or thrown; and an answer that is neither a
        // yes nor a no is a deleting that failed.
        // A code that is not one the core says of a deleting is a deleting that failed too:
        // the page has no words of its own for it.
        for (way, code) in [
            (Told.Way.error("space.only"), "space.only"), (.thrown("space.unknown"), "space.unknown"), (.another, "space.delete_failed"),
            (.error("store.query"), "space.delete_failed"), (.thrown("core.panic"), "space.delete_failed"),
        ] {
            told.answer(way)
            let gone = await model.deleteSpace()
            XCTAssertFalse(gone, code)
            XCTAssertEqual(model.spaceRefusal, code)
        }
        XCTAssertEqual(deleted(core), [2, 2, 2, 2, 2])

        // Tried again and done, it says nothing of before.
        told.answer(.ack)
        let gone = await model.deleteSpace()
        XCTAssertTrue(gone)
        XCTAssertNil(model.spaceRefusal)
    }

    func testNothingIsAskedBeforeTheCoreHasSaidWhichSpaceNorOfAPrivateWindow() async {
        let (unsaid, quiet) = await showing(0)
        let nothing = await unsaid.deleteSpace()
        XCTAssertFalse(nothing)
        XCTAssertEqual(deleted(quiet), [], "no Space is shown yet: there is none to delete")

        // A private window's row is no Space (037).
        let (hidden, core) = await showing(9, private: true)
        let either = await hidden.deleteSpace()
        XCTAssertFalse(either)
        XCTAssertEqual(deleted(core), [])
    }

    func testThePageOffersItForASpaceThatIsNotTheOnlyOneAndSaysWhetherItsLoginsStay() {
        let alone = [space(1, logins: 1)]
        XCTAssertNil(SpaceDeleting.offer(for: 1, among: alone), "the only Space is not to be deleted")
        XCTAssertNil(SpaceDeleting.offer(for: 1, among: []), "nor one before the core has listed any")

        // Logins of its own: they go. Logins another Space has: they stay.
        let three = [space(1, logins: 1), space(2, logins: 2), space(3, logins: 2)]
        XCTAssertEqual(SpaceDeleting.offer(for: 1, among: three), false)
        XCTAssertEqual(SpaceDeleting.offer(for: 2, among: three), true)
        XCTAssertEqual(SpaceDeleting.offer(for: 3, among: three), true)
        XCTAssertNil(SpaceDeleting.offer(for: 4, among: three), "a Space the list has not")
        // Two are enough: either may go.
        let two = Array(three.prefix(2))
        XCTAssertEqual(SpaceDeleting.offer(for: 1, among: two), false)
        XCTAssertEqual(SpaceDeleting.offer(for: 2, among: two), false, "the Space that shared its logins is not among them")
    }

    func testTheQuestionSaysWhatGoesAndARefusalIsSaidInWords() {
        let british = Locale(identifier: "en_GB")
        let own = SpaceDeleting.detail(sharesLogins: false).string(british)
        let shared = SpaceDeleting.detail(sharesLogins: true).string(british)
        XCTAssertTrue(own.contains("everything you are signed in to"), own)
        XCTAssertTrue(shared.contains("stay"), shared)
        XCTAssertFalse(shared.contains("signed in"), shared)
        for said in [own, shared] {
            XCTAssertTrue(said.hasSuffix("This can’t be undone."), said)
        }
        XCTAssertEqual(Words.spaceDeleteTitle.filled("Work", locale: british), "Delete “Work”?")
        XCTAssertEqual(SpacesView.words(for: "space.only"), "The only Space can’t be deleted.")
        XCTAssertEqual(SpacesView.words(for: "space.delete_failed"), "The Space couldn’t be deleted.")
    }

    // Clearing a Space's data (089)

    func testTheDataOfTheSpaceTheWindowShowsIsTheDataCleared() async {
        let (model, core) = await showing(2)

        let done = await model.clearSpaceData()

        XCTAssertTrue(done)
        XCTAssertEqual(cleared(core), [2], "the Space the window shows, and no other")
        XCTAssertEqual(deleted(core), [], "and it is not deleted")
        XCTAssertNil(model.spaceRefusal)
    }

    func testDataThatWasNotClearedIsSaidNotToBeHoweverTheCoreSaysNo() async {
        let (model, core) = await showing(2)
        // That the Space is not there is said as that; anything else that is not a yes is
        // data that could not be cleared, which is the safe thing to believe.
        for (way, code) in [
            (Told.Way.error("space.data_kept"), "space.data_kept"), (.thrown("space.unknown"), "space.unknown"),
            (.error("space.unknown"), "space.unknown"), (.another, "space.data_kept"), (.error("store.query"), "space.data_kept"),
            (.thrown("host.timeout"), "space.data_kept"),
        ] {
            told.answer(way)
            let done = await model.clearSpaceData()
            XCTAssertFalse(done, code)
            XCTAssertEqual(model.spaceRefusal, code)
        }
        XCTAssertEqual(cleared(core).count, 6)

        // Tried again and done, it says nothing of before.
        told.answer(.ack)
        let done = await model.clearSpaceData()
        XCTAssertTrue(done)
        XCTAssertNil(model.spaceRefusal)
    }

    func testNoDataIsAskedToBeClearedBeforeTheCoreHasSaidWhichSpaceNorOfAPrivateWindow() async {
        let (unsaid, quiet) = await showing(0)
        let nothing = await unsaid.clearSpaceData()
        XCTAssertFalse(nothing)
        XCTAssertEqual(cleared(quiet), [])

        let (hidden, core) = await showing(9, private: true)
        let either = await hidden.clearSpaceData()
        XCTAssertFalse(either)
        XCTAssertEqual(cleared(core), [])
    }

    func testThePageOffersToClearTheOnlySpaceTooAndSaysWhetherOthersAreClearedWithIt() {
        // The only Space there is has data like any other.
        XCTAssertEqual(SpaceClearing.offer(for: 1, among: [space(1, logins: 1)]), false)
        XCTAssertNil(SpaceClearing.offer(for: 1, among: []), "not before the core has listed it")

        // Logins of its own: it is cleared alone. Logins others have: they are cleared with it.
        let three = [space(1, logins: 1), space(2, logins: 2), space(3, logins: 2)]
        XCTAssertEqual(SpaceClearing.offer(for: 1, among: three), false)
        XCTAssertEqual(SpaceClearing.offer(for: 2, among: three), true)
        XCTAssertEqual(SpaceClearing.offer(for: 3, among: three), true)
        XCTAssertNil(SpaceClearing.offer(for: 4, among: three), "a Space the list has not")
    }

    func testTheQuestionOfClearingSaysWhatGoesAndWhatStays() {
        let british = Locale(identifier: "en_GB")
        let own = SpaceClearing.detail(sharesLogins: false).string(british)
        let shared = SpaceClearing.detail(sharesLogins: true).string(british)
        XCTAssertTrue(own.hasPrefix("Everything sites in this Space kept"), own)
        XCTAssertTrue(shared.contains("in the Spaces that share its logins"), shared)
        XCTAssertFalse(own.contains("share"), own)
        for said in [own, shared] {
            XCTAssertTrue(said.contains("signed out"), said)
            XCTAssertTrue(said.contains("history stay"), said)
            XCTAssertTrue(said.hasSuffix("This can’t be undone."), said)
        }
        XCTAssertEqual(Words.spaceClearTitle.filled("Work", locale: british), "Clear data in “Work”?")
        XCTAssertEqual(SpacesView.words(for: "space.data_kept"), "The data couldn’t be cleared.")
    }
}
