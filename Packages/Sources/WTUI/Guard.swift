// Guard's mark and its panel (078), drawn. The mark is a shield in the address row that says
// whether Guard is on for the page that is shown; the panel behind it turns Guard off for the
// site with one press, and has the Space's switch and everywhere's a step further in. What
// each switch says, which wins, and what is loaded again are the core's: this draws what the
// window is told, and asks.
import SwiftUI
import WTContract
import WTDesign

/// The mark in the address row: a shield, quiet while Guard is on for the page, and struck
/// through, in the colour of what a person should notice, while it is off. It opens the
/// panel. There is none where there is no page of a site to speak of.
struct GuardMarkButton: View {
    let model: BrowserModel

    /// The room the mark takes in the row: a glyph's. What can be pressed is larger: it ends
    /// where the room ends, and reaches back over the mark before it, which is no control, and
    /// the row's edge. Nothing after it is reached over: the address there takes its own
    /// presses (standing across the room's middle, the mark reached 8 points into it on a
    /// phone).
    private static let room: CGFloat = 20
    /// How tall the row's other marks are: the field, without its padding.
    private static let line = Tokens.Size.fieldHeight - 2 * Tokens.Space.xs

    var body: some View {
        if let mark = model.guardMark {
            Button { model.openGuard() } label: {
                // The glyph in the middle of its room, which is the end of what can be pressed.
                Image(systemName: mark == .on ? "shield" : "shield.slash.fill")
                    .foregroundStyle(mark == .on ? AnyShapeStyle(.secondary) : AnyShapeStyle(Tokens.Palette.accent))
                    .frame(width: Self.room)
                    .frame(minWidth: BrowserWindowView.hitSize, minHeight: BrowserWindowView.hitSize, alignment: .trailing)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .padding(.leading, Self.room - BrowserWindowView.hitSize)
            .padding(.vertical, (Self.line - BrowserWindowView.hitSize) / 2)
            .accessibilityLabel(Text(mark == .on ? Words.guardMarkOn : Words.guardMarkOff))
            .accessibilityHint(Text(Words.guardMarkHint))
            .accessibilityIdentifier(mark == .on ? "guard-on" : "guard-off")
        }
    }
}

/// Guard's panel, over the window: there while it is asked for and the page in front has a
/// site. And the page of a person's rules (079) and the page of lists (081), in the same
/// sheet: over the panel when one was opened from there, so that "Done" comes back to the
/// panel; and by itself when it was asked for by the command bar, which needs no page.
struct GuardSheet: ViewModifier {
    let model: BrowserModel

    func body(content: Content) -> some View {
        content.sheet(isPresented: Binding(get: { model.showsGuard || model.asksForRules || model.asksForLists }, set: { shown in
            if !shown {
                model.closeGuardRules()
                model.closeGuardLists()
                model.closeGuard()
            }
        })) {
            if model.asksForRules {
                GuardRulesPage(core: model.session.core) { model.closeGuardRules() }
                #if os(macOS)
                    .frame(minWidth: 480, idealWidth: 560, minHeight: 480)
                #endif
            } else if model.asksForLists {
                GuardListsPage(core: model.session.core) { model.closeGuardLists() }
                #if os(macOS)
                    .frame(minWidth: 480, idealWidth: 560, minHeight: 480)
                #endif
            } else if let panel = model.guardPanel {
                GuardPage(
                    panel: panel,
                    ways: GuardWays(
                        site: { model.setGuard(forSite: $0) },
                        space: { model.setGuard(forSpace: $0) },
                        everywhere: { model.setGuard(everywhere: $0) },
                        rules: { model.openGuardRules() },
                        lists: { model.openGuardLists() },
                        done: { model.closeGuard() }
                    ),
                    refused: model.guardRefused
                )
                // What Guard refused for the page is asked when the panel opens, and every
                // second while it is open (083): a count changes with every request, and is
                // not pushed.
                .task { await model.watchGuardRefused() }
                #if os(macOS)
                    .frame(minWidth: 440, idealWidth: 480, minHeight: 360)
                #endif
            }
        }
    }
}

/// What the panel can ask.
struct GuardWays {
    var site: (WTGuardSwitch) -> Void = { _ in }
    var space: (WTGuardSwitch) -> Void = { _ in }
    var everywhere: (Bool) -> Void = { _ in }
    /// Opens the page of a person's own rules (079).
    var rules: () -> Void = {}
    /// Opens the page of the lists a person added (081).
    var lists: () -> Void = {}
    var done: () -> Void = {}
}

/// The panel: what Guard is for the site, in a sentence; the one press; what off means; and,
/// behind "More", the Space's switch and everywhere's.
struct GuardPage: View {
    let panel: GuardPanel
    let ways: GuardWays
    /// How many requests the core says Guard refused for the page (083); nothing where it
    /// says that is not known.
    let refused: Int?
    /// The Space's switch and everywhere's are shown. A picture of the panel starts with
    /// them open.
    @State private var showsMore: Bool
    @Environment(\.locale) private var locale

    /// The count the panel says, of what the core last said was refused: none under a
    /// sentence that says Guard is off, whatever was said a moment before.
    static func counted(_ refused: Int?, under panel: GuardPanel) -> Int? {
        panel.isOn ? refused : nil
    }

