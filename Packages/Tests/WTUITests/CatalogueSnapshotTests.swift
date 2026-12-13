// The design catalogue as pictures (004 §4): the token sections and each state of the window,
// in the light and the dark appearance, compared with the pictures checked in for this system.
import SwiftUI
import WTDesign
@testable import WTUI
import XCTest

@MainActor
final class CatalogueSnapshotTests: XCTestCase {
    /// Tall enough for every token: the colours a Space can have are nine of them (025).
    private static let tokensSize = CGSize(width: 480, height: 1180)
    private static let windowSize = CGSize(width: 480, height: CatalogueWindow.height)
    /// For the states of the window whose bar is taller than the window's usual picture, so
    /// that all of it is seen.
    private static let tallWindowSize = CGSize(width: 480, height: CatalogueWindow.height + 160)
    private static let tallStates: Set<CatalogueState> = [.promptSignInAgain]
    /// A failed page with the way to go on past a certificate under it, and with the warning
    /// (026); and one that offers its address in the clear (075): as tall as a page.
    private static let pageStates: Set<CatalogueState> = [.failedCertificate, .failedCertificateWarning, .failedInTheClear]
    /// For the window with its tabs down the side (043): wide enough for a sidebar and a
    /// page beside it, and tall enough for every row. And for the window that shows two
    /// pages side by side (084): wide enough for two.
    private static let wideWindowSize = CGSize(width: 720, height: 480)
    /// For what is playing in its row by itself (110): the sidebar's width in the wide window.
    private static let playingRowSize = CGSize(width: 260, height: 60)
    /// For the window whose two pages share the width otherwise than half and half (092): wide
    /// enough for each page to have its share, and not only the narrowest a page is drawn.
    private static let widerWindowSize = CGSize(width: 1000, height: 480)
    /// For the window with three pages side by side (093), each with a share of its own: as
    /// wide as the widest iPad, near enough, where each page is wider than the narrowest.
    private static let widestWindowSize = CGSize(width: 1400, height: 480)
    /// For a page over the window that is longer than any window's picture.
    private static let pageSize = CGSize(width: 480, height: 700)
    /// For the list of Spaces and the page that makes one, with the icons to choose among
    /// under the colours (050).
    private static let spacePageSize = CGSize(width: 480, height: 780)
    /// For the page that edits a Space, which is the longest of the pages (049, 050), with
    /// its place in the list (091) and the two presses under its buttons (088, 089): on a
    /// phone, whose buttons are the tallest, the last of them is in the picture.
    private static let editPageSize = CGSize(width: 480, height: 1250)
    // For the Library with its switch (049): as narrow as its sheet is let be on a Mac, and
    // as narrow as a phone, so that the picture has the four names as a person has them.
    #if os(macOS)
        private static let librarySize = CGSize(width: 580, height: CatalogueWindow.height)
    #else
        private static let librarySize = CGSize(width: 390, height: CatalogueWindow.height)
    #endif

    private func verify(_ view: some View, size: CGSize, named name: String, file: StaticString = #filePath, line: UInt = #line) async {
        for dark in [false, true] {
            let stage = Snapshot.Stage(view, size: size, dark: dark)
            let picture = await stage.settledPicture()
            Snapshot.verify(picture, named: "\(name)-\(dark ? "dark" : "light")", file: file, line: line)
        }
    }

    private func skipWithoutPictures() throws {
        try XCTSkipUnless(
            Snapshot.hasPictures(),
            "no pictures were recorded for \(Snapshot.system): record them with WEBTIGER_RECORD_SNAPSHOTS=1 and look at each one"
        )
    }

    func testTheTokenSections() async throws {
        try skipWithoutPictures()
        await verify(CatalogueTokens().padding(Tokens.Space.l), size: Self.tokensSize, named: "tokens")
    }

    func testEveryStateOfTheWindow() async throws {
        try skipWithoutPictures()
        for state in CatalogueState.allCases {
            let tall = Self.tallStates.contains(state) ? Self.tallWindowSize : Self.windowSize
            let usual = Self.pageStates.contains(state) ? Self.pageSize : tall
            let wide = state == .splitThree ? Self.widestWindowSize : state == .splitShared ? Self.widerWindowSize : Self.wideWindowSize
            let size = state.isWide ? wide : usual
            await verify(CatalogueWindow(state: state), size: size, named: "window-\(state.rawValue)")
        }
    }

    /// What is playing, its row by itself (110), playing and paused: in a picture of the whole
    /// window it is fewer than a hundredth of the pixels, which the comparison lets differ.
    func testWhatIsPlayingInItsRowByItself() async throws {
        try skipWithoutPictures()
        for paused in [false, true] {
            let name = paused ? "playing-row-paused" : "playing-row"
            await verify(CataloguePlayingRow(paused: paused), size: Self.playingRowSize, named: name)
        }
    }

