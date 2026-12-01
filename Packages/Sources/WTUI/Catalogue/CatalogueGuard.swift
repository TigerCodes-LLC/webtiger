// Guard's mark and panel (078), for the design catalogue (004) and its pictures: what a core
// would say of Guard for a page, with no core behind it.
import SwiftUI
import WTContract

/// One state of Guard's panel.
enum CatalogueGuard: String, CaseIterable, Identifiable {
    /// Nothing turned: on, by everywhere's switch.
    case on
    /// Turned off for the site: the way back to the Space's setting is offered.
    case offSite = "off-site"
    /// Off in a Space with a name, and every switch shown.
    case more
    /// A private window, which has no Space: turned on for the site where it is off
    /// everywhere, and every switch shown.
    case privateWindow = "private"

    var id: String {
        rawValue
    }

    /// The state's name in the catalogue.
    var title: Word {
        switch self {
        case .on: Words.catalogueStateGuardPanelOn
        case .offSite: Words.catalogueStateGuardPanelOffSite
        case .more: Words.catalogueStateGuardPanelMore
        case .privateWindow: Words.catalogueStateGuardPanelPrivate
        }
    }

    /// The Space's switch and everywhere's are shown in this state.
    var showsMore: Bool {
        self == .more || self == .privateWindow
    }

    /// What the panel is drawn from. The sites are the documentation's own; one has a name
    /// longer than the panel is wide.
    var panel: GuardPanel {
        switch self {
        case .on:
            GuardPanel(
                site: "example.com", isOn: true, saidBy: .everywhere, siteSays: .unspecified, spaceSays: .unspecified,
                everywhereOn: true, hasSpace: true, spaceName: ""
            )
        case .offSite:
            GuardPanel(
                site: "example.com", isOn: false, saidBy: .site, siteSays: .off, spaceSays: .unspecified,
                everywhereOn: true, hasSpace: true, spaceName: ""
            )
        case .more:
            GuardPanel(
                site: "a-site-whose-name-is-longer-than-the-panel-is-wide-and-then-goes-on.example.org", isOn: false,
                saidBy: .space, siteSays: .unspecified, spaceSays: .off, everywhereOn: true, hasSpace: true, spaceName: "Work"
            )
        case .privateWindow:
            GuardPanel(
                site: "example.com", isOn: true, saidBy: .site, siteSays: .on, spaceSays: .unspecified,
                everywhereOn: false, hasSpace: false, spaceName: ""
            )
        }
    }

    /// What a core says of Guard for a page of `site` with nothing turned: on, by
    /// everywhere's switch.
    static func on(for site: String) -> WTGuardView {
        var said = WTGuardView()
        said.on = true
        said.saidBy = .everywhere
        said.everywhereOn = true
        said.siteName = site
        return said
    }

    /// And where the person turned Guard off for the site.
    static func offForSite(_ site: String) -> WTGuardView {
        var said = on(for: site)
        said.on = false
        said.saidBy = .site
        said.site = .off
        return said
    }
}

/// Guard's panel in one state.
struct CatalogueGuardPage: View {
    let state: CatalogueGuard

    var body: some View {
        // (What a core says Guard refused for the page, 083, wherever Guard is on: a count
        // with nothing turned, and nought in the private window. A panel that says Guard is
        // on has a count but for the moment before the core's first answer.)
        GuardPage(panel: state.panel, ways: GuardWays(), showsMore: state.showsMore, refused: state == .on ? 12 : 0)
            .environment(\.locale, Locale(identifier: "en_GB"))
    }
}
