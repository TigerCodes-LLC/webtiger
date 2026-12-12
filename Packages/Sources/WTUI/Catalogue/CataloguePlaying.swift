// What is playing among a window's tabs (110), as the design catalogue shows it: a song, in a
// tab of another Space, whose title is longer than the row is wide, playing or paused from the
// window; and its row by itself.
import SwiftUI
import WTContract

enum CataloguePlaying {
    /// The window's tabs: the one in front, and one more.
    static func tabs(front: WTTabSummary) -> [WTTabSummary] {
        var news = WTTabSummary()
        news.tabID = 22
        news.title = "News"
        news.host = "news.example.com"
        news.iconID = CatalogueIcons.green
        return [front, news]
    }

    /// What plays. Playing, its site's icon is known; paused, it is not, and the mark for sound
    /// stands in its place.
    static func song(paused: Bool) -> WTPlayingView {
        var song = WTTabSummary()
        song.tabID = 50
        song.title = "A song whose title is longer than the row is wide"
        song.host = "music.example.com"
        song.iconID = paused ? 0 : CatalogueIcons.orange
        song.keepsAwake = paused ? [] : [.sound]
        var playing = WTPlayingView()
        playing.tab = song
        playing.spaceID = 2
        playing.paused = paused
        return playing
    }
}

/// The row by itself, playing or paused, at the width of the catalogue's sidebar. In a picture
/// of the whole window it is fewer than a hundredth of the pixels, which the pictures'
/// comparison lets differ: alone, nothing of it goes unseen.
struct CataloguePlayingRow: View {
    @State private var model: BrowserModel

    init(paused: Bool) {
        _model = State(initialValue: BrowserModel(session: (paused ? CatalogueState.playingPaused : .playing).session()))
    }

    var body: some View {
        // Something to appear while the row has nothing to draw, until the model has opened.
        VStack(spacing: 0) {
            PlayingRow(model: model)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .task { await model.open() }
    }
}