    /// The state of three pages (093) is what a core would say of three. The pictures' own
    /// check lets a frame and a line move over pages with nothing on them (a hundredth of a
    /// picture may differ): a state of two pages passed for it. So what the window is told is
    /// checked here.
    func testTheStateOfThreePagesIsThreePagesWithTheirShares() {
        let said = CatalogueState.splitThree.snapshot
        XCTAssertEqual(said.panes.map(\.share), [450, 300, 250])
        XCTAssertEqual(Set(said.panes.map(\.tabID)).count, 3, "three tabs")
        XCTAssertEqual(said.panes.first?.tabID, said.tab.tabID, "the page in use first")
        let ofTheSplit = said.tabs.filter { $0.splitID == 1 }.map(\.tabID)
        XCTAssertEqual(ofTheSplit, said.panes.map(\.tabID), "each of the three of the split, in the row")
        XCTAssertTrue(CatalogueState.splitThree.isWide)
    }

    #if !os(macOS)
        /// A Preview as a phone shows it (100): a sheet is no part of a picture of the window,
        /// and is drawn by itself.
        func testThePreviewAsAPhoneShowsIt() async throws {
            try skipWithoutPictures()
            await verify(CataloguePreviewSheet(), size: Self.windowSize, named: "preview-sheet")
        }
    #endif

    #if os(macOS)
        /// A Quick window (101): the window of its own a link from another app opens in, on a Mac.
        func testTheQuickWindow() async throws {
            try skipWithoutPictures()
            await verify(CatalogueQuickWindow(), size: Self.windowSize, named: "quick-window")
        }
    #endif

    func testEveryStateOfTheHistoryList() async throws {
        try skipWithoutPictures()
        for state in CatalogueHistory.allCases {
            await verify(CatalogueHistoryList(state: state), size: Self.windowSize, named: "history-\(state.rawValue)")
        }
    }

    func testEveryStateOfTheDownloadsList() async throws {
        try skipWithoutPictures()
        for state in CatalogueDownloads.allCases {
            await verify(CatalogueDownloadsList(state: state), size: Self.windowSize, named: "downloads-\(state.rawValue)")
        }
    }

    func testEveryStateOfThePermissionsList() async throws {
        try skipWithoutPictures()
        for state in CataloguePermissions.allCases {
            await verify(CataloguePermissionsList(state: state), size: Self.windowSize, named: "permissions-\(state.rawValue)")
        }
    }

    /// Guard's panel does not move when the count of what was refused comes (078 §7, 083):
    /// with Guard on, the panel before the core has said a count and the panel after are the
    /// same picture but for the count's own line. (The count is asked for, and comes a moment
    /// after the panel is shown or Guard is turned on again: rows that moved then moved under
    /// a press.) No picture is kept of this: the two are compared with each other.
    func testGuardsPanelIsDrawnTheSameBeforeTheCountComesButForItsLine() async throws {
        let size = CGSize(width: Self.librarySize.width == 390 ? 390 : 480, height: 980)
        var drawn: [Picture] = []
        for refused in [nil, 12] as [Int?] {
            let page = GuardPage(panel: CatalogueGuard.on.panel, ways: GuardWays(), showsMore: true, refused: refused)
                .environment(\.locale, Locale(identifier: "en_GB"))
            let picture = await Snapshot.Stage(page, size: size, dark: false).settledPicture()
            try drawn.append(XCTUnwrap(picture))
        }
        let (before, after) = (drawn[0], drawn[1])
        XCTAssertEqual(before.width, after.width)
        XCTAssertEqual(before.height, after.height)
        // The rows of pixels in which the two differ at all.
        let rowBytes = before.width * 4
        let differing = (0 ..< before.height).filter { row in
            before.pixels[row * rowBytes ..< (row + 1) * rowBytes] != after.pixels[row * rowBytes ..< (row + 1) * rowBytes]
        }
        let first = try XCTUnwrap(differing.first, "the count is drawn, once it is known")
        let last = try XCTUnwrap(differing.last)
        // One line of text, at two pixels a point: and nothing under it has moved.
        XCTAssertLessThanOrEqual(last - first, 60, "only the count's line differs: rows \(first) to \(last) of \(before.height)")
    }

