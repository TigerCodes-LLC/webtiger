// What is playing among a window's tabs (110), as the design catalogue shows it: a song, in a
// tab of another Space, whose title is longer than the row is wide, playing or paused from the
// window.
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
