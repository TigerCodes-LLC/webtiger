// Guard's mark and its panel (078), the model against a scripted core: when there is a mark
// and what it says; what the panel says and offers for each way the switches can stand; the
// request each press sends; and that nothing is drawn or asked where the page in front has no
// site.
import SwiftUI
import WTContract
import WTCoreClient
@testable import WTUI
import WTWebKit
import XCTest

@MainActor
final class GuardModelTests: XCTestCase {
    /// A model over a core that opens window 1 with tab 2, and says Ack to the rest.
    private func opened(private isPrivate: Bool = false) async -> (BrowserModel, ScriptedCore) {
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
        model.opensPrivate = isPrivate
        await model.open()
        return (model, core)
    }

    /// What the core says of the tab in front, and of the window.
    private struct Said {
        /// The name the page's site goes by; empty for a tab with no page of a site.
        var site = "example.com"
        var isOn = true
        var saidBy = WTGuardLevel.everywhere
        var siteSays = WTGuardSwitch.unspecified
        var spaceSays = WTGuardSwitch.unspecified
        var everywhereOn = true
        /// How the page came, as the mark beside the address says it: nothing for an
        /// address on its way and for a load that failed.
        var security = WTAddressView.Security.secure
        var state = WTLoadState.idle
        var tab: UInt64 = 2
        var space: UInt64 = 5
        var spaceName = "Work"
        var isPrivate = false
    }

    private var published = 0