    /// Guard's panel (078): as narrow as a phone where it is a phone's, so that the picture
    /// has its buttons and its sentences as a person has them; and tall enough for every
    /// switch.
    func testEveryStateOfGuardsPanel() async throws {
        try skipWithoutPictures()
        let size = CGSize(width: Self.librarySize.width == 390 ? 390 : 480, height: 980)
        for state in CatalogueGuard.allCases {
            await verify(CatalogueGuardPage(state: state), size: size, named: "guard-\(state.rawValue)")
        }
    }

    /// The page of a person's rules (079): as narrow as a phone where it is a phone's.
    func testEveryStateOfThePageOfYourRules() async throws {
        try skipWithoutPictures()
        let size = CGSize(width: Self.librarySize.width == 390 ? 390 : 480, height: 720)
        for state in CatalogueRules.allCases {
            await verify(CatalogueRulesPage(state: state), size: size, named: "rules-\(state.rawValue)")
        }
    }

    /// The page of lists (081): as narrow as a phone where it is a phone's.
    func testEveryStateOfThePageOfLists() async throws {
        try skipWithoutPictures()
        let size = CGSize(width: Self.librarySize.width == 390 ? 390 : 480, height: 980)
        for state in CatalogueLists.allCases {
            await verify(CatalogueListsPage(state: state), size: size, named: "lists-\(state.rawValue)")
        }
    }

    /// The import page (085): as narrow as a phone where it is a phone's.
    func testEveryStateOfTheImportPage() async throws {
        try skipWithoutPictures()
        let size = CGSize(width: Self.librarySize.width == 390 ? 390 : 480, height: 980)
        for state in CatalogueImport.allCases {
            await verify(CatalogueImportPage(state: state), size: size, named: "import-\(state.rawValue)")
        }
    }

    /// The page of link rules (087): as narrow as a phone where it is a phone's, and there
    /// tall enough for three rules under what adds one.
    func testEveryStateOfThePageOfLinkRules() async throws {
        try skipWithoutPictures()
        let phone = Self.librarySize.width == 390
        let size = CGSize(width: phone ? 390 : 480, height: phone ? 1160 : 860)
        for state in CatalogueLinks.allCases {
            await verify(CatalogueLinksPage(state: state), size: size, named: "links-\(state.rawValue)")
        }
    }

    /// The Archive (049), in the Library (057): the switch has its five names, on a line of
    /// its own.
    func testEveryStateOfTheArchive() async throws {
        try skipWithoutPictures()
        for state in CatalogueArchive.allCases {
            await verify(CatalogueArchiveList(state: state), size: Self.librarySize, named: "archive-\(state.rawValue)")
        }
    }

    /// What is awake (056), in the Library: the last of the switch's names. Tall enough for
    /// every tab of the state, and the counts under them.
    func testEveryStateOfWhatIsAwake() async throws {
        try skipWithoutPictures()
        let size = CGSize(width: Self.librarySize.width, height: 700)
        for state in CatalogueAwake.allCases {
            await verify(CatalogueAwakeList(state: state), size: size, named: "awake-\(state.rawValue)")
        }
    }

    func testEveryStateOfTheSearchEngines() async throws {
        try skipWithoutPictures()
        for state in CatalogueSearch.allCases {
            // Taller than a window's picture, so that the whole list is seen.
            await verify(CatalogueSearchEngines(state: state), size: Self.tallWindowSize, named: "search-\(state.rawValue)")
        }
    }

    #if os(macOS)
        /// The first run's question of the default browser (109), as its sheet shows it: of
        /// Apple's systems, only a Mac's shell asks it.
        func testTheDefaultBrowserQuestion() async throws {
            try skipWithoutPictures()
            await verify(CatalogueDefaultBrowserQuestion(), size: Self.windowSize, named: "default-browser-question")
        }

        /// The notice of a page full screen (112), as a Mac shows it at the top of the screen:
        /// of Apple's systems, only a Mac's shell draws one.
        func testTheFullScreenNotice() async throws {
            try skipWithoutPictures()
            await verify(CatalogueFullScreenNotice(), size: CGSize(width: 480, height: 140), named: "full-screen-notice")
        }
    #endif

    func testEveryStateOfTheSpaces() async throws {
        try skipWithoutPictures()
        for state in CatalogueSpaces.allCases {
            // Taller than a window's picture, so that the whole list, or page, is seen: the
            // page that makes a Space has its name, its logins, its colour and what was refused.
            // And the page that edits one is taller still, with the times its tabs are tidied
            // after (049): its buttons are under them.
            let size = state == .rename ? Self.editPageSize : Self.spacePageSize
            await verify(CatalogueSpacesList(state: state), size: size, named: "spaces-\(state.rawValue)")
        }
    }

