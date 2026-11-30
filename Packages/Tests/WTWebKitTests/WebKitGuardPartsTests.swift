// Guard's list in parts, on WebKit (081 §3.4), against the real engine and the test site. A
// list of the public lists' size is more than a message of the contract carries, so the core
// hands it over in parts, one after another; each is a list of WebKit's by itself. Held here:
// the parts are in force together when the last has been taken, and not before; a new list
// takes the old one's place at a stroke; where WebKit will not take one part, none is in
// force; and parts that are nobody's any more are let go.
//
// The core's part is played by the test, which hands the parts over as the core does. What
// WebKit does with several lists on a web view is `WebKitListPartsTests`'; how the core cuts
// a list is the core's suite's.
import WebKit
import WTContract
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitGuardPartsTests: RuleListTestCase {
    private let everything: Set = ["/kinds/style", "/kinds/face", "/kinds/picture", "/kinds/frame", "/kinds/script", "/kinds/data"]

    /// A part as the core hands one over: `number` of `count`, with rules that refuse what
    /// these patterns find, and then the rule for a page's own document.
    private func part(_ number: UInt32, of count: UInt32, refusing patterns: [String], named name: String? = nil) -> WTGuardRuleList {
        var list = WTGuardRuleList()
        list.rules = "[" + (patterns.map { rule($0) } + [forAPagesOwnDocument]).joined(separator: ",") + "]"
        list.name = name ?? "guard-test-\(UUID().uuidString.lowercased())"
        list.kept = UInt32(patterns.count)
        list.part = number
        list.parts = count
        return list
    }

    /// Hands an engine a part, as the core does: "ack", or the code it was refused with.
    @discardableResult
    private func hand(_ list: WTGuardRuleList, to engine: WebKitEngine? = nil) async -> String {
        switch await (engine ?? self.engine).answer(.guardRuleList(list)) {
        case .ack: "ack"
        case let .error(error): error.code
        default: "another answer"
        }
    }

    /// Has a web view load the page of kinds (again, when it is there already), and says
    /// what the page then asked the site for.
    private func fetched(by id: UInt64, expecting expected: Set<String>) async -> Set<String> {
        let mark = site.requests.count
        await load(id, site.url("/kinds"))
        return await asked(under: "/kinds/", since: mark, expecting: expected)
    }

    private func all(but paths: String...) -> Set<String> {
        everything.subtracting(paths)
    }

    func testThePartsAreInForceTogetherWhenTheLastHasBeenTakenAndNotBefore() async {
        await create(1)
        var found = await fetched(by: 1, expecting: everything)
        XCTAssertEqual(found, everything, "with no list")

        // The first of two is taken, and nothing is in force yet: a list is all of its
        // parts, or it is not the list.
        var answer = await hand(part(1, of: 2, refusing: ["/kinds/picture"]))
        XCTAssertEqual(answer, "ack")
        found = await fetched(by: 1, expecting: everything)
        XCTAssertEqual(found, everything, "one part of two is no list")

        // The second: both are in force when it is answered, in the web view there was, and
        // each refuses what it names.
        answer = await hand(part(2, of: 2, refusing: ["/kinds/script"]))
        XCTAssertEqual(answer, "ack")
        found = await fetched(by: 1, expecting: all(but: "/kinds/picture", "/kinds/script"))
        XCTAssertEqual(found, all(but: "/kinds/picture", "/kinds/script"))
        XCTAssertEqual(lastTitle(1), "Kinds", "the page itself is shown")
        // And in a web view made after.
        await create(2)
        found = await fetched(by: 2, expecting: all(but: "/kinds/picture", "/kinds/script"))
        XCTAssertEqual(found, all(but: "/kinds/picture", "/kinds/script"))
    }

    func testANewListTakesTheOldOnesPlaceAtAStrokeAndNoListTakesThemAllAway() async {
        await hand(part(1, of: 2, refusing: ["/kinds/picture"]))
        await hand(part(2, of: 2, refusing: ["/kinds/script"]))
        await create(1)
        var found = await fetched(by: 1, expecting: all(but: "/kinds/picture", "/kinds/script"))
        XCTAssertEqual(found, all(but: "/kinds/picture", "/kinds/script"))

        // Another list of as many parts, of other rules: in the old one's place.
        await hand(part(1, of: 2, refusing: ["/kinds/frame"]))
        await hand(part(2, of: 2, refusing: ["/kinds/picture"]))
        found = await fetched(by: 1, expecting: all(but: "/kinds/frame", "/kinds/picture"))
        XCTAssertEqual(found, all(but: "/kinds/frame", "/kinds/picture"), "two parts in the place of two")
        await hand(part(1, of: 2, refusing: ["/kinds/picture"]))
        await hand(part(2, of: 2, refusing: ["/kinds/script"]))

        // Another list is on its way, in three parts. While it comes, the old one holds.
        await hand(part(1, of: 3, refusing: ["/kinds/style"]))
        await hand(part(2, of: 3, refusing: ["/kinds/face"]))
        found = await fetched(by: 1, expecting: all(but: "/kinds/picture", "/kinds/script"))
        XCTAssertEqual(found, all(but: "/kinds/picture", "/kinds/script"), "the old list, while the new one is coming")
        // Its last part: the new one is in force, all of it, and nothing of the old.
        await hand(part(3, of: 3, refusing: ["/kinds/data"]))
        found = await fetched(by: 1, expecting: all(but: "/kinds/style", "/kinds/face", "/kinds/data"))
        XCTAssertEqual(found, all(but: "/kinds/style", "/kinds/face", "/kinds/data"))

        // One list where there were three parts: a core that says nothing of parts.
        var one = part(0, of: 0, refusing: ["/kinds/frame"])
        one.part = 0
        await hand(one)
        found = await fetched(by: 1, expecting: all(but: "/kinds/frame"))
        XCTAssertEqual(found, all(but: "/kinds/frame"))

        // No rules: said with no name and no list. Nothing is held against anything.
        await hand(part(1, of: 2, refusing: ["/kinds/picture"]))
        await hand(part(2, of: 2, refusing: ["/kinds/script"]))
        let answer = await hand(WTGuardRuleList())
        XCTAssertEqual(answer, "ack")
        found = await fetched(by: 1, expecting: everything)
        XCTAssertEqual(found, everything)
    }

    func testWhereWebKitWillNotTakeOnePartNoneIsInForce() async {
        await hand(part(1, of: 1, refusing: ["/kinds/picture"]))
        await create(1)
        var found = await fetched(by: 1, expecting: all(but: "/kinds/picture"))
        XCTAssertEqual(found, all(but: "/kinds/picture"))

        // The second of three is one WebKit will not compile (an "or" in its pattern): it is
        // answered with the code, and so is the last, for the list is not in force. Nothing
        // is: neither what was taken of the new list, nor the old one.
        var answers: [String] = []
        await answers.append(hand(part(1, of: 3, refusing: ["/kinds/style"])))
        await answers.append(hand(part(2, of: 3, refusing: ["a|b"])))
        await answers.append(hand(part(3, of: 3, refusing: ["/kinds/data"])))
        XCTAssertEqual(answers, ["ack", "guard.rule_list", "guard.rule_list"])
        found = await fetched(by: 1, expecting: everything)
        XCTAssertEqual(found, everything, "Guard is off, as when the one list will not compile")

        // The last alone refused: the same.
        answers = []
        await answers.append(hand(part(1, of: 2, refusing: ["/kinds/style"])))
        await answers.append(hand(part(2, of: 2, refusing: ["a|b"])))
        XCTAssertEqual(answers, ["ack", "guard.rule_list"])
        found = await fetched(by: 1, expecting: everything)
        XCTAssertEqual(found, everything)

        // And a list that is taken whole after that is in force.
        answers = []
        await answers.append(hand(part(1, of: 2, refusing: ["/kinds/style"])))
        await answers.append(hand(part(2, of: 2, refusing: ["/kinds/data"])))
        XCTAssertEqual(answers, ["ack", "ack"])
        found = await fetched(by: 1, expecting: all(but: "/kinds/style", "/kinds/data"))
        XCTAssertEqual(found, all(but: "/kinds/style", "/kinds/data"))
    }

    func testAPartCompiledBeforeIsFoundAgainByItsNameAndPartsThatAreNobodysAreLetGo() async {
        // An engine that keeps what WebKit compiles in a folder, as the app does.
        let first = WebKitEngine(ruleLists: folder)
        first.attach(core)
        await hand(part(1, of: 2, refusing: ["/kinds/picture"], named: "guard-test-a"), to: first)
        await hand(part(2, of: 2, refusing: ["/kinds/script"], named: "guard-test-b"), to: first)
        var kept = await store?.availableIdentifiers()
        XCTAssertEqual(Set(kept ?? []), ["guard-test-a", "guard-test-b"])

        // The app, started again: another engine on that folder. A name is its part: handed
        // those names with what WebKit would never compile, it has the parts all the same.
        let second = WebKitEngine(ruleLists: folder)
        second.attach(core)
        var same = part(1, of: 2, refusing: [], named: "guard-test-a")
        same.rules = "what WebKit would never compile"
        var answer = await hand(same, to: second)
        XCTAssertEqual(answer, "ack", "found, and not compiled")
        same.name = "guard-test-b"
        same.part = 2
        answer = await hand(same, to: second)
        XCTAssertEqual(answer, "ack", "found, and not compiled")

        // A list of which one part is as it was and one is new: the part that is nobody's
        // any more is let go, when the last has been taken and not before.
        await hand(part(1, of: 2, refusing: ["/kinds/picture"], named: "guard-test-a"), to: second)
        kept = await store?.availableIdentifiers()
        XCTAssertEqual(Set(kept ?? []), ["guard-test-a", "guard-test-b"], "nothing is let go while a list is coming")
        await hand(part(2, of: 2, refusing: ["/kinds/style"], named: "guard-test-c"), to: second)
        kept = await store?.availableIdentifiers()
        XCTAssertEqual(Set(kept ?? []), ["guard-test-a", "guard-test-c"])
        // No rules: none is kept.
        await hand(WTGuardRuleList(), to: second)
        kept = await store?.availableIdentifiers()
        XCTAssertEqual(kept, [])
    }

    func testWhereTheCoreSaysGuardIsOffForAPageNoPartIsOnItsWebView() async {
        await hand(part(1, of: 2, refusing: ["/kinds/picture"]))
        await hand(part(2, of: 2, refusing: ["/kinds/script"]))
        await create(1)
        var found = await fetched(by: 1, expecting: all(but: "/kinds/picture", "/kinds/script"))
        XCTAssertEqual(found, all(but: "/kinds/picture", "/kinds/script"))
        // Off for the page: asked as the web view is sent there, and nothing is held.
        core.setGuard(false, forPagesAt: site.url("/"))
        found = await fetched(by: 1, expecting: everything)
        XCTAssertEqual(found, everything, "off: under no part")
        // On again: under both.
        core.setGuard(true, forPagesAt: site.url("/"))
        found = await fetched(by: 1, expecting: all(but: "/kinds/picture", "/kinds/script"))
        XCTAssertEqual(found, all(but: "/kinds/picture", "/kinds/script"))
    }
}