    /// The core publishes a snapshot, and the model has taken it.
    private func says(_ said: Said = Said(), by core: ScriptedCore, to model: BrowserModel) async {
        var window = WTWindowSnapshot()
        window.windowID = 1
        window.spaceID = said.isPrivate ? 0 : said.space
        window.spaceName = said.isPrivate ? "" : said.spaceName
        window.privateWindow = said.isPrivate
        window.tab.tabID = said.tab
        window.tab.loadState = said.state
        if !said.site.isEmpty {
            window.tab.address.url = "https://www.\(said.site)/"
            window.tab.address.display = "www.\(said.site)"
        }
        window.tab.address.security = said.security
        window.tab.guard.on = said.isOn
        window.tab.guard.saidBy = said.saidBy
        window.tab.guard.site = said.siteSays
        window.tab.guard.space = said.spaceSays
        window.tab.guard.everywhereOn = said.everywhereOn
        window.tab.guard.siteName = said.site
        // Every snapshot differs from the one before, so that the model's taking it can be seen.
        published += 1
        window.tab.progress = Double(published) / 1000
        core.emit(window, subscription: 3)
        let progress = window.tab.progress
        for _ in 0 ..< 500 {
            if model.tab.progress == progress {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        XCTAssertEqual(model.tab.progress, progress, "the model took the snapshot")
    }

    /// What the core was asked to set, in order: which switch, and what it is to say.
    private func asked(_ core: ScriptedCore) -> [String] {
        core.requests.compactMap { request in
            guard case let .setGuard(set) = request else { return nil }
            let says = switch set.switch {
            case .on: "on"
            case .off: "off"
            case .unspecified: "nothing"
            case .UNRECOGNIZED: "?"
            }
            return switch set.of {
            case .everywhere: "everywhere \(says)"
            case let .spaceID(space): "space \(space) \(says)"
            case let .tabID(tab): "tab \(tab) \(says)"
            case nil: "nowhere \(says)"
            }
        }
    }

    /// Lets the model's request tasks run, until the core has been asked `count` things.
    private func settle(_ core: ScriptedCore, asked count: Int) async {
        for _ in 0 ..< 200 {
            if asked(core).count >= count {
                break
            }
            try? await Task.sleep(for: .milliseconds(2))
        }
        // And a moment more, in which nothing further may be asked.
        try? await Task.sleep(for: .milliseconds(20))
    }

    func testTheMarkSaysWhatGuardIsForAPageThatHasArrivedAndIsNotThereOtherwise() async {
        let (model, core) = await opened()
        // An empty tab: no page of a site, and nothing to say of it.
        await says(Said(site: "", security: .unspecified), by: core, to: model)
        XCTAssertNil(model.guardMark)
        XCTAssertNil(model.guardPanel)
        // A page that is no site's (one of the device's own files, say): however it came,
        // there is no site's switch, and no mark.
        await says(Said(site: "", security: .local), by: core, to: model)
        XCTAssertNil(model.guardMark)

        // A page that has arrived: on, or off, whoever says so; however the page came.
        await says(by: core, to: model)
        XCTAssertEqual(model.guardMark, .on)
        await says(Said(isOn: false, saidBy: .site, siteSays: .off), by: core, to: model)
        XCTAssertEqual(model.guardMark, .off)
        await says(Said(isOn: false, saidBy: .space, spaceSays: .off), by: core, to: model)
        XCTAssertEqual(model.guardMark, .off)
        await says(Said(isOn: false, everywhereOn: false), by: core, to: model)
        XCTAssertEqual(model.guardMark, .off)
        for security in [WTAddressView.Security.insecure, .local] {
            await says(Said(security: security), by: core, to: model)
            XCTAssertEqual(model.guardMark, .on, "\(security)")
        }

        // An address on its way from a page, and a load that failed over one: the core still
        // names the site of the page that is there, and the mark waits, as the one beside
        // the address does (029).
        await says(Said(security: .unspecified, state: .loading), by: core, to: model)
        XCTAssertNil(model.guardMark)
        XCTAssertNotNil(model.guardPanel, "the page that is there still has a site")
        await says(Said(security: .unspecified, state: .failed), by: core, to: model)
        XCTAssertNil(model.guardMark)

        // What a person typed is no page's: no mark while the field holds it.
        await says(by: core, to: model)
        XCTAssertEqual(model.guardMark, .on)
        model.addressText = "another"
        XCTAssertNil(model.guardMark)
    }

    func testThePanelSaysWhatGuardIsAndWhyAndOffersTheOnePress() async throws {
        let (model, core) = await opened()

        // Nothing turned: on; the press turns it off for the site; no way back is offered,
        // the site saying nothing.
        await says(by: core, to: model)
        var panel = try XCTUnwrap(model.guardPanel)
        XCTAssertEqual(panel.site, "example.com")
        XCTAssertEqual(panel.sentence, Words.guardSaysOn)
        XCTAssertEqual(panel.press.word, Words.guardSiteTurnOff)
        XCTAssertEqual(panel.press.sets, .off)
        XCTAssertNil(panel.follow)
        XCTAssertTrue(panel.hasSpace)
        XCTAssertEqual(panel.spaceName, "Work")

        // Off for the site: says so and why; the press turns it on; the way back is offered.
        await says(Said(isOn: false, saidBy: .site, siteSays: .off), by: core, to: model)
        panel = try XCTUnwrap(model.guardPanel)
        XCTAssertEqual(panel.sentence, Words.guardSaysOffSite)
        XCTAssertEqual(panel.press.word, Words.guardSiteTurnOn)
        XCTAssertEqual(panel.press.sets, .on)
        XCTAssertEqual(panel.follow, Words.guardSiteFollow)

        // Off in the Space, and off everywhere: each says which, and offers no way back.
        await says(Said(isOn: false, saidBy: .space, spaceSays: .off), by: core, to: model)
        panel = try XCTUnwrap(model.guardPanel)
        XCTAssertEqual(panel.sentence, Words.guardSaysOffSpace)
        XCTAssertEqual(panel.press.sets, .on)
        XCTAssertNil(panel.follow)
        XCTAssertEqual(panel.spaceSays, .off)
        XCTAssertTrue(panel.everywhereOn, "everywhere's switch is said as it stands, whatever Guard is for the page")
        await says(Said(isOn: false, everywhereOn: false), by: core, to: model)
        panel = try XCTUnwrap(model.guardPanel)
        XCTAssertEqual(panel.sentence, Words.guardSaysOffEverywhere)
        XCTAssertFalse(panel.everywhereOn)

        // On because the site says so, over a Space that is off: says why, and offers the
        // way back. On by the Space is plain "on".
        await says(Said(isOn: true, saidBy: .site, siteSays: .on, spaceSays: .off), by: core, to: model)
        panel = try XCTUnwrap(model.guardPanel)
        XCTAssertEqual(panel.sentence, Words.guardSaysOnSite)
        XCTAssertEqual(panel.press.sets, .off)
        XCTAssertEqual(panel.follow, Words.guardSiteFollow)
        await says(Said(isOn: true, saidBy: .space, spaceSays: .on, everywhereOn: false), by: core, to: model)
        panel = try XCTUnwrap(model.guardPanel)
        XCTAssertEqual(panel.sentence, Words.guardSaysOn)
        XCTAssertEqual(panel.spaceSays, .on)
        XCTAssertFalse(panel.everywhereOn)
    }

    func testEachPressAsksTheCoreForItsSwitchAndDecidesNothing() async {
        let (model, core) = await opened()
        await says(by: core, to: model)

        model.setGuard(forSite: .off)
        model.setGuard(forSite: .on)
        model.setGuard(forSite: .unspecified)
        model.setGuard(forSpace: .off)
        model.setGuard(forSpace: .unspecified)
        model.setGuard(everywhere: false)
        model.setGuard(everywhere: true)
        await settle(core, asked: 7)
        XCTAssertEqual(asked(core), [
            "tab 2 off", "tab 2 on", "tab 2 nothing", "space 5 off", "space 5 nothing", "everywhere off", "everywhere on",
        ])
        // The model changed nothing by itself: what Guard is, is what the core said last.
        XCTAssertEqual(model.guardMark, .on)

        // Another tab in front, in another Space: its tab, and that Space.
        await says(Said(tab: 9, space: 6), by: core, to: model)
        model.setGuard(forSite: .off)
        model.setGuard(forSpace: .on)
        await settle(core, asked: 9)
        XCTAssertEqual(Array(asked(core).suffix(2)), ["tab 9 off", "space 6 on"])
    }

    func testWithNoPageOfASiteNothingIsAskedForASiteAndThePanelDoesNotOpen() async {
        let (model, core) = await opened()
        await says(Said(site: "", security: .unspecified), by: core, to: model)

        model.openGuard()
        XCTAssertFalse(model.showsGuard)
        model.setGuard(forSite: .off)
        await settle(core, asked: 1)
        XCTAssertEqual(asked(core), [])

        // What was asked for with no site is not remembered: a page arriving opens nothing.
        await says(by: core, to: model)
        XCTAssertFalse(model.showsGuard)
        // With a page it opens; and when the page in front has no site any more (another tab
        // came in front, an empty one), it is not shown, and nothing is said of no site.
        model.openGuard()
        XCTAssertTrue(model.showsGuard)
        await says(Said(site: "", security: .unspecified, tab: 4), by: core, to: model)
        XCTAssertFalse(model.showsGuard)
        // Closed, it stays closed when a page is there again.
        model.closeGuard()
        await says(by: core, to: model)
        XCTAssertFalse(model.showsGuard)
    }

    // MARK: Drawn

    /// How many pixels of a picture are not its background's (its first pixel's), and how
    /// many of those have a colour in them: are far from any grey.
    private func ink(_ picture: Picture?) -> (drawn: Int, coloured: Int) {
        guard let picture else { return (-1, -1) }
        let ground = picture.pixels.prefix(3).map { Int($0) }
        var drawn = 0
        var coloured = 0
        for index in stride(from: 0, to: picture.pixels.count, by: 4) {
            let pixel = (0 ..< 3).map { Int(picture.pixels[index + $0]) }
            if zip(pixel, ground).contains(where: { abs($0 - $1) > 40 }) {
                drawn += 1
                if (pixel.max() ?? 0) - (pixel.min() ?? 0) > 90 {
                    coloured += 1
                }
            }
        }
        return (drawn, coloured)
    }

    /// The mark as the address row draws it, for what the core says.
    private func mark(_ said: Said) async -> (drawn: Int, coloured: Int) {
        let (model, core) = await opened()
        await says(said, by: core, to: model)
        let stage = Snapshot.Stage(GuardMarkButton(model: model), size: CGSize(width: 60, height: 44), dark: false)
        return await ink(stage.settledPicture())
    }

    /// The pictures' own check lets a change as small as a mark by, so what is drawn is
    /// counted here: nothing with no page of a site; a quiet shield, in a grey, while Guard
    /// is on; and one in a colour, with more to it (it is struck through), while it is off.
    func testTheMarkIsDrawnQuietWhileGuardIsOnInAColourWhileItIsOffAndNotAtAllWithNoSite() async {
        let none = await mark(Said(site: "", security: .unspecified))
        XCTAssertEqual(none.drawn, 0, "no page of a site: nothing is drawn")
        let waiting = await mark(Said(security: .unspecified, state: .loading))
        XCTAssertEqual(waiting.drawn, 0, "an address on its way: the mark waits for the page")

        let on = await mark(Said())
        XCTAssertGreaterThan(on.drawn, 60, "a shield is drawn")
        XCTAssertLessThan(on.coloured, 10, "quiet: in a grey")

        let off = await mark(Said(isOn: false, saidBy: .site, siteSays: .off))
        XCTAssertGreaterThan(off.coloured, 60, "off is said in a colour")
        XCTAssertGreaterThan(off.drawn, on.drawn, "and by a shield that is struck through and filled")
    }

    func testAPrivateWindowHasNoSpacesSwitchAndItsWayBackSaysEverywhere() async throws {
        let (model, core) = await opened(private: true)
        await says(Said(isOn: false, saidBy: .site, siteSays: .off, isPrivate: true), by: core, to: model)

        let panel = try XCTUnwrap(model.guardPanel)
        XCTAssertFalse(panel.hasSpace)
        XCTAssertEqual(panel.follow, Words.guardSiteFollowPrivate)

        // The site's switch and everywhere's are asked for; a Space's is not: there is none.
        model.setGuard(forSpace: .off)
        model.setGuard(forSite: .unspecified)
        model.setGuard(everywhere: false)
        await settle(core, asked: 2)
        XCTAssertEqual(asked(core), ["tab 2 nothing", "everywhere off"])
    }
}
