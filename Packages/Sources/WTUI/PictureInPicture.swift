// Picture in picture (111), the window's part: in the command bar, on every device, Picture in
// Picture while the page the window shows plays a video, and Leave Picture in Picture while its
// video is in picture in picture. Which tab, and whether its video is there, is the core's word
// (`WindowSnapshot.picture`); a Quick window has none. The core itself puts a video there as its
// tab is left, and brings it back as the tab is shown again (D1, D2). A tab whose video is there
// has a mark in the row (`TabDoing`, 058).
import WTContract

extension BrowserModel {
    /// Asks for the video of the page the window shows to go into picture in picture, or to come
    /// back (111 D4). Nothing is taken as done: the page says what came of it.
    func askPictureInPicture(enter: Bool) {
        guard let picture else { return }
        var asked = WTPictureInPicture()
        asked.tabID = picture.tabID
        asked.enter = enter
        send(.pictureInPicture(asked))
    }

    /// Picture in Picture while the page the window shows plays a video that is not there, and
    /// Leave Picture in Picture while it is (111 D4): the command bar's.
    func pictureCommands() -> [BarCommand] {
        guard let picture else { return [] }
        if picture.shown {
            return [BarCommand(name: "picture.leave", words: Words.pictureInPictureCommandLeave) { [weak self] in
                self?.askPictureInPicture(enter: false)
            }]
        }
        return [BarCommand(name: "picture.enter", words: Words.pictureInPictureCommandEnter) { [weak self] in
            self?.askPictureInPicture(enter: true)
        }]
    }
}
