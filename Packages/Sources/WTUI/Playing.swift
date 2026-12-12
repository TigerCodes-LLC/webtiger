// What is playing among a window's tabs (110), the window's part: a row at the foot of the
// sidebar (a Mac's, an iPad's), above the Space and the window's buttons, with the tab's icon
// and its name, which bring the tab in front in its Space, and a button that pauses what it
// plays or plays it again; and in the command bar, on every device, Pause Playback and Resume
// Playback. Which tab, in which Space, and whether it was paused, is the core's word
// (`WindowSnapshot.playing`).
import SwiftUI
import WTContract
import WTDesign

extension BrowserModel {
    /// Pauses what the window's playing tab plays (110). The core says at once that it is.
    func pausePlaying() {
        guard let playing, playing.hasTab else { return }
        var pause = WTPauseSound()
        pause.tabID = playing.tab.tabID
        send(.pauseSound(pause))
    }

    /// Plays again what was paused from the window (110).
    func playPlaying() {
        guard let playing, playing.hasTab else { return }
        var play = WTPlaySound()
        play.tabID = playing.tab.tabID
        send(.playSound(play))
    }

    /// Brings the playing tab in front, its Space shown first (110 §3.3). A private window has
    /// no Space to show: there the tab alone is brought in front.
    func goToPlaying() {
        guard let playing, playing.hasTab else { return }
        if !isPrivate {
            showSpace(playing.spaceID)
        }
        activate(playing.tab.tabID)
    }

    /// Pause Playback while the window's playing tab plays, and Resume Playback while it is
    /// paused from the window (110): the command bar's, which every window has.
    func playingCommands() -> [BarCommand] {
        guard let playing, playing.hasTab else { return [] }
        if playing.paused {
            return [BarCommand(name: "playing.resume", words: Words.playingCommandResume) { [weak self] in self?.playPlaying() }]
        }
        return [BarCommand(name: "playing.pause", words: Words.playingCommandPause) { [weak self] in self?.pausePlaying() }]
    }
}

/// What is playing (110), at the foot of the sidebar: under a line, the tab's icon (the mark
/// for sound where the window has none for its site) and its name, which bring the tab in
/// front, in its Space; and a button that pauses it, or plays it again. Nothing while nothing
/// plays.
struct PlayingRow: View {
    let model: BrowserModel
    @Environment(\.locale) private var locale
    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        if let playing = model.playing, playing.hasTab {
            VStack(alignment: .leading, spacing: 0) {
                // (A line between the tabs and what plays, and no control: a screen reader is
                // told nothing of it.)
                Divider()
                    .padding(.bottom, Tokens.Space.xs)
                    .accessibilityHidden(true)
                HStack(spacing: 0) {
                    name(of: playing.tab)
                    button(paused: playing.paused)
                }
            }
            .padding(.horizontal, Tokens.Space.m)
            .padding(.top, Tokens.Space.xs)
            .accessibilityElement(children: .contain)
            .accessibilityIdentifier("playing")
        }
    }

    /// The tab's icon and its name: pressed, the tab is in front, in its Space.
    private func name(of tab: WTTabSummary) -> some View {
        Button {
            model.goToPlaying()
        } label: {
            HStack(spacing: Tokens.Space.xs) {
                if let icon = model.icon(of: tab) {
                    SiteIcon(picture: icon, side: SiteIcon.inARow, asleep: false)
                } else {
                    Image(systemName: TabDoing.sound.symbol)
                        .font(.caption2)
                        .accessibilityHidden(true)
                }
                Text(verbatim: TabStrip.shownName(of: tab, locale: locale))
                    // One line, cut at its end; at the sizes of text for accessibility, up
                    // to three, so that a short name is whole and a long one leaves the
                    // tabs room. It is read out whole.
                    .lineLimit(textSize.isAccessibilitySize ? 3 : 1)
            }
            .padding(.leading, Tokens.Space.s)
            .frame(maxWidth: .infinity, minHeight: BrowserWindowView.hitSize, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityHint(Text(Words.playingGo))
        .accessibilityIdentifier("playing-go")
    }

    /// Pause while the tab plays; Play while it is paused from the window.
    private func button(paused: Bool) -> some View {
        let press = PlayingPress(paused: paused)
        return Button {
            switch press {
            case .pause: model.pausePlaying()
            case .play: model.playPlaying()
            }
        } label: {
            Label { Text(press.words) } icon: { Image(systemName: press.symbol) }
                .labelStyle(.iconOnly)
                .frame(minWidth: BrowserWindowView.hitSize, minHeight: BrowserWindowView.hitSize)
                .contentShape(Rectangle())
        }
        .buttonStyle(.borderless)
        .help(Text(press.words))
        .accessibilityIdentifier("playing-button")
    }
}

/// What the row's button does (110): it pauses while the tab plays, and plays again what was
/// paused from the window. Its words and its picture are chosen here together, so that the one
/// cannot say Pause while the other shows Play: two pictures differ by too few pixels for the
/// row's pictures to see it, and the UI suites read the words.
enum PlayingPress: Equatable {
    case pause
    case play

    init(paused: Bool) {
        self = paused ? .play : .pause
    }

    /// The system's picture for it: two bars, or a triangle, as every player has.
    var symbol: String {
        switch self {
        case .pause: "pause.fill"
        case .play: "play.fill"
        }
    }

    /// Its words: the button's name to a screen reader, and its help.
    var words: Word {
        switch self {
        case .pause: Words.playingPause
        case .play: Words.playingPlay
        }
    }
}
