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
@MainActor
final class GuardRules {
    /// Where WebKit keeps compiled lists: a folder of this app's own, and never WebKit's
    /// usual one.
    private let store: WKContentRuleListStore?
    /// The folder, when it is the engine's own among the temporary files: it goes with the
    /// engine, so that a test leaves nothing.
    private let ownFolder: URL?
    /// The list in force: what a web view is under, where Guard is on for its page. None
    /// while there are no rules, and when WebKit would not take the list.
    private(set) var list: WKContentRuleList?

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

    /// Takes the list the core hands over, in place of the one there was. A list of a name
    /// WebKit has compiled before is that list, and is not compiled again: the name is made
    /// of the rules. No name and no rules is no list. False when WebKit would not take the
    /// list: there is then none in force.
    ///
    /// While WebKit compiles, off the main thread, the list there was stays in force.
    func take(_ handed: WTGuardRuleList) async -> Bool {
        guard !handed.name.isEmpty, !handed.rules.isEmpty else {
            list = nil
            await forget(allBut: nil)
            return true
        }
        if let list, list.identifier == handed.name {
            // The rules there were already.
            return true
        }
        var found = try? await store?.contentRuleList(forIdentifier: handed.name)
        if found == nil {
            found = try? await store?.compileContentRuleList(forIdentifier: handed.name, encodedContentRuleList: handed.rules)
        }
        list = found
        await forget(allBut: found?.identifier)
        return found != nil
    }

    /// Has WebKit let go of every list it compiled here but the one named: the rules they
    /// were made of are nobody's any more.
    private func forget(allBut kept: String?) async {
        guard let store else { return }
        for name in await store.availableIdentifiers() ?? [] where name != kept {
            try? await store.removeContentRuleList(forIdentifier: name)
        }
    }

    /// Puts a page's web view under a list, or under none. The new one is attached before
    /// the old one is taken away: between the two a request is held against both, and never
    /// against neither.
    func put(_ page: Page, under wanted: WKContentRuleList?) {
        let attached = page.guardRules
        guard attached !== wanted else { return }
        let controller = page.webView.configuration.userContentController
        if let wanted {
            controller.add(wanted)
        }
        if let attached {
            controller.remove(attached)
        }
        page.guardRules = wanted
    }
}

extension WebKitEngine {
    /// A web view is about to go to a page, or has got there (076): it is put under Guard's
    /// rules, or under none, by what the core says of that page there. With no list in
    /// force, and none attached, there is nothing to ask.
    func guardPage(_ page: Page, at url: URL?) {
        guard guardRules.list != nil || page.guardRules != nil else { return }
        guardRules.put(page, under: isGuardOn(for: page, at: url) ? guardRules.list : nil)
    }

    /// The core handed over Guard's rules as a list (076): WebKit compiles it, or finds it
    /// compiled, and it takes the old one's place in every web view at a stroke.
    func takeGuardRules(_ handed: WTGuardRuleList) async -> WTHostResponse.OneOf_Kind {
        let taken = await guardRules.take(handed)
        for page in everyPage {
            // Where each web view is now, or is on its way to.
            guardRules.put(page, under: isGuardOn(for: page, at: page.webView.url) ? guardRules.list : nil)
        }
        if taken {
            return .ack(WTAck())
        }
        var error = WTError()
        error.code = "guard.rule_list"
        return .error(error)
    }
}
