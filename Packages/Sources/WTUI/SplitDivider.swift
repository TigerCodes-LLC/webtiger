// A divider that moves (092), the window's part: the lines between the pages of a split, each
// dragged, double-clicked back to an even share, and moved a step at a time by a screen reader.
// How the width is shared is the core's: the window draws the shares it is told, and while a
// line is dragged it draws it under the pointer, asking the core once, when it is let go. A
// split of three pages has two lines (093), each between the two pages either side of it.
import SwiftUI
import WTContract
import WTDesign

extension BrowserModel {
    /// Asks the core to share the width between the pages of the split the tab in front is of
    /// as these widths share it (092): the widths the pages were left at, in points, in the
    /// order they are drawn. The core makes them its shares, within its bounds; the window
    /// draws what it then says.
    func shareSplit(_ widths: [CGFloat]) {
        guard isSplit, let frontTabID, widths.count == panes.count else { return }
        var set = WTSetSplitShares()
        set.tabID = frontTabID
        set.shares = widths.map { UInt32(max(0, min($0.rounded(), CGFloat(UInt32.max)))) }
        send(.setSplitShares(set))
    }

    /// Puts every line back where it was made (092 D3, 093 D7): an even share for each page.
    func evenSplit() {
        shareSplit(panes.map { _ in 1 })
    }

    /// Moves a line between two pages to a place across the width, a fraction of it, as a
    /// screen reader steps it (092 D5, 093 D7): the two pages either side of it share what they
    /// had between them as the line leaves it, and the others are as they were. It is asked of
    /// the core, which keeps each page to its bounds.
    func moveSplitLine(_ line: Int, to fraction: Double) {
        var asked = splitShares.map { CGFloat($0) }
        guard line >= 0, line + 1 < asked.count else { return }
        let before = asked[..<line].reduce(0, +)
        let pair = asked[line] + asked[line + 1]
        asked[line] = min(max(CGFloat(fraction) * 1000 - before, 0), pair)
        asked[line + 1] = pair - asked[line]
        shareSplit(asked)
    }
}

/// A line between two pages while it is dragged (092): which line it is, counted from nought in
/// the order the pages are drawn (093), and where the pointer has it across the place the pages
/// are drawn in.
struct SplitDrag: Equatable {
    let line: Int
    let x: CGFloat
}

extension BrowserModel {
    /// The least share of the width a page has, in thousandths: the core's bound (092 D2),
    /// which a line that is dragged keeps to as it is drawn, so that it does not jump back
    /// when it is let go.
    static let leastShare: CGFloat = 200

    /// Each page's share of the width, in thousandths, as the core says it. A core before
    /// 1.82 says none: each page has an even share.
    var splitShares: [UInt32] {
        let said = panes.map(\.share)
        guard said.contains(where: { $0 > 0 }) else {
            return panes.map { _ in UInt32(1000 / max(panes.count, 1)) }
        }
        return said
    }

    /// The widths the pages are drawn at, side by side, in a place this wide (092, 093): each
    /// its share, none narrower than the narrowest page (084 D12) nor than the core's least
    /// share. A page that would be is drawn at that, and the width it takes is given up by the
    /// pages from the last. `dragged`, while a line is dragged, is where the pointer has it: the
    /// two pages either side of it meet there, within the same bounds, and the others are as
    /// they were.
    func pageWidths(in width: CGFloat, dragged: SplitDrag? = nil) -> [CGFloat] {
        let count = max(panes.count, 1)
        let room = max(0, width - Self.lineBetweenPages * CGFloat(count - 1))
        let shares = splitShares.map { CGFloat($0) }
        let total = shares.reduce(0, +)
        guard count > 1, shares.count == count, total > 0 else {
            return Array(repeating: room / CGFloat(count), count: count)
        }
        let least = max(Self.narrowestPage, room * Self.leastShare / 1000)
        var widths = shares.map { max(room * $0 / total, least) }
        var over = widths.reduce(0, +) - room
        for page in widths.indices.reversed() {
            if over <= 0 {
                break
            }
            let taken = min(over, max(0, widths[page] - least))
            widths[page] -= taken
            over -= taken
        }
        if let dragged, dragged.line >= 0, dragged.line + 1 < count {
            let page = dragged.line
            let start = widths[..<page].reduce(0, +) + Self.lineBetweenPages * CGFloat(page)
            let pair = widths[page] + widths[page + 1]
            let wanted = dragged.x - Self.lineBetweenPages / 2 - start
            let first = min(max(wanted, least), max(least, pair - least))
            widths[page] = first
            widths[page + 1] = pair - first
        }
        return widths
    }

