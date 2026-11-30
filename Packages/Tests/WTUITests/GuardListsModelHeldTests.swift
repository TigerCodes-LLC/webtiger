// The page of lists (081), the model against a core whose answers the test holds back: what
// is typed while an address is on its way; an answer that is out of date; one wait, and not
// two; and a page that has gone.
import WTContract
import WTCoreClient
@testable import WTUI
import XCTest

@MainActor
final class GuardListsModelHeldTests: GuardListsModelTestCase {
    /// A core whose answers wait until the test lets each go, in whatever order it likes.
    private final class HeldCore: CoreClient, @unchecked Sendable {
        private let lock = NSLock()
        private var asked: [WTRequest.OneOf_Kind] = []
        private var waiting: [Int: CheckedContinuation<WTResponse.OneOf_Kind, any Error>] = [:]
        let events = AsyncStream<WTEvent.OneOf_Kind> { _ in }

        /// How many questions are waiting for their answers.
        var held: Int {
            lock.withLock { waiting.count }
        }

        var requests: [WTRequest.OneOf_Kind] {
            lock.withLock { asked }
        }

        func send(_ kind: WTRequest.OneOf_Kind) -> CoreAnswer {
            let number = lock.withLock { () -> Int in
                asked.append(kind)
                return asked.count
            }
            return Task {
                try await withCheckedThrowingContinuation { continuation in
                    lock.withLock { waiting[number] = continuation }
                }
            }
        }

        /// Answers the question that was asked `number`th, from one.
        func answer(_ number: Int, with answer: WTResponse.OneOf_Kind) {
            lock.withLock { waiting.removeValue(forKey: number) }?.resume(returning: answer)
        }

        func answer(_ number: Int, with lists: [WTGuardList]) {
            var said = WTGuardLists()
            said.lists = lists
            answer(number, with: .guardLists(said))
        }

        func report(_: WTEngineEvent) {}

        func navigationVerdict(for _: String, webViewID _: UInt64, mainFrame _: Bool, userGesture _: Bool) -> NavigationVerdict {
            .allow
        }

        func stop() {}
    }

    func testWhatIsTypedWhileAnAddressIsOnItsWayIsKept() async {
        let core = HeldCore()
        let model = GuardListsModel(core: core, lists: [], address: "https://lists.example.org/ads.txt", refusal: nil)
        model.add()
        await settle { core.held == 1 }
        // Another address is begun before the first is answered: it is not emptied away.
        model.address = "https://lists.example.net/"
        var added = WTGuardListAdded()
        added.id = 1
        core.answer(1, with: .guardListAdded(added))
        await settle { !model.isAdding }
        XCTAssertEqual(model.address, "https://lists.example.net/")
    }

    func testWhatTheCoreSaidBeforeAListWasTakenAwayIsNotShownAfter() async {
        let core = HeldCore()
        let both = [Self.list(1, "Ads"), Self.list(2, "Privacy")]
        let model = GuardListsModel(core: core, lists: both, address: "", refusal: nil)
        // The lists are asked for, and before that is answered one is taken away.
        model.reload()
        await settle { core.held == 1 }
        model.remove(1)
        XCTAssertEqual(model.lists.map(\.name), ["Privacy"])
        await settle { core.held == 2 }
        // The first question's answer arrives: it is of what was so before, and is not shown.
        core.answer(1, with: both)
        await settle()
        XCTAssertEqual(model.lists.map(\.name), ["Privacy"], "an answer to an older question is out of date")
        // The removal is answered, and then the lists are asked for, and shown.
        core.answer(2, with: .ack(WTAck()))
        await settle { core.held == 1 }
        XCTAssertEqual(Self.said(core.requests), ["query", "remove 1", "query"])
        core.answer(3, with: [Self.list(2, "Privacy, as the core says it")])
        await settle { model.lists.first?.name != "Privacy" }
        XCTAssertEqual(model.lists.map(\.name), ["Privacy, as the core says it"])
    }

    func testAskedAgainWhileAWaitIsDueThereIsOneWaitAndNotTwo() async {
        let core = HeldCore()
        let coming = [Self.list(1, "coming", fetching: true)]
        let model = GuardListsModel(core: core, again: .milliseconds(150))
        // Said to be on its way: the page will ask again in a while.
        model.reload()
        await settle { core.held == 1 }
        core.answer(1, with: coming)
        await settle { model.loaded }
        // Asked again before then, as when a list is added: the wait that was due is put
        // away, and this question's answer begins the only one.
        model.reload()
        await settle { core.held == 1 }
        core.answer(2, with: coming)
        try? await Task.sleep(for: .milliseconds(500))
        XCTAssertEqual(core.requests.count, 3, "one question after the wait, and not one for each wait")
        model.stop()
    }

    func testAnAnswerThatArrivesAfterThePageHasGoneIsNotShownAndNothingMoreIsAsked() async {
        let core = HeldCore()
        let model = GuardListsModel(core: core, again: .milliseconds(5))
        model.reload()
        await settle { core.held == 1 }
        model.stop()
        core.answer(1, with: [Self.list(1, "coming", fetching: true)])
        await settle()
        XCTAssertFalse(model.loaded, "nobody is there to be told")
        XCTAssertTrue(model.lists.isEmpty)
        XCTAssertEqual(core.requests.count, 1, "and a list on its way is not asked after")

        // The same of a switch pressed as the page went: its answer asks for nothing.
        let other = HeldCore()
        let pressed = GuardListsModel(core: other, lists: [Self.list(1, "Ads")], address: "", refusal: nil)
        pressed.turn(1, on: false)
        await settle { other.held == 1 }
        pressed.stop()
        other.answer(1, with: .ack(WTAck()))
        await settle()
        XCTAssertEqual(Self.said(other.requests), ["turn 1 off"])
    }
}
