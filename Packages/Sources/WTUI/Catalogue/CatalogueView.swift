// The design catalogue (004): every design token, and the window in each of its states. A
// designer opens it (`WEBTIGER_CATALOGUE=1`); the snapshot tests draw the same views.
public import SwiftUI
import WTDesign
import WTWebKit

public struct CatalogueView: View {
    public init() {}

    public var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Tokens.Space.xl) {
                Text(Words.catalogueTitle)
                    .font(.largeTitle.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                CatalogueTokens()
                heading(Words.catalogueStates)
                ForEach(CatalogueState.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueWindow(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                #if !os(macOS)
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(Words.catalogueStatePreviewSheet)
                            .font(.headline)
                        CataloguePreviewSheet()
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                #endif
                #if os(macOS)
                    // A Quick window (101): a window of its own, which only a Mac draws.
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(Words.catalogueStateQuickWindow)
                            .font(.headline)
                        CatalogueQuickWindow()
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                #endif
                ForEach(CatalogueHistory.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueHistoryList(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueDownloads.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueDownloadsList(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CataloguePermissions.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CataloguePermissionsList(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueGuard.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueGuardPage(state: state)
                            .frame(height: CatalogueWindow.height + 320)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueRules.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueRulesPage(state: state)
                            .frame(height: CatalogueWindow.height + 240)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueLists.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueListsPage(state: state)
                            .frame(height: CatalogueWindow.height + 480)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueImport.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueImportPage(state: state)
                            .frame(height: CatalogueWindow.height + 480)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueLinks.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueLinksPage(state: state)
                            .frame(height: CatalogueWindow.height + 360)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueArchive.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueArchiveList(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueAwake.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueAwakeList(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueSearch.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueSearchEngines(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                #if os(macOS)
                    // The first run's question of the default browser (109), which of Apple's
                    // systems only a Mac's shell asks.
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(Words.catalogueStateDefaultBrowserQuestion)
                            .font(.headline)
                        CatalogueDefaultBrowserQuestion()
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                    // The notice of a page full screen (112), which of Apple's systems only a
                    // Mac's shell draws: an iPhone's and an iPad's is WebKit's own.
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(Words.catalogueStateFullScreenNotice)
                            .font(.headline)
                        CatalogueFullScreenNotice()
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                #endif
                ForEach(CatalogueSpaces.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueSpacesList(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueGroups.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueGroupPage(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                ForEach(CatalogueSpaceMove.allCases) { state in
                    VStack(alignment: .leading, spacing: Tokens.Space.s) {
                        Text(state.title)
                            .font(.headline)
                        CatalogueSpaceMovePage(state: state)
                            .frame(height: CatalogueWindow.height)
                            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                    }
                }
                VStack(alignment: .leading, spacing: Tokens.Space.s) {
                    Text(Words.catalogueStateSwitcher)
                        .font(.headline)
                    CatalogueSwitcher()
                        .frame(height: CatalogueWindow.height + 320)
                        .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
                        .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
                }
                heading(Words.catalogueStartFailed)
                StartFailedView(code: "store.open")
                    .frame(height: CatalogueWindow.height)
                    .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
            }
            .padding(Tokens.Space.xl)
            .frame(maxWidth: 720, alignment: .leading)
            .frame(maxWidth: .infinity)
        }
        .accessibilityIdentifier("catalogue")
    }

    private func heading(_ title: Word) -> some View {
        Text(title)
            .font(.title2.weight(.semibold))
            .accessibilityAddTraits(.isHeader)
    }
}

/// The window itself in one state: `BrowserWindowView` over a scripted core that publishes it.
struct CatalogueWindow: View {
    /// Tall enough for the failed page, the tallest of the states.
    static let height: CGFloat = 300

    @State private var session: BrowserSession
    private let state: CatalogueState

    init(state: CatalogueState) {
        _session = State(initialValue: state.session())
        self.state = state
    }

    var body: some View {
        // Every window is told where searches go (020), as a core tells it: an empty tab
        // says so.
        BrowserWindowView(
            session: session, finding: state.finding, typing: state.typing, offered: state.offered, zooming: state.zooming,
            searching: CatalogueSearch.inUse, warned: state.warned
        )
        #if !os(macOS)
        .modifier(AsAWideWindow(isWide: state.isWide))
        #endif
    }
}

#if !os(macOS)
    /// The window with its tabs at the side is a wide one (043), and so is one that shows
    /// two pages (084): on a touch screen a window says so by its size class. Every other
    /// state has the width it is drawn at.
    private struct AsAWideWindow: ViewModifier {
        let isWide: Bool

        func body(content: Content) -> some View {
            if isWide {
                content.environment(\.horizontalSizeClass, .regular)
            } else {
                content
            }
        }
    }
#endif

#if !os(macOS)
    /// A Preview as a phone shows it (100): the sheet's page and what is said of it, drawn by
    /// itself, as a sheet is no part of a picture of the window. There is no page in it.
    struct CataloguePreviewSheet: View {
        @State private var engine = WebKitEngine()

        var body: some View {
            PreviewPage(preview: CatalogueState.aPreview, engine: engine, pageWaits: false, asks: EmptyView()) {} close: {}
                .background(.background)
        }
    }
#endif

/// The History list in one state: `HistoryView` over a scripted core that answers with it. Its
/// times are shown as one place and one language would show them, so a picture of it is the
/// same wherever it is drawn.
struct CatalogueHistoryList: View {
    @State private var model: HistoryModel

    init(state: CatalogueHistory) {
        _model = State(initialValue: state.model())
    }

    var body: some View {
        HistoryView(model: model, open: { _ in }, done: {})
            .environment(\.timeZone, Self.calendar.timeZone)
            .environment(\.calendar, Self.calendar)
            .environment(\.locale, Locale(identifier: "en_GB"))
    }

    private static let calendar: Calendar = {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(identifier: "UTC") ?? .gmt
        calendar.locale = Locale(identifier: "en_GB")
        return calendar
    }()
}

/// Every design token, by name: the colours as swatches, the measures drawn to scale.
struct CatalogueTokens: View {
    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.Space.l) {
            section(Words.catalogueColours) {
                ForEach(Tokens.Catalogue.colors, id: \.name) { token in
                    row(token.name) {
                        RoundedRectangle(cornerRadius: Tokens.Radius.field)
                            .fill(token.color)
                            .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.field).strokeBorder(Tokens.Palette.hairline))
                            .frame(width: 96, height: 28)
                    }
                }
            }
            section(Words.catalogueSpace) {
                ForEach(Tokens.Catalogue.space, id: \.name) { token in
                    row(token.name, value: token.value) {
                        Rectangle().fill(Tokens.Palette.accent).frame(width: token.value, height: 12)
                    }
                }
            }
            section(Words.catalogueRadius) {
                ForEach(Tokens.Catalogue.radius, id: \.name) { token in
                    row(token.name, value: token.value) {
                        RoundedRectangle(cornerRadius: token.value)
                            .fill(Tokens.Palette.fieldFill)
                            .overlay(RoundedRectangle(cornerRadius: token.value).strokeBorder(Tokens.Palette.hairline))
                            .frame(width: 96, height: 28)
                    }
                }
            }
            section(Words.catalogueSize) {
                ForEach(Tokens.Catalogue.size, id: \.name) { token in
                    row(token.name, value: token.value) {
                        Rectangle().fill(Tokens.Palette.accent).frame(width: 12, height: token.value)
                    }
                }
            }
        }
        .accessibilityIdentifier("catalogue-tokens")
    }

    private func section(_ title: Word, @ViewBuilder rows: () -> some View) -> some View {
        VStack(alignment: .leading, spacing: Tokens.Space.s) {
            Text(title)
                .font(.title2.weight(.semibold))
                .accessibilityAddTraits(.isHeader)
            rows()
        }
    }

    /// One token: its name, its value when it is a measure, and the token itself drawn.
    private func row(_ name: String, value: CGFloat? = nil, @ViewBuilder drawn: () -> some View) -> some View {
        HStack(spacing: Tokens.Space.m) {
            HStack(spacing: Tokens.Space.m) {
                // A token's name is its identifier in Design/tokens.json: not words, so not translated.
                Text(verbatim: name)
                    .font(.body.monospaced())
                    .frame(width: 140, alignment: .leading)
                // In the primary colour, as every word a person must read is (001 §9, F14).
                Text(verbatim: value.map { "\(Int($0))" } ?? "")
                    .font(.body.monospacedDigit())
                    .frame(width: 36, alignment: .trailing)
            }
            // The words are the row's accessibility element; the drawing is not part of it. A
            // faint token (a hairline) is drawn faintly on purpose, and is not text to be read.
            .accessibilityElement(children: .combine)
            drawn()
                .accessibilityHidden(true)
        }
    }
}