    init(panel: GuardPanel, ways: GuardWays, showsMore: Bool = false, refused: Int? = nil) {
        self.panel = panel
        self.ways = ways
        self.refused = refused
        _showsMore = State(initialValue: showsMore)
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Tokens.Space.l) {
                Text(Words.guardTitle)
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                Text(verbatim: panel.sentence.filled(panel.site, locale: locale))
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("guard-says")
                // What Guard refused for the page (083), where the core says it is known; and
                // not under a sentence that says Guard is off, whatever was last said of a
                // count. While Guard is on the line has its place whether it is said yet or
                // not: the count is asked for, and comes a moment after the panel does, or
                // after Guard is turned on again. Rows that moved when it came would move
                // under a pointer that was pressing one of them, and the press would be lost.
                if panel.isOn {
                    let known = Self.counted(refused, under: panel)
                    Text(verbatim: Words.guardRefused.filled(known ?? 0, locale: locale))
                        .fixedSize(horizontal: false, vertical: true)
                        .opacity(known == nil ? 0 : 1)
                        .accessibilityHidden(known == nil)
                        .accessibilityIdentifier("guard-refused")
                }
                presses
                Divider()
                more
                Button(action: ways.done) {
                    Text(Words.guardDone).frame(minHeight: BrowserWindowView.hitSize)
                }
                .buttonStyle(.bordered)
                .tint(.primary)
                .keyboardShortcut(.cancelAction)
                .accessibilityIdentifier("guard-done")
            }
            .padding(Tokens.Space.xl)
            .frame(maxWidth: 480, alignment: .leading)
        }
        // A container of its own for assistive services: named without its name being given
        // to everything in it.
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("guard-page")
    }

    /// The one press, the way back from it, and what off means.
    private var presses: some View {
        VStack(alignment: .leading, spacing: Tokens.Space.s) {
            Button { ways.site(panel.press.sets) } label: {
                // The one that does something stands out by its weight, as elsewhere.
                Text(panel.press.word)
                    .fontWeight(.semibold)
                    .frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .accessibilityIdentifier("guard-site")
            if let follow = panel.follow {
                Button { ways.site(.unspecified) } label: {
                    Text(follow).frame(minHeight: BrowserWindowView.hitSize)
                }
                .buttonStyle(.bordered)
                .tint(.primary)
                .accessibilityIdentifier("guard-site-follow")
            }
            // In the page's own colour: small print in grey is too faint to read on a phone
            // (Apple's audit).
            Text(Words.guardOffMeans)
                .font(.callout)
                .fixedSize(horizontal: false, vertical: true)
        }
    }

    /// "More", and behind it the two switches above the site's.
    @ViewBuilder private var more: some View {
        Button { showsMore.toggle() } label: {
            HStack(spacing: Tokens.Space.xs) {
                Text(Words.guardMore)
                Image(systemName: showsMore ? "chevron.up" : "chevron.down")
                    .font(.caption.weight(.semibold))
                    .accessibilityHidden(true)
            }
            .frame(minHeight: BrowserWindowView.hitSize)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(showsMore ? .isSelected : [])
        .accessibilityIdentifier("guard-more")
        if showsMore {
            if panel.hasSpace {
                level(
                    Text(verbatim: Words.guardSpace.filled(SpaceName.shown(panel.spaceName, locale: locale), locale: locale)),
                    named: "guard-space", says: panel.spaceSays, mayFollow: true, set: ways.space
                )
            }
            level(
                Text(Words.guardEverywhere),
                named: "guard-everywhere", says: panel.everywhereOn ? .on : .off, mayFollow: false
            ) { ways.everywhere($0 == .on) }
            Text(Words.guardMoreNote)
                .font(.callout)
                .fixedSize(horizontal: false, vertical: true)
            // A person's own rules (079), and the lists they added (081): a page each. One
            // under the other, so that neither is crowded at a phone's width, whatever the
            // size of the text.
            Button(action: ways.rules) {
                Text(Words.guardRulesOpen).frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .accessibilityIdentifier("guard-rules")
            Button(action: ways.lists) {
                Text(Words.guardListsOpen).frame(minHeight: BrowserWindowView.hitSize)
            }
            .buttonStyle(.bordered)
            .tint(.primary)
            .accessibilityIdentifier("guard-lists")
        }
    }

    /// One level's switch, as a choice of one: on, off, and, for a level that has one above
    /// it, the same as that.
    private func level(
        _ title: Text, named name: String, says: WTGuardSwitch, mayFollow: Bool, set: @escaping (WTGuardSwitch) -> Void
    ) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            title
                .fontWeight(.semibold)
                .accessibilityAddTraits(.isHeader)
            GuardChoice(word: Words.guardChoiceOn, isChosen: says == .on, identifier: "\(name)-on") { set(.on) }
            GuardChoice(word: Words.guardChoiceOff, isChosen: says == .off, identifier: "\(name)-off") { set(.off) }
            if mayFollow {
                GuardChoice(word: Words.guardChoiceFollow, isChosen: says == .unspecified, identifier: "\(name)-follow") {
                    set(.unspecified)
                }
            }
        }
    }
}

/// One of a level's choices: its name, and whether it is the one in force, which a mark says
/// and a screen reader is told.
private struct GuardChoice: View {
    let word: Word
    let isChosen: Bool
    let identifier: String
    let choose: () -> Void

    var body: some View {
        Button(action: choose) {
            HStack(alignment: .firstTextBaseline, spacing: Tokens.Space.s) {
                Image(systemName: isChosen ? "largecircle.fill.circle" : "circle")
                    .accessibilityHidden(true)
                Text(word)
            }
            .frame(maxWidth: .infinity, minHeight: BrowserWindowView.hitSize, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isChosen ? .isSelected : [])
        .accessibilityIdentifier(identifier)
    }
}
