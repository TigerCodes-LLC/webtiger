// The window's pages (084): the page of the tab in front; and, where the tab in front is of a
// split and the window has room, the pages of the split side by side, a line between them and
// a frame round the one in use. A press in a page asks the core to make it the one in use,
// and is the page's all the same. Which pages there are, and which is in use, are the core's.
import SwiftUI
import WTDesign
import WTWebKit

struct Pages: View {
    let model: BrowserModel
    let engine: WebKitEngine
    #if !os(macOS)
        /// How tall the window is, as the system classes it: a short one (a phone on its
        /// side) has no room for two pages under its bars.
        @Environment(\.verticalSizeClass) private var heightClass
    #endif

    /// How wide the frame round the page in use is, in points (084 D9).
    static let frame: CGFloat = 2

    var body: some View {
        let split = model.showsSplit
        // Each page keeps its place as the one in use changes, and as a split is made of the
        // page there was: its web view is not taken out of the window and put back.
        HStack(spacing: 0) {
            ForEach(model.pagesShown) { page in
                if page.id > 0 {
                    Rectangle()
                        .fill(Tokens.Palette.hairline)
                        .frame(width: BrowserModel.lineBetweenPages)
                        .accessibilityHidden(true)
                }
                // Both pages give up the frame's width, so that neither changes its size as
                // the frame goes from one to the other.
                drawn(page)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .padding(split ? Self.frame : 0)
                    .overlay {
                        if split, page.inUse {
                            Rectangle()
                                .strokeBorder(Tokens.Palette.accent, lineWidth: Self.frame)
                                .allowsHitTesting(false)
                                .accessibilityHidden(true)
                        }
                    }
            }
        }
        // The window says how wide its place for pages is: the model says whether two fit.
        .onGeometryChange(for: CGFloat.self) { place in
            place.size.width
        } action: { width in
            model.widthForPages = width
        }
        #if !os(macOS)
        .onChange(of: heightClass, initial: true) { _, height in
            model.isShort = height == .compact
        }
        #endif
    }

    @ViewBuilder
    private func drawn(_ page: ShownPage) -> some View {
        switch page.drawn {
        case .failed:
            FailedPageView(code: model.tab.errorCode, goingOn: model.goingOn, inTheClear: model.inTheClear) { model.perform(.reload) }
        case .page:
            // With the page as it was over its place, while a tab that slept is on its way (059).
            WebViewHost(
                engine: engine, webViewID: page.webViewID, made: engine.made.count, pageWaits: page.inUse && model.pageWaits,
                inUse: page.inUse
            ) { model.activate(page.tabID) }
                .overlay { (page.inUse ? model.pagePicture : nil).map { PagePictureView(picture: $0) } }
        case .empty:
            EmptyTabView(searchesGoTo: model.searchEngineName, changeSearch: model.changeSearch, isPrivate: model.isPrivate)
        case .named:
            PagePlace(name: page.name) { model.activate(page.tabID) }
        }
    }
}

/// The place of a page that is not the one in use and has nothing to draw (084): an empty
/// tab, a load that failed, a page that is on its way. It says what its tab is called,
/// quietly. Pressed, the tab is the one in use, and is drawn as a tab in use is.
struct PagePlace: View {
    let name: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            (name.isEmpty ? Text(Words.tabsUntitled) : Text(verbatim: name))
                .multilineTextAlignment(.center)
                // As faint as the name of a tab that is asleep, and no fainter: it is read.
                .opacity(TabStrip.asleepOpacity)
                .padding(Tokens.Space.xl)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("page-place")
    }
}
