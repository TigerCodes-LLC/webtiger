// Guard's mark and its panel (078), the model's part: what the core says of Guard for the page
// in front, as a mark and a panel say it, and the requests that turn a switch. Nothing is
// decided here: which switch wins, what is reloaded and what is kept are the core's.
import Foundation
import WTContract

/// What the mark in the address row says of Guard: on for the page that is shown, or off,
/// whichever switch says so.
enum GuardMark: Sendable {
    case on
    case off
}

/// What Guard's panel says and offers, for the page in front.
struct GuardPanel: Equatable, Sendable {
    /// The name the page's site goes by.
    let site: String
    /// Guard is on for the page.
    let isOn: Bool
    /// Which of the three switches says so.
    let saidBy: WTGuardLevel
    /// What the site's switch says: on, off, or nothing.
    let siteSays: WTGuardSwitch
    /// What the switch of the window's Space says. Nothing in a private window, which has
    /// no Space.
    let spaceSays: WTGuardSwitch
    /// Everywhere's switch.
    let everywhereOn: Bool
    /// The window has a Space, and so a Space's switch: not a private window.
    let hasSpace: Bool
    /// The Space's name, as the core has it; empty for the one the app made until it is named.
    let spaceName: String

    /// The sentence that says what Guard is for the site, and, where it matters, why.
    var sentence: Word {
        switch (isOn, saidBy) {
        case (true, .site): Words.guardSaysOnSite
        case (true, _): Words.guardSaysOn
        case (false, .site): Words.guardSaysOffSite
        case (false, .space): Words.guardSaysOffSpace
        case (false, _): Words.guardSaysOffEverywhere
        }
    }

    /// The one press: off for this site where Guard is on for the page, on where it is off.
    var press: (word: Word, sets: WTGuardSwitch) {
        isOn ? (Words.guardSiteTurnOff, .off) : (Words.guardSiteTurnOn, .on)
    }

    /// The press that makes the site say nothing again: there once the site says anything.
    var follow: Word? {
        guard siteSays == .on || siteSays == .off else { return nil }
        return hasSpace ? Words.guardSiteFollow : Words.guardSiteFollowPrivate
    }
}

extension BrowserModel {
    /// The mark in the address row. It speaks of a page that has arrived, as the mark
    /// beside the address does (029): there is none for a tab with no page of a site, for an
    /// address on its way or a load that failed (the core says nothing of how such a page
    /// came), or while the field holds what a person typed.
    var guardMark: GuardMark? {
        guard !hasTypedAddress, tab.address.security != .unspecified, guardPanel != nil else { return nil }
        return tab.guard.on ? .on : .off
    }

    /// What the panel says: nothing for a tab that shows no page of a site, which has no
    /// site's switch to turn.
    var guardPanel: GuardPanel? {
        let said = tab.guard
        guard !said.siteName.isEmpty else { return nil }
        return GuardPanel(
            site: said.siteName, isOn: said.on, saidBy: said.saidBy, siteSays: said.site, spaceSays: said.space,
            everywhereOn: said.everywhereOn, hasSpace: !isPrivate, spaceName: spaceName
        )
    }

    /// The panel is open: asked for, and with a page of a site to speak of.
    var showsGuard: Bool {
        asksForGuard && guardPanel != nil
    }

    func openGuard() {
        guard guardPanel != nil else { return }
        asksForGuard = true
    }

    func closeGuard() {
        asksForGuard = false
        guardRefused = nil
    }

    /// How long the panel waits before it asks again what Guard refused (083).
    static let guardRefusedAsksAgain = Duration.seconds(1)

    /// Asks the core what Guard refused for the page in front, and again every so often, for
    /// as long as the task it is in goes on: the panel's, while it is open (083).
    func watchGuardRefused(every again: Duration = guardRefusedAsksAgain) async {
        while !Task.isCancelled {
            askGuardRefused()
            try? await Task.sleep(for: again)
        }
    }

    /// Asks the core what Guard refused for the page in front (083). (It is asked again a
    /// second later: an answer that came out of turn is put right then.)
    func askGuardRefused() {
        guard let tab = frontTabID else { return }
        var query = WTQueryGuardRefused()
        query.tabID = tab
        let answer = session.core.send(.queryGuardRefused(query))
        Task { [weak self] in
            guard case let .guardRefused(said) = try? await answer.value else { return }
            self?.guardRefused = said.known ? Int(said.count) : nil
        }
    }

    /// Sets the switch of the site of the page in front: on, off, or nothing said. Whether
    /// the tab loads its page again is the core's to say.
    func setGuard(forSite says: WTGuardSwitch) {
        guard let frontTabID, guardPanel != nil else { return }
        var set = WTSetGuard()
        set.tabID = frontTabID
        set.switch = says
        send(.setGuard(set))
    }

    /// Sets the switch of the Space the window shows. A private window shows none, and has
    /// none to set.
    func setGuard(forSpace says: WTGuardSwitch) {
        guard spaceID != 0 else { return }
        var set = WTSetGuard()
        set.spaceID = spaceID
        set.switch = says
        send(.setGuard(set))
    }

    /// Sets everywhere's switch, which is on or off.
    func setGuard(everywhere isOn: Bool) {
        var set = WTSetGuard()
        set.everywhere = true
        set.switch = isOn ? .on : .off
        send(.setGuard(set))
    }
}
