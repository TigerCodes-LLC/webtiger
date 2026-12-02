// A tab moved to another Space (090): "Move to Space…" in a tab's own menu (on a Mac in the
// File menu, for the tab in front) opens a page that lists the other Spaces, asked for anew as
// it opens, and says of each that has other logins that the tab's page does not go with it. A
// Space pressed is where the tab goes. What moving does is the core's; which Spaces share
// logins is what the core listed.
import SwiftUI
import WTContract
import WTCoreClient
import WTDesign

/// The tab that is to be moved to another Space: the page that asks which is open while the
/// model has one.
public struct SpaceMoveAsk: Identifiable, Equatable, Sendable {
    /// The tab, by the core's number for it.
    public let tab: UInt64
    /// Why the core would not move it, by the code the page is to say.
    public var refusal: String?

    public var id: UInt64 {
        tab
    }
}

/// What the page offers.
enum SpaceMoving {
    /// A Space a tab can be moved to.
    struct Choice: Identifiable {
        let space: WTSpaceSummary
        /// Its logins are not those of the Space the tab is in: the tab's page does not go.
        let hasOtherLogins: Bool

        var id: UInt64 {
            space.spaceID
        }
    }

    /// The Spaces a tab of the Space `current` can be moved to: every other, in the core's
    /// order, each with whether its logins are other ones. Where the core did not list the
    /// Space the tab is in, every Space is said to have other logins: which is the safe thing
    /// to say of logins nothing is known of.
    static func choices(from current: UInt64, among spaces: [WTSpaceSummary]) -> [Choice] {
        let own = spaces.first { $0.spaceID == current }?.logins
        return spaces
            .filter { $0.spaceID != current }
            .map { Choice(space: $0, hasOtherLogins: $0.logins != own) }
    }

    /// The code a move was refused with, as the page is to say it: the core's own, where it
    /// is one the core says of a move the page can have asked for; and that the tab could not
    /// be moved, where no more is known.
    static func refusal(_ code: String) -> String {
        ["tab.unknown", "space.unknown"].contains(code) ? code : "space.move_failed"
    }

    /// The words for a refusal.
    static func words(for code: String, locale: Locale = .current) -> String {
        (Word(named: "error." + code) ?? Words.errorSpaceMoveFailed).string(locale)
    }
}

public extension BrowserModel {
    /// Whether a tab of this window can be moved to another Space: a private window's row is
    /// no Space, and nothing leaves it for one.
    var canMoveToSpace: Bool {
        windowID != nil && !isPrivate
    }

    /// Whether the tab in front can.
    var canMoveTheTabInFrontToSpace: Bool {
        canMoveToSpace && frontTabID != nil
    }

    /// Opens the page that asks which Space a tab is moved to. The Spaces are asked for anew:
    /// the page shows what there is now.
    func askToMoveToSpace(_ tab: UInt64) {
        guard canMoveToSpace else { return }
        askForSpaces()
        spaceMoveAsked = SpaceMoveAsk(tab: tab)
    }

    /// The same for the tab in front.
    func askToMoveTheTabInFrontToSpace() {
        guard let frontTabID else { return }
        askToMoveToSpace(frontTabID)
    }

    /// Moves the tab the page was opened for to a Space, and closes the page. False when the
    /// core would not: the page stays, with the core's reason on it, and nothing has moved.
    func moveTab(toSpace space: UInt64) async -> Bool {
        guard let asked = spaceMoveAsked, canMoveToSpace else { return false }
        var ask = WTMoveTabToSpace()
        ask.tabID = asked.tab
        ask.spaceID = space
        spaceMoveAsked?.refusal = nil
        var refusal = "space.move_failed"
        do {
            switch try await session.core.send(.moveTabToSpace(ask)).value {
            case .ack:
                // Done: the page closes, where it is still this tab's.
                if spaceMoveAsked?.tab == asked.tab {
                    spaceMoveAsked = nil
                }
                return true
            // A core says no by throwing; one that answers with the error says the same.
            case let .error(refused):
                refusal = SpaceMoving.refusal(refused.code)
            default:
                break
            }
        } catch let CoreError.refused(code, _) {
            refusal = SpaceMoving.refusal(code)
        } catch {}
        // Said on the page that asked, where it is still open for this tab.
        if spaceMoveAsked?.tab == asked.tab {
            spaceMoveAsked?.refusal = refusal
        }
        return false
    }
}

