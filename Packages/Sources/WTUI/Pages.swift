// The window's pages (084): the page of the tab in front; and, where the tab in front is of a
// split and the window has room, the pages of the split side by side, two or three (093), each
// as wide as its share (092), a line between each two that is dragged, and a frame round the one
// in use. A press in a page asks the core to make it the one in use, and is the page's all the
// same; on a Mac, a tab of the row let go along either side of them is put beside them (095).
// Which pages there are, which is in use, and how they share the width, are the core's.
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
    /// The name of the place the pages are drawn in: where a drag of the line is measured.
    static let space = "pages"
    /// The line between two pages that is being dragged, and where (092, 093); none while none
    /// is, and from when the core says how the width is shared after it.
    @State private var dragged: SplitDrag?

    var body: some View {
        let split = model.showsSplit
        // Every page but the last as wide as its share; the last has what is left (092).
        let widths = split ? model.pageWidths(in: model.widthForPages, dragged: dragged) : []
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
                    // Its share (092), the frame's room within it.
                    .frame(width: page.id < widths.count - 1 ? widths[page.id] : nil)
            }
        }
        // Each line between two pages is taken hold of over them (092, 093), a little wider
        // than it.
        .overlay(alignment: .leading) {
            if split, widths.count > 1 {
                ForEach(0 ..< widths.count - 1, id: \.self) { line in
                    SplitDivider(model: model, line: line, dragged: $dragged, space: Self.space)
                        .offset(x: BrowserModel.splitLine(line, in: widths) - SplitDivider.hold / 2)
                }
            }
        }
        // A tab of the row let go along either side of the pages is put beside them (095).
        .takesTabsAtItsSides(in: model)
        .coordinateSpace(.named(Self.space))
        // The core's word on how the width is shared is drawn from when it comes; and a window
        // made wider or narrower, or another split, is drawn from the shares.
        .onChange(of: model.splitShares) { dragged = nil }
        .onChange(of: model.widthForPages) { dragged = nil }
        .onChange(of: split) { dragged = nil }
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
