// The page of your rules (079), the model against a scripted core: the rules the core has,
// and what it says of them; saving, which sends the whole text and then asks again; a
// refusal, said in words, with what was typed kept; and the ways to the page.
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class GuardRulesModelTests: XCTestCase {
    /// A core that keeps the rules it is sent, and says of them what a test tells it to:
    /// how many are in force and how many cannot be used. It refuses a text that holds the
    /// word "refuse", by the code a test gives.
    private final class Kept: @unchecked Sendable {
        var text = ""
        var counts: (UInt32, UInt32) = (0, 0)
        var refusesBy: String?
        /// Says no as a core does when it answers with the error, and not by throwing.
        var answersWithTheError = false
    }

    private func core(_ kept: Kept) -> ScriptedCore {
        ScriptedCore { request in
            switch request {
            case .queryGuardRules:
                var rules = WTGuardRules()
                rules.text = kept.text
                rules.inForce = kept.counts.0
                rules.unused = kept.counts.1
                return .guardRules(rules)
            case let .setGuardRules(set):
                if let code = kept.refusesBy, set.text.contains("refuse") {
                    if kept.answersWithTheError {
                        var error = WTError()
                        error.code = code
                        return .error(error)
                    }
                    throw CoreError.refused(code: code, field: "text")
                }
                kept.text = set.text
                return .ack(WTAck())
            default:
                return .ack(WTAck())
            }
        }
    }

    /// What the core was asked, in order, of what this page asks.
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request in
            switch request {
            case .queryGuardRules: "query"
            case let .setGuardRules(set): "set \(set.text.count)"
            default: nil
            }
        }
    }

    /// Lets the model's tasks run until `done`, and a moment more in which nothing further
    /// may happen.
    private func settle(until done: () -> Bool) async {
        for _ in 0 ..< 500 {
            if done() {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        try? await Task.sleep(for: .milliseconds(20))
    }

    func testThePageHoldsTheRulesTheCoreHasAndWhatItSaysOfThem() async {
        let kept = Kept()
        kept.text = "! mine\n||ads.example.com^\nshop.example.org##+js(nowebrtc)\n"
        kept.counts = (1, 1)
        let core = core(kept)
        let model = GuardRulesModel(core: core)
        // Before the core has answered: nothing is said, and nothing can be saved.
        XCTAssertFalse(model.loaded)
        XCTAssertFalse(model.saysCounts)
        model.text = "typed too soon"
        XCTAssertFalse(model.hasChanges)
        XCTAssertFalse(model.canSave)
        model.save()

        model.reload()
        await settle { model.loaded }

        // The field holds the rules, and the counts are the core's. (What was typed before
        // the core had said anything was typed over nothing, and is not kept.)
        XCTAssertEqual(model.text, kept.text)
        XCTAssertEqual(model.saved, kept.text)
        XCTAssertEqual(model.inForce, 1)
        XCTAssertEqual(model.unused, 1)
        XCTAssertTrue(model.saysCounts)
        XCTAssertFalse(model.hasChanges)
        XCTAssertFalse(model.canSave)
        XCTAssertNil(model.refusal)
        XCTAssertEqual(asked(core), ["query"], "nothing was sent by a page that only opened")
    }

    func testWithNoRulesNothingIsSaidOfAny() async {
        let kept = Kept()
        let core = core(kept)
        let model = GuardRulesModel(core: core)
        model.reload()
        await settle { model.loaded }
        XCTAssertEqual(model.text, "")
        XCTAssertFalse(model.saysCounts, "no rules: no count of them")
        // Only blank lines are no rules either.
        kept.text = "\n  \n"
        model.reload()
        await settle { model.saved == kept.text }
        XCTAssertFalse(model.saysCounts)
    }

    func testSavingSendsTheWholeTextAndThenAsksWhatTheRulesAre() async {
        let kept = Kept()
        kept.text = "||ads.example.com^\n"
        kept.counts = (1, 0)
        let core = core(kept)
        let model = GuardRulesModel(core: core)
        model.reload()
        await settle { model.loaded }

        // Typed: the text differs from what is saved, and can be saved.
        let typed = "||ads.example.com^\n||tracker.example.net^\nnot a rule ##\n"
        model.text = typed
        XCTAssertTrue(model.hasChanges)
        XCTAssertTrue(model.canSave)
        XCTAssertEqual(model.inForce, 1, "the counts are of what is saved, not of what is typed")

        // What the core will say of the new rules.
        kept.counts = (2, 1)
        model.save()
        await settle { model.inForce == 2 }

        // The whole text was sent, once; and then the core was asked what the rules are.
        XCTAssertEqual(asked(core), ["query", "set \(typed.count)", "query"])
        XCTAssertEqual(kept.text, typed)
        XCTAssertEqual(model.saved, typed)
        XCTAssertEqual(model.text, typed)
        XCTAssertFalse(model.hasChanges)
        XCTAssertFalse(model.canSave)
        XCTAssertFalse(model.isSaving)
        XCTAssertEqual(model.inForce, 2)
        XCTAssertEqual(model.unused, 1)
        XCTAssertNil(model.refusal)

        // Nothing changed: nothing more is sent, whoever asks.
        model.save()
        await settle { false }
        XCTAssertEqual(asked(core).count, 3)

        // Taken away: an empty text is saved like any other, and nothing is said of none.
        model.text = ""
        kept.counts = (0, 0)
        model.save()
        await settle { !model.saysCounts }
        XCTAssertEqual(kept.text, "")
        XCTAssertFalse(model.saysCounts)
    }

    func testWhatIsTypedWhileTheRulesAreOnTheirWayIsKept() async {
        let kept = Kept()
        let core = core(kept)
        let model = GuardRulesModel(core: core)
        model.reload()
        await settle { model.loaded }

        model.text = "||ads.example.com^\n"
        kept.counts = (1, 0)
        model.save()
        XCTAssertTrue(model.isSaving)
        XCTAssertFalse(model.canSave, "one text at a time")
        // More is typed before the core has answered.
        model.text = "||ads.example.com^\n||more.example.net^\n"
        await settle { model.inForce == 1 }

        // What was sent is saved; what was typed since is still in the field, and unsaved.
        XCTAssertEqual(model.saved, "||ads.example.com^\n")
        XCTAssertEqual(model.text, "||ads.example.com^\n||more.example.net^\n")
        XCTAssertTrue(model.hasChanges)
        XCTAssertTrue(model.canSave)
    }

    func testARefusalIsSaidInWordsAndWhatWasTypedStays() async {
        for answersWithTheError in [false, true] {
            let kept = Kept()
            kept.text = "||ads.example.com^\n"
            kept.counts = (1, 0)
            kept.refusesBy = "guard.rules_too_long"
            kept.answersWithTheError = answersWithTheError
            let core = core(kept)
            let model = GuardRulesModel(core: core)
            model.reload()
            await settle { model.loaded }

            let typed = "||ads.example.com^\n! refuse this\n"
            model.text = typed
            model.save()
            await settle { model.refusal != nil }

            // Refused by its code: nothing changed, the text is still there to be cut down,
            // and the core was not asked again for rules that did not change.
            XCTAssertEqual(model.refusal, "guard.rules_too_long")
            XCTAssertEqual(model.text, typed)
            XCTAssertEqual(model.saved, "||ads.example.com^\n")
            XCTAssertEqual(kept.text, "||ads.example.com^\n")
            XCTAssertTrue(model.hasChanges)
            XCTAssertTrue(model.canSave)
            XCTAssertEqual(model.inForce, 1)
            XCTAssertEqual(asked(core), ["query", "set \(typed.count)"])

            // Cut down and sent again: taken, and the refusal is said no more.
            model.text = "||ads.example.com^\n||b.example.net^\n"
            kept.counts = (2, 0)
            model.save()
            await settle { model.inForce == 2 }
            XCTAssertNil(model.refusal)
            XCTAssertEqual(model.saved, "||ads.example.com^\n||b.example.net^\n")
        }
    }

    func testARefusalsWordsAreTheCodesOwnOrThatNoMoreIsKnown() async {
        XCTAssertEqual(GuardRulesModel.words(for: "guard.rules_too_long"), Words.errorGuardRulesTooLong.string())
        XCTAssertEqual(GuardRulesModel.words(for: "guard.rules_failed"), Words.errorGuardRulesFailed.string())
        XCTAssertEqual(GuardRulesModel.words(for: "no.such.code"), Words.errorGuardRulesFailed.string(), "never the code's text")

        // A core that fails in some other way: said as "could not be saved".
        let kept = Kept()
        kept.refusesBy = "store.unreadable"
        let core = core(kept)
        let model = GuardRulesModel(core: core)
        model.reload()
        await settle { model.loaded }
        model.text = "refuse"
        model.save()
        await settle { model.refusal != nil }
        XCTAssertEqual(GuardRulesModel.words(for: model.refusal ?? ""), Words.errorGuardRulesFailed.string())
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
        XCTAssertFalse(model.asksForRules)

        // The command bar offers it by name and words, with no page open; chosen, it opens.
        let command = model.barCommands().first { $0.name == "guard.rules" }
        XCTAssertEqual(command?.words, Words.rulesCommand)
        command?.action()
        XCTAssertTrue(model.asksForRules)
        XCTAssertFalse(model.showsGuard, "the panel is not asked for by it")
        model.closeGuardRules()
        XCTAssertFalse(model.asksForRules)

        // From the panel's side: the same page.
        model.openGuardRules()
        XCTAssertTrue(model.asksForRules)
    }
}
