// A divider that moves (092), the window's part: the line between the two pages of a split,
// which is dragged, double-clicked back to the middle, and moved a step at a time by a screen
// reader. How the width is shared is the core's: the window draws the shares it is told, and
// while the line is dragged it draws it under the pointer, asking the core once, when it is let
// go.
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

    /// Puts the line back in the middle (092 D3): an even share for each page.
    func evenSplit() {
        shareSplit(panes.map { _ in 1 })
    }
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

    /// The widths the pages are drawn at, side by side, in a place this wide (092): each its
    /// share, none narrower than the narrowest page (084 D12), and none narrower than the
    /// core's least share. `dragged`, while the line is being dragged, is the first page's
    /// width where the pointer puts it.
    func pageWidths(in width: CGFloat, dragged: CGFloat? = nil) -> [CGFloat] {
        let count = panes.count
        guard count == 2 else {
            let room = max(0, width - Self.lineBetweenPages * CGFloat(max(count - 1, 0)))
            return Array(repeating: room / CGFloat(max(count, 1)), count: max(count, 1))
        }
        let room = max(0, width - Self.lineBetweenPages)
        let shares = splitShares
        let total = CGFloat(shares[0]) + CGFloat(shares[1])
        let wanted = dragged ?? (total > 0 ? room * CGFloat(shares[0]) / total : room / 2)
        let least = max(Self.narrowestPage, room * Self.leastShare / 1000)
        let first = min(max(wanted, least), max(least, room - least))
        return [first, room - first]
    }

    /// The shares as a screen reader says them: each page's, in hundredths, as they are drawn,
    /// the last what is left of a hundred, so that they make the whole as they are said.
    var splitSaid: [Int] {
        let first = splitShares.dropLast().map { Int(($0 + 5) / 10) }
        return splitShares.isEmpty ? [] : first + [100 - first.reduce(0, +)]
    }
}

/// The line between two pages, where it is dragged, double-clicked and stepped (092). It is
/// drawn over the pages, wider than the line, so that a pointer or a finger has room to take
/// hold of it.
struct SplitDivider: View {
    let model: BrowserModel
    /// The first page's width while the line is dragged; none while it is not.
    @Binding var dragged: CGFloat?
    /// The place the pages are drawn in, by name: where a drag is measured.
    let space: String
    @Environment(\.locale) private var locale

    /// How wide the place to take hold of the line is, in points.
    static let hold: CGFloat = 9
    /// A screen reader's step: a twentieth of the width (092 D5).
    static let step = 0.05

    /// The first page's share, as a fraction of the width, for a screen reader to move: set, it
    /// is asked of the core, with what is left of the width for the other page.
    private var share: Binding<Double> {
        Binding {
            Double(model.splitShares.first ?? 500) / 1000
        } set: { fraction in
            model.shareSplit([CGFloat(fraction) * 1000, CGFloat(1 - fraction) * 1000])
        }
    }

    var body: some View {
        let said = model.splitSaid
        let shares = said.count == 2 ? Words.splitDividerShares.filled(said[0], said[1], locale: locale) : ""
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
                        dragged = drag.location.x - BrowserModel.lineBetweenPages / 2
                    }
                    .onEnded { drag in
                        let widths = model.pageWidths(
                            in: model.widthForPages, dragged: drag.location.x - BrowserModel.lineBetweenPages / 2
                        )
                        dragged = widths.first
                        model.shareSplit(widths)
                    }
            )
            .onTapGesture(count: 2) {
                dragged = nil
                model.evenSplit()
            }
            // To a screen reader the line is a slider (092 D5): the system's own kind of thing
            // that is moved a step at a time, a twentieth of the width a step; its value is how
            // the width is shared, as the core says it.
            .accessibilityRepresentation {
                Slider(value: share, in: 0 ... 1, step: Self.step) {
                    Text(Words.splitDivider)
                }
                .accessibilityValue(Text(verbatim: shares))
            }
            .accessibilityIdentifier("split-divider")
    }
}
