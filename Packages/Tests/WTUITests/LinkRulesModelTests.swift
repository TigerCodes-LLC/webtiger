// The page of link rules (087 §3.6), its model against a core whose answers the test holds
// back: the Spaces and the rules asked for and said as sentences; a rule sent as it was
// typed; a refusal in words, with what was typed kept; a rule taken away at once and then as
// the core says; answers that are out of date; and the way to the page.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class LinkRulesModelTests: XCTestCase {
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

        /// Refuses the question that was asked `number`th, as a core does: by throwing.
        func refuse(_ number: Int, by code: String) {
            lock.withLock { waiting.removeValue(forKey: number) }?.resume(throwing: CoreError.refused(code: code, field: ""))
        }

        func report(_: WTEngineEvent) {}

        func navigationVerdict(for _: String, webViewID _: UInt64, mainFrame _: Bool, userGesture _: Bool) -> NavigationVerdict {
            .allow
        }

        func stop() {}
    }

    private let english = Locale(identifier: "en")

    /// Spaces as a core says them: the app's own, with no name; Work; and Play.
    private var spaces: WTResponse.OneOf_Kind {
        var page = WTSpacesPage()
        page.spaces = ["", "Work", "Play"].enumerated().map { place, name in
            var space = WTSpaceSummary()
            space.spaceID = UInt64(place + 1)
            space.name = name
            return space
        }
        return .spacesPage(page)
    }

    private func rule(_ id: UInt64, _ pattern: String, _ how: WTLinkRuleHow, _ space: UInt64) -> WTLinkRule {
        var rule = WTLinkRule()
        rule.id = id
        rule.pattern = pattern
        rule.how = how
        rule.spaceID = space
        return rule
    }

    private func rules(_ rules: [WTLinkRule]) -> WTResponse.OneOf_Kind {
        var said = WTLinkRules()
        said.rules = rules
        return .linkRules(said)
    }

    /// What a core was asked, in order, of what this page asks.
    private func said(_ core: HeldCore) -> [String] {
        core.requests.compactMap { request in
            switch request {
            case .querySpaces: "spaces"
            case .queryLinkRules: "rules"
            case let .addLinkRule(add): "add \(add.how == .is ? "is" : "contains") <\(add.pattern)> -> \(add.spaceID)"
            case let .removeLinkRule(remove): "remove \(remove.id)"
            default: nil
            }
        }
    }

    /// What the page says: each rule's sentence, in order.
    private func sentences(_ model: LinkRulesModel) -> [String] {
        model.rows.map { LinkRulesModel.sentence($0, english) }
    }

    /// Lets the model's tasks run until `done`, and a moment more in which nothing further
    /// may happen.
    private func settle(until done: () -> Bool = { false }) async {
        for _ in 0 ..< 500 {
            if done() {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        try? await Task.sleep(for: .milliseconds(40))
    }

    /// A model that has been told the Spaces and `known`: the first two questions answered.
    private func loaded(_ core: HeldCore, shown: UInt64 = 2, _ known: [WTLinkRule] = []) async -> LinkRulesModel {
        let model = LinkRulesModel(core: core, shown: shown)
        model.reload()
        await settle { core.held == 2 }
        core.answer(1, with: spaces)
        core.answer(2, with: rules(known))
        await settle { model.loaded }
        return model
    }

    func testTheSpacesAndTheRulesAreAskedForAndEachRuleIsSaidAsASentence() async {
        let core = HeldCore()
        let model = LinkRulesModel(core: core, shown: 2)
        model.reload()
        await settle { core.held == 2 }
        XCTAssertEqual(said(core), ["spaces", "rules"])
        // Until the core has answered both, nothing is said: not that there are no rules.
        XCTAssertFalse(model.loaded)
        XCTAssertFalse(model.saysNone)
        XCTAssertFalse(model.canAdd)
        // Nor can a rule be added yet, whatever is typed: there is no Space to name.
        model.pattern = "meet"
        XCTAssertFalse(model.canAdd)
        model.add()
        XCTAssertEqual(said(core), ["spaces", "rules"])
        model.pattern = ""
        core.answer(2, with: rules([rule(4, "tracker.example.com", .contains, 2), rule(9, "example.com/board", .is, 1)]))
        await settle()
        XCTAssertFalse(model.loaded, "the rules alone are not enough: their Spaces have no names yet")
        XCTAssertEqual(model.rows, [])
        core.answer(1, with: spaces)
        await settle { model.loaded }
        XCTAssertFalse(model.saysNone)
        XCTAssertEqual(model.rows.map(\.id), [4, 9])
        // The Space the app made, which has no name, is said by the shell's word for it.
        XCTAssertEqual(
            sentences(model),
            ["Addresses that contain “tracker.example.com” open in Work", "The address “example.com/board” opens in Home"]
        )
        XCTAssertEqual(model.spaces.map { SpaceName.shown($0.name, locale: english) }, ["Home", "Work", "Play"])
        XCTAssertEqual(model.space, 2, "a new rule names the Space the window shows, until another is chosen")
        XCTAssertEqual(model.how, .contains)
    }

    func testWithNoRulesThePageSaysSoAndARuleForASpaceNobodyHasSaidOfSaysNothing() async {
        let core = HeldCore()
        let none = await loaded(core)
        XCTAssertTrue(none.saysNone)
        XCTAssertEqual(none.rows, [])
        // A rule that names a Space the page was not told of: nothing is said of it, and
        // the page does not say there are no rules.
        let other = HeldCore()
        let model = await loaded(other, [rule(1, "meet", .contains, 77), rule(2, "tracker", .contains, 3)])
        XCTAssertEqual(sentences(model), ["Addresses that contain “tracker” open in Play"])
        XCTAssertFalse(model.saysNone)
        // A window that shows a Space the core does not list (none does): the first is chosen.
        let lost = HeldCore()
        let elsewhere = await loaded(lost, shown: 99)
        XCTAssertEqual(elsewhere.space, 1)
    }

    func testARuleIsSentAsItWasTypedAndTheRulesAreAskedForAgain() async {
        let core = HeldCore()
        let model = await loaded(core)
        // Nothing typed: nothing to send.
        XCTAssertFalse(model.canAdd)
        model.add()
        XCTAssertEqual(said(core).count, 2)
        // Typed, with the other way of looking and another Space chosen.
        model.pattern = "  Example.com/Board "
        model.how = .is
        model.space = 3
        XCTAssertTrue(model.canAdd)
        model.add()
        await settle { core.held == 1 }
        XCTAssertEqual(said(core).last, "add is <  Example.com/Board > -> 3", "as it was typed: what a rule's text is is the core's to say")
        // On its way: not sent twice.
        XCTAssertTrue(model.isAdding)
        XCTAssertFalse(model.canAdd)
        model.add()
        XCTAssertEqual(said(core).count, 3)
        var added = WTLinkRuleAdded()
        added.id = 5
        core.answer(3, with: .linkRuleAdded(added))
        await settle { core.held == 2 }
        // Taken: the field is emptied, and the Spaces and the rules are asked for again.
        XCTAssertFalse(model.isAdding)
        XCTAssertEqual(model.pattern, "")
        XCTAssertNil(model.refusal)
        XCTAssertEqual(Array(said(core).suffix(2)), ["spaces", "rules"])
        core.answer(4, with: spaces)
        core.answer(5, with: rules([rule(5, "example.com/board", .is, 3)]))
        await settle { !model.rows.isEmpty }
        XCTAssertEqual(sentences(model), ["The address “example.com/board” opens in Play"])
        // The choices are as they were left, for the next rule.
        XCTAssertEqual(model.how, .is)
        XCTAssertEqual(model.space, 3)
    }

    func testARefusedRuleIsSaidInWordsAndWhatWasTypedStays() async {
        let core = HeldCore()
        let model = await loaded(core, [rule(1, "meet", .contains, 2)])
        model.pattern = "meet"
        model.add()
        await settle { core.held == 1 }
        core.refuse(3, by: "link_rule.exists")
        await settle { model.refusal != nil }
        XCTAssertEqual(model.refusal, "link_rule.exists")
        XCTAssertEqual(model.pattern, "meet", "what was typed stays in the field")
        XCTAssertFalse(model.isAdding)
        XCTAssertEqual(said(core).count, 3, "nothing changed: the rules are not asked for again")
        XCTAssertEqual(sentences(model), ["Addresses that contain “meet” open in Work"])
        // A core that answers with the error says the same; one that answers with
        // something else, or that nothing reaches, could not add the rule.
        model.add()
        await settle { core.held == 1 }
        XCTAssertNil(model.refusal, "the last refusal is not said of the next try")
        var error = WTError()
        error.code = "link_rule.too_many"
        core.answer(4, with: .error(error))
        await settle { model.refusal != nil }
        XCTAssertEqual(model.refusal, "link_rule.too_many")
        model.add()
        await settle { core.held == 1 }
        core.answer(5, with: .ack(WTAck()))
        await settle { model.refusal != nil }
        XCTAssertEqual(model.refusal, "link_rule.not_added")
        // Each code has its own words; one never heard of has those of a rule that could
        // not be added. Never the code's text.
        let words = [
            "link_rule.pattern_empty": "Type the text to look for.",
            "link_rule.pattern_long": "That is too long for a rule.",
            "link_rule.exists": "There is such a rule already.",
            "link_rule.too_many": "There are as many rules as there may be. Remove one to add another.",
            "link_rule.not_added": "The rule couldn’t be added.",
            "space.unknown": "That Space isn’t there any more.",
            "something.else": "The rule couldn’t be added.",
        ]
        for (code, said) in words {
            XCTAssertEqual(LinkRulesModel.words(for: code, english), said, code)
        }
    }

    func testWhatIsTypedWhileARuleIsOnItsWayIsKept() async {
        let core = HeldCore()
        let model = await loaded(core)
        model.pattern = "meet"
        model.add()
        await settle { core.held == 1 }
        // Another is begun before the first is answered: it is not emptied away.
        model.pattern = "tracker"
        var added = WTLinkRuleAdded()
        added.id = 1
        core.answer(3, with: .linkRuleAdded(added))
        await settle { !model.isAdding }
        XCTAssertEqual(model.pattern, "tracker")
    }

    func testARuleIsTakenAwayAtOnceAndThenTheRulesAreAsTheCoreSays() async {
        let core = HeldCore()
        let both = [rule(1, "meet", .contains, 2), rule(2, "tracker", .contains, 3)]
        let model = await loaded(core, both)
        // The rules are asked for, and before that is answered one is taken away.
        model.reload()
        await settle { core.held == 2 }
        model.remove(1)
        XCTAssertEqual(model.rows.map(\.id), [2], "gone at once")
        await settle { core.held == 3 }
        XCTAssertEqual(said(core).last, "remove 1")
        // The older question's answers arrive: they are of what was so before, and are not shown.
        core.answer(3, with: spaces)
        core.answer(4, with: rules(both))
        await settle()
        XCTAssertEqual(model.rows.map(\.id), [2], "an answer to an older question is out of date")
        // The removal is answered, whatever with: the rules are asked for, and shown.
        core.refuse(5, by: "link_rule.unknown")
        await settle { core.held == 2 }
        XCTAssertEqual(Array(said(core).suffix(2)), ["spaces", "rules"])
        core.answer(6, with: spaces)
        core.answer(7, with: rules([rule(2, "tracker, as the core says it", .contains, 3)]))
        await settle { model.rows.first?.pattern != "tracker" }
        XCTAssertEqual(sentences(model), ["Addresses that contain “tracker, as the core says it” open in Play"])
    }

    func testAPageThatHasGoneShowsNothingOfWhatIsAnsweredAfter() async {
        let core = HeldCore()
        let model = LinkRulesModel(core: core, shown: 2)
        model.reload()
        await settle { core.held == 2 }
        model.stop()
        core.answer(1, with: spaces)
        core.answer(2, with: rules([rule(1, "meet", .contains, 2)]))
        await settle()
        XCTAssertFalse(model.loaded)
        XCTAssertEqual(model.rows, [])
        // And a rule taken away as the page goes is not followed by a question.
        let other = HeldCore()
        let shown = await loaded(other, [rule(1, "meet", .contains, 2)])
        shown.remove(1)
        await settle { other.held == 1 }
        shown.stop()
        other.answer(3, with: .ack(WTAck()))
        await settle()
        XCTAssertEqual(said(other), ["spaces", "rules", "remove 1"])
    }

    func testTheCommandOpensThePageInAWindowThatKeepsWhatItHasAndAPrivateWindowHasNone() async {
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
        // Before its window is open there is nothing to open the page over.
        XCTAssertFalse(model.canMakeLinkRules)
        model.openLinkRules()
        XCTAssertFalse(model.asksForLinkRules)
        await model.open()
        XCTAssertTrue(model.canMakeLinkRules)
        let command = model.barCommands().first { $0.name == "links.rules" }
        XCTAssertEqual(command?.words.string(english), "Link Rules")
        command?.action()
        XCTAssertTrue(model.asksForLinkRules)
        model.closeLinkRules()
        XCTAssertFalse(model.asksForLinkRules)
        // A private window: no command, and no page.
        model.isPrivate = true
        XCTAssertFalse(model.canMakeLinkRules)
        XCTAssertNil(model.barCommands().first { $0.name == "links.rules" })
        model.openLinkRules()
        XCTAssertFalse(model.asksForLinkRules)
    }
}
