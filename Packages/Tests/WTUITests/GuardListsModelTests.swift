// The page of lists (081), the model against a scripted core: the lists the core has, asked
// for again while one is being fetched; an address sent as it was typed; a refusal, said in
// words, with what was typed kept; a switch and "Remove", said at once and then as the core
// says; "Update Now"; answers that are out of date; and the ways to the page.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

/// What both suites of the page's model use: a list as a core says one, what a core was
/// asked, and the wait for the model's tasks.
@MainActor
class GuardListsModelTestCase: XCTestCase {
    static func list(_ id: UInt64, _ name: String, on: Bool = true, fetching: Bool = false) -> WTGuardList {
        var list = WTGuardList()
        list.id = id
        list.address = "https://lists.example.org/\(id).txt"
        list.name = name
        list.on = on
        list.fetching = fetching
        if !fetching {
            list.inForce = 3
            list.fetchedAt = 1_795_953_600_000
        }
        return list
    }

    /// What a core was asked, in order, of what this page asks.
    static func said(_ requests: [WTRequest.OneOf_Kind]) -> [String] {
        requests.compactMap { request in
            switch request {
            case .queryGuardLists: "query"
            case let .addGuardList(add): "add \(add.address)"
            case let .setGuardListOn(set): "turn \(set.id) \(set.on ? "on" : "off")"
            case let .removeGuardList(remove): "remove \(remove.id)"
            case let .refreshGuardLists(refresh): "refresh \(refresh.id)"
            default: nil
            }
        }
    }

