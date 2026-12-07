// Sites (039), the window's part: the tab in front kept as a Site, or a Site let go; and a Site
// that has wandered from its home sent back there. What either means, and where the tab then
// sits, is the core's.
import Foundation
import WTContract

public extension BrowserModel {
    /// The tab in front can be kept, or is a Site that can be let go: the one command has
    /// something to do.
    var canKeepOrLetGo: Bool {
        tab.kept || hasPage
    }

    /// Keeps a tab as a Site, or lets it go when it is one (039). What either means, and
    /// where the tab then sits, is the core's.
    func keepOrLetGo(_ id: UInt64) {
        let kept = id == tab.tabID ? tab.kept : tabs.first { $0.tabID == id }?.kept ?? false
        if kept {
            var letGo = WTLetGoSite()
            letGo.tabID = id
            send(.letGoSite(letGo))
        } else {
            var keep = WTKeepTab()
            keep.tabID = id
            send(.keepTab(keep))
        }
    }

    /// The same for the tab in front: what the menu's item and its key ask.
    func keepOrLetGoTheTabInFront() {
        guard let frontTabID, canKeepOrLetGo else { return }
        keepOrLetGo(frontTabID)
    }

    /// The words of the command that sends the Site in front back to its home, with its
    /// name ("Return to Mail"); the words with no name when the tab in front is not a Site
    /// that is away, for which the command is grey.
    var returnWords: String {
        tab.away ? Self.returnWords(to: tab.siteName) : Words.sitesReturnSite.string()
    }

    /// Sends a Site back to its home (039). Whether the tab is one that is away is the
    /// core's to say: for any other it does nothing.
    func sendHome(_ id: UInt64) {
        var send = WTSendSiteHome()
        send.tabID = id
        self.send(.sendSiteHome(send))
    }

    /// The same for the tab in front, when it is a Site that is away: what the menu's item
    /// and its key ask.
    func sendHomeTheTabInFront() {
        guard let frontTabID, tab.away else { return }
        sendHome(frontTabID)
    }
}

extension BrowserModel {
    /// "Return to Mail": for a Site by the name it was kept with. A Site kept with no name
    /// is not named.
    static func returnWords(to name: String, locale: Locale = .current) -> String {
        name.isEmpty ? Words.sitesReturnSite.string(locale) : Words.sitesReturn.filled(name, locale: locale)
    }
}
