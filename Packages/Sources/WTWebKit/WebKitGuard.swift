// Guard on WebKit (076). WebKit asks an app about no request a page makes: it is given a list
// of rules, compiled, and holds each request against it by itself. The core makes that list
// of Guard's rules and hands it over (`GuardRuleList`); the adapter has WebKit compile it,
// and puts each web view under it, or under none, by what the core says of the page the web
// view is going to. The adapter decides nothing: what the rules are, and where Guard is on,
// are the core's.
//
// A list is attached to a web view's `userContentController`. Attached as a navigation is
// decided, it holds for that very page; attached or taken away under a page that is loaded,
// it holds from the page's next request (the adapter suite holds WebKit to both). Attached
// as a page commits, it is too late for what the page fetches first.
import Foundation
import WebKit
import WTContract

/// The list of Guard's rules that is in force, and where WebKit keeps what it compiles.
///
/// The list comes in parts (081): one list of all the rules is more than a message of the
/// contract carries, and nearer WebKit's ceiling, where a person has added a list of the
/// public lists' size. Each part is a list of WebKit's by itself. A request is held against
/// them all; they are in force together, or none is.
@MainActor
final class GuardRules {
    /// Where WebKit keeps compiled lists: a folder of this app's own, and never WebKit's
    /// usual one.
    private let store: WKContentRuleListStore?
    /// The folder, when it is the engine's own among the temporary files: it goes with the
    /// engine, so that a test leaves nothing.
    private let ownFolder: URL?
    /// The parts in force: what a web view is under, where Guard is on for its page. None
    /// while there are no rules, and when WebKit would not take one of them.
    private(set) var lists: [WKContentRuleList] = []
    /// The parts that have been handed over of a list that is still coming: compiled, and
    /// not in force until the last is. And whether one of them was not taken.
    private var coming: [WKContentRuleList] = []
    private var oneWasNotTaken = false

    /// `folder`: where compiled lists are kept between runs. With none, a folder among the
    /// temporary files that goes with the engine.
    init(folder: URL?) {
        let temporary = FileManager.default.temporaryDirectory
        let own = folder == nil ? temporary.appendingPathComponent("webtiger-rule-lists-\(UUID().uuidString)") : nil
        ownFolder = own
        store = (folder ?? own).flatMap { WKContentRuleListStore(url: $0) }
    }

    deinit {
        if let ownFolder {
            try? FileManager.default.removeItem(at: ownFolder)
        }
    }

    /// What came of taking a part.
    struct Taken {
        /// WebKit took the part: compiled it, or had it. Of the last part: and every part
        /// before it, so that the list is in force.
        let taken: Bool
        /// It was the last: the parts in force are now those of this list, or none.
        let last: Bool
    }

    /// Takes a part of the list the core hands over. A part of a name WebKit has compiled
    /// before is that part, and is not compiled again: the name is made of the rules. No
    /// name and no rules is no list.
    ///
    /// The parts take the old ones' place together, when the last has been taken; where
    /// WebKit would not take one of them, none is in force. While WebKit compiles, off the
    /// main thread, the parts there were stay in force.
    func take(_ handed: WTGuardRuleList) async -> Taken {
        guard !handed.name.isEmpty, !handed.rules.isEmpty else {
            lists = []
            coming = []
            oneWasNotTaken = false
            await forget(allBut: [])
            return Taken(taken: true, last: true)
        }
        // (A core that says nothing of parts hands one list over: the first of one.)
        if handed.part <= 1 {
            coming = []
            oneWasNotTaken = false
        }
        var found = (lists + coming).first { $0.identifier == handed.name }
        if found == nil {
            found = try? await store?.contentRuleList(forIdentifier: handed.name)
        }
        if found == nil {
            found = try? await store?.compileContentRuleList(forIdentifier: handed.name, encodedContentRuleList: handed.rules)
        }
        if let found {
            coming.append(found)
        } else {
            oneWasNotTaken = true
        }
        guard handed.part >= handed.parts else { return Taken(taken: found != nil, last: false) }
        let all = !oneWasNotTaken
        lists = all ? coming : []
        coming = []
        oneWasNotTaken = false
        await forget(allBut: Set(lists.map(\.identifier)))
        return Taken(taken: all, last: true)
    }

    /// Has WebKit let go of every list it compiled here but those named: the rules they
    /// were made of are nobody's any more.
    private func forget(allBut kept: Set<String>) async {
        guard let store else { return }
        for name in await store.availableIdentifiers() ?? [] where !kept.contains(name) {
            try? await store.removeContentRuleList(forIdentifier: name)
        }
    }

    /// Puts a page's web view under these lists, or under none. The new ones are attached
    /// before the old ones are taken away: between the two a request is held against both,
    /// and never against neither.
    func put(_ page: Page, under wanted: [WKContentRuleList]) {
        let attached = page.guardRules
        guard attached.count != wanted.count || zip(attached, wanted).contains(where: { $0 !== $1 }) else { return }
        let controller = page.webView.configuration.userContentController
        for list in wanted where !attached.contains(where: { $0 === list }) {
            controller.add(list)
        }
        for list in attached where !wanted.contains(where: { $0 === list }) {
            controller.remove(list)
        }
        page.guardRules = wanted
    }
}

extension WebKitEngine {
    /// A web view is about to go to a page, or has got there (076): it is put under Guard's
    /// rules, or under none, by what the core says of that page there. With no list in
    /// force, and none attached, there is nothing to ask.
    func guardPage(_ page: Page, at url: URL?) {
        guard !guardRules.lists.isEmpty || !page.guardRules.isEmpty else { return }
        guardRules.put(page, under: isGuardOn(for: page, at: url) ? guardRules.lists : [])
    }

    /// The core handed over a part of Guard's rules as a list (076, 081): WebKit compiles
    /// it, or finds it compiled; and with the last part, the parts take the old ones' place
    /// in every web view at a stroke.
    func takeGuardRules(_ handed: WTGuardRuleList) async -> WTHostResponse.OneOf_Kind {
        let came = await guardRules.take(handed)
        if came.last {
            for page in everyPage {
                // Where each web view is now, or is on its way to.
                guardRules.put(page, under: isGuardOn(for: page, at: page.webView.url) ? guardRules.lists : [])
            }
        }
        if came.taken {
            return .ack(WTAck())
        }
        var error = WTError()
        error.code = "guard.rule_list"
        return .error(error)
    }
}