/// The page over a window: open while the model has a tab to move.
struct SpaceMoveSheet: ViewModifier {
    let model: BrowserModel

    func body(content: Content) -> some View {
        content
            .sheet(item: Binding(get: { model.spaceMoveAsked }, set: { model.spaceMoveAsked = $0 })) { _ in
                // What was refused is read from the model, and not from the tab the sheet was
                // opened for: that is the same tab when a refusal comes, and the sheet is not
                // made again for it.
                SpaceMovePage(
                    spaces: model.spaces, current: model.spaceID, refusal: model.spaceMoveAsked?.refusal,
                    move: { space in
                        Task { _ = await model.moveTab(toSpace: space) }
                    },
                    cancel: { model.spaceMoveAsked = nil }
                )
                #if os(macOS)
                .frame(minWidth: 420, minHeight: 320)
                #endif
            }
    }
}

/// The page that asks which Space a tab is moved to: the other Spaces, each a press; under one
/// with other logins, that the page loads again there; and "Cancel".
struct SpaceMovePage: View {
    /// The Spaces as the core listed them, in their order. `nil` until it has.
    let spaces: [WTSpaceSummary]?
    /// The Space the tab is in: the one the window shows.
    let current: UInt64
    /// Why the core would not, by its code.
    let refusal: String?
    /// A Space was pressed: the tab is to go there.
    let move: (UInt64) -> Void
    let cancel: () -> Void

    @Environment(\.locale) private var locale

    var body: some View {
        // It scrolls: with many Spaces, or at a large text size, it is taller than its sheet.
        ScrollView {
            page
        }
    }

    private var page: some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: Tokens.Space.s) {
                Text(Words.spaceMoveTitle)
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                    .accessibilityIdentifier("space-move-title")
                Text(Words.spaceMoveDetail)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(Tokens.Space.l)
            if let spaces {
                let choices = SpaceMoving.choices(from: current, among: spaces)
                ForEach(choices) { choice in
                    Divider()
                    row(choice, withIcons: spaces.contains { !$0.icon.isEmpty })
                }
                Divider()
                if choices.isEmpty {
                    Text(Words.spaceMoveNone)
                        .fixedSize(horizontal: false, vertical: true)
                        .padding(Tokens.Space.l)
                        .accessibilityIdentifier("space-move-none")
                }
            }
            VStack(alignment: .leading, spacing: Tokens.Space.m) {
                if let refusal {
                    Text(verbatim: SpaceMoving.words(for: refusal, locale: locale))
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("space-move-refusal")
                }
                Button(action: cancel) {
                    Text(Words.spaceMoveCancel)
                        .frame(minHeight: BrowserWindowView.hitSize)
                }
                // Neutral, as every button with words is (F14).
                .buttonStyle(.bordered)
                .tint(.primary)
                .keyboardShortcut(.cancelAction)
                .accessibilityIdentifier("space-move-cancel")
            }
            .padding(Tokens.Space.l)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    /// A Space to move the tab to: its mark, its icon where any Space has one, its name, and
    /// under it what its other logins mean for the tab.
    private func row(_ choice: SpaceMoving.Choice, withIcons: Bool) -> some View {
        Button {
            move(choice.space.spaceID)
        } label: {
            HStack(spacing: Tokens.Space.m) {
                SpaceMark(colour: choice.space.colour)
                if withIcons {
                    SpaceIconMark(icon: choice.space.icon)
                        .frame(minWidth: 28)
                }
                VStack(alignment: .leading, spacing: 0) {
                    Text(verbatim: SpaceName.shown(choice.space.name, locale: locale))
                        .fontWeight(.semibold)
                    if choice.hasOtherLogins {
                        Text(Words.spaceMoveOtherLogins)
                            .font(.callout)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                Spacer(minLength: Tokens.Space.m)
            }
            .frame(maxWidth: .infinity, minHeight: BrowserWindowView.hitSize, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .padding(.horizontal, Tokens.Space.l)
        .padding(.vertical, Tokens.Space.xs)
        .accessibilityIdentifier("space-move-\(choice.space.spaceID)")
    }
}