    /// Lets the model's tasks run until `done`, and a moment more in which nothing further
    /// may happen. (Not for Objective-C, which a test case's members otherwise are: what
    /// it would be given there must outlive the call.)
    @nonobjc
    final func settle(until done: () -> Bool = { false }) async {
        for _ in 0 ..< 500 {
            if done() {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        try? await Task.sleep(for: .milliseconds(40))
    }
}

@MainActor
final class GuardListsModelTests: GuardListsModelTestCase {
    /// A core that keeps lists as a core does: it adds what it is sent as a list being
    /// fetched, which has arrived once it has been asked what the lists are so many times
    /// more; turns one and takes one away; and refuses an address that holds the word
    /// "refuse", by the code a test gives.
    private final class Kept: @unchecked Sendable {
        var lists: [WTGuardList] = []
        /// How many times the lists are said with a new list still on its way.
        var asksUntilArrived = 0
        var refusesBy: String?
        /// Says no as a core does when it answers with the error, and not by throwing.
        var answersWithTheError = false
        /// Says "unknown" of any list it is asked to turn or take away, and does neither.
        var knowsNoList = false
    }

    private func core(_ kept: Kept) -> ScriptedCore {
        ScriptedCore { request in
            switch request {
            case .queryGuardLists:
                var said = WTGuardLists()
                said.lists = kept.lists
                if kept.asksUntilArrived > 0 {
                    kept.asksUntilArrived -= 1
                } else {
                    // What was on its way has arrived, from the next time it is said.
                    for index in kept.lists.indices where kept.lists[index].fetching {
                        kept.lists[index].fetching = false
                        kept.lists[index].inForce = 3
                        kept.lists[index].fetchedAt = 1_795_953_600_000
                    }
                }
                return .guardLists(said)
            case let .addGuardList(add):
                if let code = kept.refusesBy, add.address.contains("refuse") {
                    if kept.answersWithTheError {
                        var error = WTError()
                        error.code = code
                        return .error(error)
                    }
                    throw CoreError.refused(code: code, field: "address")
                }
                var list = WTGuardList()
                list.id = UInt64(kept.lists.count + 1)
                list.address = add.address
                list.name = "a list"
                list.on = true
                list.fetching = true
                kept.lists.append(list)
                var added = WTGuardListAdded()
                added.id = list.id
                return .guardListAdded(added)
            case let .setGuardListOn(set):
                guard !kept.knowsNoList, let index = kept.lists.firstIndex(where: { $0.id == set.id }) else {
                    throw CoreError.refused(code: "guard.list_unknown", field: "id")
                }
                kept.lists[index].on = set.on
                return .ack(WTAck())
            case let .removeGuardList(remove):
                guard !kept.knowsNoList else { throw CoreError.refused(code: "guard.list_unknown", field: "id") }
                kept.lists.removeAll { $0.id == remove.id }
                return .ack(WTAck())
            default:
                return .ack(WTAck())
            }
        }
    }

    func testThePageHoldsTheListsTheCoreHasAndAsksNoMoreWhereNoneIsBeingFetched() async {
        let kept = Kept()
        kept.lists = [Self.list(1, "Ads"), Self.list(2, "Privacy", on: false)]
        let core = core(kept)
        let model = GuardListsModel(core: core, again: .milliseconds(5))
        // Before the core has answered: nothing is said of any list, and nothing can be sent.
        XCTAssertFalse(model.loaded)
        XCTAssertTrue(model.lists.isEmpty)
        XCTAssertFalse(model.saysNone, "nobody has said there are none")
        model.address = "https://lists.example.org/more.txt"
        XCTAssertFalse(model.canAdd, "nothing is added to lists nobody has said")
        XCTAssertFalse(model.canUpdate)

        model.reload()
        await settle { model.loaded }
        XCTAssertEqual(model.lists.map(\.name), ["Ads", "Privacy"])
        XCTAssertEqual(model.lists.map(\.on), [true, false])
        XCTAssertFalse(model.saysNone)
        XCTAssertTrue(model.canAdd)
        XCTAssertTrue(model.canUpdate, "one is on")
        XCTAssertNil(model.refusal)
        // Nothing is on its way: asked once, and no more.
        XCTAssertEqual(Self.said(core.requests), ["query"])
    }

    func testWhileAListIsBeingFetchedThePageAsksAgainUntilNoneIs() async {
        let kept = Kept()
        kept.lists = [Self.list(1, "Ads"), Self.list(2, "coming", fetching: true)]
        kept.asksUntilArrived = 1
        let core = core(kept)
        // (Long enough between questions for the first answer to be looked at.)
        let model = GuardListsModel(core: core, again: .milliseconds(150))
        model.reload()
        await settle { model.loaded }
        XCTAssertEqual(model.lists.map(\.fetching), [false, true])
        XCTAssertEqual(core.requests.count, 1, "not asked again at once")
        // Said twice as on its way, and then as arrived: nothing is on its way then, and
        // nothing more is asked.
        await settle { !model.lists.contains(where: \.fetching) }
        XCTAssertEqual(model.lists.map(\.fetching), [false, false])
        XCTAssertEqual(model.lists[1].inForce, 3)
        XCTAssertEqual(Self.said(core.requests), ["query", "query", "query"])
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(core.requests.count, 3, "and no more")
    }

    func testAPageThatHasGoneAsksNothingMore() async {
        let kept = Kept()
        kept.lists = [Self.list(1, "coming", fetching: true)]
        kept.asksUntilArrived = 1000
        let core = core(kept)
        let model = GuardListsModel(core: core, again: .milliseconds(5))
        model.reload()
        await settle { core.requests.count >= 3 }
        model.stop()
        let asked = core.requests.count
        await settle()
        XCTAssertEqual(core.requests.count, asked, "nothing is asked for a page nobody sees")
        // Shown again: asked again, and again while the list is on its way.
        model.reload()
        await settle { core.requests.count >= asked + 3 }
        XCTAssertGreaterThanOrEqual(core.requests.count, asked + 3)
        model.stop()
    }

    func testAnAddressIsSentAsItWasTypedAndTheFieldIsEmptiedWhenItIsTaken() async {
        let kept = Kept()
        kept.asksUntilArrived = 1
        let core = core(kept)
        let model = GuardListsModel(core: core, again: .milliseconds(5))
        model.reload()
        await settle { model.loaded }
        XCTAssertTrue(model.saysNone, "the core has said so")
        XCTAssertFalse(model.canAdd, "there is nothing in the field")
        model.add()
        XCTAssertEqual(Self.said(core.requests), ["query"], "and nothing is sent")

        // Sent as it was typed, spaces and all: what an address is, is the core's to say.
        model.address = " https://lists.example.org/ads.txt "
        XCTAssertTrue(model.canAdd)
        model.add()
        XCTAssertTrue(model.isAdding)
        XCTAssertFalse(model.canAdd, "one at a time")
        await settle { !model.isAdding && model.lists.count == 1 }
        XCTAssertEqual(Self.said(core.requests).prefix(3), ["query", "add  https://lists.example.org/ads.txt ", "query"])
        XCTAssertEqual(model.address, "", "taken: the field is empty")
        XCTAssertNil(model.refusal)
        // The list is among the lists, being fetched, and then arrived.
        XCTAssertEqual(model.lists.map(\.address), [" https://lists.example.org/ads.txt "])
        await settle { model.lists.first?.fetching == false }
        XCTAssertEqual(model.lists.first?.fetching, false)
    }

    func testAnAddressTheCoreRefusesStaysInTheFieldAndTheRefusalIsSaidByItsCode() async {
        let kept = Kept()
        kept.lists = [Self.list(1, "Ads")]
        kept.refusesBy = "guard.list_not_secure"
        let core = core(kept)
        let model = GuardListsModel(core: core, again: .milliseconds(5))
        model.reload()
        await settle { model.loaded }

        for answersWithTheError in [false, true] {
            kept.answersWithTheError = answersWithTheError
            model.address = "http://lists.example.org/refuse.txt"
            model.add()
            await settle { !model.isAdding }
            XCTAssertEqual(model.refusal, "guard.list_not_secure")
            XCTAssertEqual(model.address, "http://lists.example.org/refuse.txt", "what was typed stays")
            XCTAssertEqual(model.lists.map(\.name), ["Ads"], "and nothing has changed")
            XCTAssertTrue(model.canAdd, "it can be mended and sent again")
        }
        // Nothing changed, so nothing was asked again.
        XCTAssertEqual(Self.said(core.requests).filter { $0 == "query" }.count, 1)

        // An address that is taken after a refusal: the refusal is said no more.
        model.address = "https://lists.example.org/ads.txt"
        model.add()
        XCTAssertNil(model.refusal, "from the moment another is sent")
        await settle { !model.isAdding }
        XCTAssertNil(model.refusal)
    }

    func testAnAnswerThatIsNeitherTakenNorRefusedIsSaidAsNotAdded() async {
        // A core that stops, and one that answers with something else.
        let stopped = ScriptedCore { _ in throw CoreError.stopped }
        var model = GuardListsModel(core: stopped, lists: [], address: "https://lists.example.org/ads.txt", refusal: nil)
        model.add()
        await settle { !model.isAdding }
        XCTAssertEqual(model.refusal, "guard.list_not_added")
        XCTAssertEqual(model.address, "https://lists.example.org/ads.txt")

        let other = ScriptedCore { _ in .ack(WTAck()) }
        model = GuardListsModel(core: other, lists: [], address: "https://lists.example.org/ads.txt", refusal: nil)
        model.add()
        await settle { !model.isAdding }
        XCTAssertEqual(model.refusal, "guard.list_not_added")
    }

    func testACodesWordsAreItsOwnOrThoseGivenWhereNoMoreIsKnown() {
        let locale = Locale(identifier: "en")
        let notAdded = Words.errorGuardListNotAdded
        XCTAssertEqual(
            GuardListsModel.words(for: "guard.list_not_secure", else: notAdded, locale),
            Words.errorGuardListNotSecure.string(locale)
        )
        XCTAssertEqual(GuardListsModel.words(for: "guard.list_exists", else: notAdded, locale), Words.errorGuardListExists.string(locale))
        XCTAssertEqual(GuardListsModel.words(for: "guard.lists_full", else: notAdded, locale), Words.errorGuardListsFull.string(locale))
        XCTAssertEqual(GuardListsModel.words(for: "guard.list_address", else: notAdded, locale), Words.errorGuardListAddress.string(locale))
        // A code with no words of its own is never shown as itself.
        XCTAssertEqual(GuardListsModel.words(for: "guard.list_not_this_device", else: notAdded, locale), notAdded.string(locale))
        XCTAssertEqual(
            GuardListsModel.words(for: "guard.list_not_kept", else: Words.errorGuardListFailed, locale),
            Words.errorGuardListFailed.string(locale)
        )
        // Every code a list's fetch fails by has words.
        for code in ["unreachable", "not_found", "too_long", "not_text", "not_secure", "failed"] {
            XCTAssertNotNil(Word(named: "error.guard.list_" + code), code)
        }
        XCTAssertNotEqual(Words.errorGuardListUnreachable.string(locale), Words.errorGuardListFailed.string(locale))
    }

    func testWhatIsSaidOfAListIsWhatTheCoreSaysOfItAndNoCountOfOneThatIsOff() {
        var list = WTGuardList()
        list.id = 1
        list.on = true
        // Added, and neither arrived nor on its way (a fetch the shell could not begin).
        XCTAssertEqual(GuardListsModel.lines(of: list), [.never])
        // On its way for the first time: that, and nothing of when.
        list.fetching = true
        XCTAssertEqual(GuardListsModel.lines(of: list), [.fetching])
        // Arrived, every line a rule: its count, and when.
        list.fetching = false
        list.fetchedAt = 1_795_953_600_000
        list.inForce = 3
        XCTAssertEqual(GuardListsModel.lines(of: list), [.inForce(3), .fetched(1_795_953_600_000)])
        // With lines Guard cannot use here: those too.
        list.unused = 2
        XCTAssertEqual(GuardListsModel.lines(of: list), [.inForce(3), .unused(2), .fetched(1_795_953_600_000)])
        // Being fetched again: said first, with what arrived before.
        list.fetching = true
        XCTAssertEqual(GuardListsModel.lines(of: list), [.fetching, .inForce(3), .unused(2), .fetched(1_795_953_600_000)])
        // That fetch failed: why, by the core's code, and what arrived before is still there.
        list.fetching = false
        list.error = "guard.list_unreachable"
        XCTAssertEqual(
            GuardListsModel.lines(of: list),
            [.failed("guard.list_unreachable"), .inForce(3), .unused(2), .fetched(1_795_953_600_000)]
        )
        // And while it is tried again, the failure before is not said.
        list.fetching = true
        XCTAssertEqual(GuardListsModel.lines(of: list), [.fetching, .inForce(3), .unused(2), .fetched(1_795_953_600_000)])
        // Off: the core counts it all the same, and nothing of it is said to be in force.
        list.fetching = false
        list.on = false
        XCTAssertEqual(GuardListsModel.lines(of: list), [.failed("guard.list_unreachable"), .fetched(1_795_953_600_000)])
        // One that never arrived, and failed: why, and that it never has.
        var none = WTGuardList()
        none.on = true
        none.error = "guard.list_not_found"
        XCTAssertEqual(GuardListsModel.lines(of: none), [.failed("guard.list_not_found"), .never])
    }

    func testASwitchAndRemoveAreSaidAtOnceAndThenAsTheCoreSays() async {
        let kept = Kept()
        kept.lists = [Self.list(1, "Ads"), Self.list(2, "Privacy"), Self.list(3, "Annoyances")]
        let core = core(kept)
        let model = GuardListsModel(core: core, again: .milliseconds(5))
        model.reload()
        await settle { model.loaded }

        // Off: said before the core has answered, sent, and then asked for.
        model.turn(2, on: false)
        XCTAssertEqual(model.lists.map(\.on), [true, false, true], "at once")
        await settle { core.requests.count == 3 }
        XCTAssertEqual(Self.said(core.requests), ["query", "turn 2 off", "query"])
        XCTAssertEqual(model.lists.map(\.on), [true, false, true])
        XCTAssertEqual(kept.lists.map(\.on), [true, false, true])
        // On again.
        model.turn(2, on: true)
        await settle { core.requests.count == 5 }
        XCTAssertEqual(Self.said(core.requests).suffix(2), ["turn 2 on", "query"])
        XCTAssertEqual(model.lists.map(\.on), [true, true, true])

        // Taken away: gone at once, and gone from what the core says.
        model.remove(1)
        XCTAssertEqual(model.lists.map(\.name), ["Privacy", "Annoyances"], "at once")
        await settle { core.requests.count == 7 }
        XCTAssertEqual(Self.said(core.requests).suffix(2), ["remove 1", "query"])
        XCTAssertEqual(model.lists.map(\.name), ["Privacy", "Annoyances"])

        // A core that will do neither: what was said at once is unsaid when the core is
        // asked, for the page shows what the core says.
        kept.knowsNoList = true
        model.turn(2, on: false)
        model.remove(3)
        XCTAssertEqual(model.lists.map(\.name), ["Privacy"])
        XCTAssertEqual(model.lists.map(\.on), [false])
        await settle { model.lists.count == 2 }
        XCTAssertEqual(model.lists.map(\.name), ["Privacy", "Annoyances"])
        XCTAssertEqual(model.lists.map(\.on), [true, true])
        // Two things asked one after the other are followed by one question, the last's.
        XCTAssertEqual(Self.said(core.requests).suffix(3), ["turn 2 off", "remove 3", "query"])
    }

    func testUpdateNowAsksForEveryListThatIsOnWhereThereIsOne() async {
        let kept = Kept()
        kept.lists = [Self.list(1, "Ads", on: false)]
        let core = core(kept)
        let model = GuardListsModel(core: core, again: .milliseconds(5))
        model.reload()
        await settle { model.loaded }
        // No list is on: there is nothing to ask for, and nothing is asked.
        XCTAssertFalse(model.canUpdate)
        model.update()
        await settle()
        XCTAssertEqual(Self.said(core.requests), ["query"])

        model.turn(1, on: true)
        await settle { core.requests.count == 3 }
        XCTAssertTrue(model.canUpdate)
        // Every list that is on: asked for with no list's id. And the lists are asked for.
        model.update()
        await settle { core.requests.count == 5 }
        XCTAssertEqual(Self.said(core.requests).suffix(2), ["refresh 0", "query"])
    }

    func testThePageIsAskedForFromThePanelAndFromTheCommandBarAndPutAway() async {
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
            default:
                return .ack(WTAck())
            }
        }
        let model = BrowserModel(session: BrowserSession(core: core, engine: WebKitEngine()))
        await model.open()
        XCTAssertFalse(model.asksForLists)

        // The command bar offers it by name and words, with no page open; chosen, it opens.
        let command = model.barCommands().first { $0.name == "guard.lists" }
        XCTAssertEqual(command?.words, Words.listsCommand)
        command?.action()
        XCTAssertTrue(model.asksForLists)
        XCTAssertFalse(model.asksForRules, "the page of rules is another page")
        XCTAssertFalse(model.showsGuard, "the panel is not asked for by it")
        model.closeGuardLists()
        XCTAssertFalse(model.asksForLists)

        // From the panel's side: the same page.
        model.openGuardLists()
        XCTAssertTrue(model.asksForLists)
        XCTAssertFalse(model.asksForRules)
    }
}