    func testEveryStateOfTheGroupPage() async throws {
        try skipWithoutPictures()
        for state in CatalogueGroups.allCases {
            // As tall as a page: on a phone the colours take two rows, and the buttons are
            // under what was refused.
            await verify(CatalogueGroupPage(state: state), size: Self.pageSize, named: "group-\(state.rawValue)")
        }
    }

    /// The page that asks which Space a tab is moved to (090): the Spaces to go to, with what
    /// other logins mean under those that have them; the same refused; and no other Space.
    func testEveryStateOfThePageThatMovesATabToAnotherSpace() async throws {
        try skipWithoutPictures()
        for state in CatalogueSpaceMove.allCases {
            await verify(CatalogueSpaceMovePage(state: state), size: Self.pageSize, named: "space-move-\(state.rawValue)")
        }
    }

    /// The phone's switcher (047): as tall as a page, with every kind of thing a row has.
    func testThePhonesSwitcher() async throws {
        try skipWithoutPictures()
        await verify(CatalogueSwitcher(), size: Self.pageSize, named: "switcher")
    }

    func testStartFailed() async throws {
        try skipWithoutPictures()
        await verify(StartFailedView(code: "store.open"), size: Self.windowSize, named: "start-failed")
    }

    #if os(iOS)
        /// The words of a failure at the largest text size, on a screen as narrow as any: they
        /// wrap and scroll, and none is cut short. (Found by Apple's audit on the iPhone Duo's
        /// simulator, where the message read "The site's address c…".)
        func testAFailedPageAtTheLargestTextSize() async throws {
            try skipWithoutPictures()
            let page = FailedPageView(code: "net.dns") {}.environment(\.dynamicTypeSize, .accessibility5)
            await verify(page, size: CGSize(width: 320, height: 568), named: "failed-largest-text")
        }

        /// What is playing at the sidebar's foot, at the largest text size (110): the tab's name
        /// takes up to three lines, and a long one is cut after its third. (Apple's audit on the
        /// iPad's simulator found a short one cut, on one line.) As tall as an iPad's window,
        /// which leaves the foot the room.
        func testWhatIsPlayingAtTheLargestTextSize() async throws {
            try skipWithoutPictures()
            let window = CatalogueWindow(state: .playing).environment(\.dynamicTypeSize, .accessibility5)
            await verify(window, size: CGSize(width: 720, height: 834), named: "playing-largest-text")
        }
    #endif

    // MARK: The catalogue's lists, and the comparison itself

    /// The repository's Design/tokens.json, found from this file.
    private func tokenFile() throws -> [String: Any] {
        var root = URL(fileURLWithPath: #filePath)
        for _ in 0 ..< 4 {
            root.deleteLastPathComponent()
        }
        let data = try Data(contentsOf: root.appending(path: "Design/tokens.json"))
        return try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
    }

    func testEveryTokenIsInTheCatalogue() throws {
        let file = try tokenFile()
        let colors = try XCTUnwrap(file["color"] as? [String: Any])
        XCTAssertEqual(Set(Tokens.Catalogue.colors.map(\.name)), Set(colors.keys), "every colour, by its name")
        let groups: [(String, [(name: String, value: CGFloat)])] = [
            ("space", Tokens.Catalogue.space), ("radius", Tokens.Catalogue.radius), ("size", Tokens.Catalogue.size),
        ]
        for (group, listed) in groups {
            let written = try XCTUnwrap(file[group] as? [String: Double], group)
            XCTAssertEqual(Dictionary(uniqueKeysWithValues: listed.map { ($0.name, Double($0.value)) }), written, group)
        }
    }

    func testTheComparisonSeesAChange() throws {
        let size = CGSize(width: 200, height: 100)
        let swatch = { (color: Color) in
            Snapshot.Stage(color.frame(width: 60, height: 60), size: size, dark: false).picture()
        }
        let accent = try XCTUnwrap(swatch(Tokens.Palette.accent))
        let again = try XCTUnwrap(swatch(Tokens.Palette.accent))
        XCTAssertEqual(accent.difference(from: again).share, 0, "the same view is the same picture")

        // Another colour in the same place: 60 by 60 of 200 by 100 points, 18 % of the picture.
        let secure = try XCTUnwrap(swatch(Tokens.Palette.secure))
        let changed = accent.difference(from: secure).share
        XCTAssertEqual(changed, 0.18, accuracy: 0.01, "every pixel of the swatch differs, and no other")
        XCTAssertGreaterThan(changed, Picture.shareTolerance, "a recoloured swatch is a failure")

        // A different size is a different picture.
        let other = try XCTUnwrap(Snapshot.Stage(Tokens.Palette.accent, size: CGSize(width: 100, height: 100), dark: false).picture())
        XCTAssertEqual(accent.difference(from: other).share, 1)
    }
}