    /// Where the middle of a line between two pages is, from the left of the place the pages
    /// are drawn in, when they are drawn this wide: after the pages before it and the lines
    /// between them (093).
    static func splitLine(_ line: Int, in widths: [CGFloat]) -> CGFloat {
        widths.prefix(line + 1).reduce(0, +) + lineBetweenPages * (CGFloat(line) + 0.5)
    }

    /// Where a line between two pages is across the width, as a fraction of it, as the core
    /// says it: the shares of the pages before it (093).
    func splitLinePlace(_ line: Int) -> Double {
        splitShares.prefix(line + 1).reduce(0) { $0 + Double($1) } / 1000
    }

    /// The shares as a screen reader says them: each page's, in hundredths, as they are drawn,
    /// the last what is left of a hundred, so that they make the whole as they are said.
    var splitSaid: [Int] {
        let first = splitShares.dropLast().map { Int(($0 + 5) / 10) }
        return splitShares.isEmpty ? [] : first + [100 - first.reduce(0, +)]
    }

    /// What a screen reader calls a line between two pages (092 D5, 093 D8): the line between
    /// the pages, where there is one; where there are two, which pages it is between, counted
    /// in the order they are drawn.
    func splitLineName(_ line: Int, locale: Locale) -> String {
        guard panes.count > 2 else { return Words.splitDivider.string(locale) }
        return Words.splitDividerBetween.filled(line + 1, line + 2, locale: locale)
    }

    /// How a screen reader hears the width shared either side of a line, in hundredths: the
    /// page before it, to the page after it.
    func splitLineValue(_ line: Int, locale: Locale) -> String {
        let said = splitSaid
        guard line >= 0, line + 1 < said.count else { return "" }
        return Words.splitDividerShares.filled(said[line], said[line + 1], locale: locale)
    }
}

/// A line between two pages, where it is dragged, double-clicked and stepped (092). It is drawn
/// over the pages, wider than the line, so that a pointer or a finger has room to take hold of
/// it.
struct SplitDivider: View {
    let model: BrowserModel
    /// Which line it is, counted from nought in the order the pages are drawn (093).
    let line: Int
    /// The line being dragged, and where; none while none is.
    @Binding var dragged: SplitDrag?
    /// The place the pages are drawn in, by name: where a drag is measured.
    let space: String
    @Environment(\.locale) private var locale

    /// How wide the place to take hold of the line is, in points.
    static let hold: CGFloat = 9
    /// A screen reader's step: a twentieth of the width (092 D5).
    static let step = 0.05

    /// Where the line is across the width, for a screen reader to move: set, the two pages
    /// either side of it are asked to share their width so (093 D7).
    private var place: Binding<Double> {
        Binding {
            model.splitLinePlace(line)
        } set: { fraction in
            model.moveSplitLine(line, to: fraction)
        }
    }

    var body: some View {
        Color.clear
            .frame(width: Self.hold)
            .frame(maxHeight: .infinity)
            .contentShape(Rectangle())
        #if os(macOS)
            .pointerStyle(.columnResize)
        #endif
            .gesture(
                DragGesture(minimumDistance: 1, coordinateSpace: .named(space))
                    .onChanged { drag in
                        dragged = SplitDrag(line: line, x: drag.location.x)
                    }
                    .onEnded { drag in
                        let letGo = SplitDrag(line: line, x: drag.location.x)
                        dragged = letGo
                        model.shareSplit(model.pageWidths(in: model.widthForPages, dragged: letGo))
                    }
            )
            .onTapGesture(count: 2) {
                dragged = nil
                model.evenSplit()
            }
            // To a screen reader the line is a slider (092 D5): the system's own kind of thing
            // that is moved a step at a time, a twentieth of the width a step. It is named by the
            // pages it is between, where there are three (093 D8), and its value is how the width
            // is shared either side of it, as the core says it.
            .accessibilityRepresentation {
                Slider(value: place, in: 0 ... 1, step: Self.step) {
                    Text(verbatim: model.splitLineName(line, locale: locale))
                }
                .accessibilityValue(Text(verbatim: model.splitLineValue(line, locale: locale)))
            }
            .accessibilityIdentifier("split-divider")
    }
}
