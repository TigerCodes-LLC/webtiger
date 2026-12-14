// Picture in picture (111), through the adapter, against real WebKit and the test site: that the
// adapter says when a page's film plays and when one is in picture in picture, and has it go
// there and come back when the core asks. Through the adapter's stand-in for the system's window
// on every system: no test puts the system's window on a Mac's screen. The system's own is asked
// only on an iPhone or an iPad: the iPhone simulator has none (111 §3.1), and WebKit refuses
// it; on the iPad simulator, run by hand (D8), the film goes into the system's window and comes
// back. What the adapter knows of it is tested without WebKit too.
import WebKit
import WTContract
@testable import WTWebKit
import XCTest

@MainActor
final class WebKitPictureInPictureTests: AdapterTestCase {
    /// What the adapter has said the page does, in order.
    private func doings(_ id: UInt64) -> [WTPageActivityChanged] {
        reports(id).compactMap { report in
            guard case let .pageActivityChanged(doing) = report else { return nil }
            return doing
        }
    }

    /// What the adapter has said of the page's films, in order: "plays" where a film plays and
    /// "still" where none does, with " there" where one is in picture in picture.
    private func films(_ id: UInt64) -> [String] {
        doings(id).map { ($0.playsVideo ? "plays" : "still") + ($0.inPicture ? " there" : "") }
    }

    /// A web view on a page of the test site, in a window: WebKit plays no film of a web view
    /// in none (111 §3.1). On a Mac the window is not on the screen. What lets the window go.
    private func filmPage(_ path: String = "/film", titled title: String = "Film", id: UInt64 = 1) async throws -> () -> Void {
        await create(id)
        await load(id, site.url(path))
        await wait(id, "the page") { self.finished($0) && self.hasTitle(title)($0) }
        #if os(macOS)
            let window = try window(for: id)
            return { window.close() }
        #else
            let window = try shown(id)
            return { window.isHidden = true }
        #endif
    }

    /// A press of the page's button, which plays its film; and the adapter's word that it plays.
    private func play(_ id: UInt64 = 1) async {
        await run("document.getElementById('play').click()", in: id)
        await wait(id, "the film said to play") { _ in self.films(id).last == "plays" }
    }

    private func picture(_ id: UInt64, enter: Bool) async -> WTHostResponse.OneOf_Kind {
        var asked = WTWebViewPictureInPicture()
        asked.webViewID = id
        asked.enter = enter
        return await engine.answer(.webViewPictureInPicture(asked))
    }

    /// Every event the page heard of its film.
    private func events(_ id: UInt64 = 1) async -> String {
        await run("document.getElementById('events').textContent", in: id) as? String ?? ""
    }

    /// Every event the page heard of its film, once it has heard these words so many times, or
    /// a minute has gone (`Patience`).
    private func heard(_ words: String, times: Int = 1, _ id: UInt64 = 1) async -> String {
        var all = ""
        for _ in 0 ..< Patience.steps {
            all = await events(id)
            if all.components(separatedBy: words).count - 1 >= times {
                break
            }
            try? await Task.sleep(for: .milliseconds(10))
        }
        return all
    }

    // MARK: What the adapter knows

    func testTheFramesThatPlayAFilmOrHaveOneThereMakeThePagesWord() throws {
        var doing = PageDoing()
        doing.heard(frame: "a", saying: FrameDoing(video: true))
        var news = try XCTUnwrap(doing.news(camera: .none, microphone: .none))
        XCTAssertTrue(news.playsVideo)
        XCTAssertFalse(news.inPicture)
        doing.heard(frame: "b", saying: FrameDoing(video: true, picture: true))
        news = try XCTUnwrap(doing.news(camera: .none, microphone: .none))
        XCTAssertTrue(news.inPicture)
        XCTAssertEqual(doing.pictureFrames, ["b"])
        // The page's own frame first, where a film of it plays; else the first that said one did.
        XCTAssertEqual(doing.filmFrame(main: nil), "a")
        XCTAssertEqual(doing.filmFrame(main: "b"), "b")
        XCTAssertEqual(doing.filmFrame(main: "c"), "a", "a page whose own frame plays none")
        doing.heard(frame: "a", saying: FrameDoing(sound: true))
        XCTAssertEqual(doing.filmFrame(main: "a"), "b", "a's film stopped")
        doing.heard(frame: "a", saying: FrameDoing(sound: true, video: true))
        XCTAssertEqual(doing.filmFrame(main: nil), "b", "the first that said so, in the order said")
        doing.heard(frame: "b", saying: FrameDoing(picture: true))
        XCTAssertEqual(doing.filmFrame(main: nil), "a")
        XCTAssertEqual(doing.pictureFrames, ["b"], "a film there that plays no more is there still")
        news = try XCTUnwrap(doing.news(camera: .none, microphone: .none))
        XCTAssertTrue(news.playsVideo)
        XCTAssertTrue(news.inPicture)
        XCTAssertTrue(news.playsSound, "all that is known, as it now is")
        doing.heard(frame: "a", saying: FrameDoing())
        doing.heard(frame: "b", saying: FrameDoing())
        news = try XCTUnwrap(doing.news(camera: .none, microphone: .none))
        XCTAssertFalse(news.playsVideo)
        XCTAssertFalse(news.inPicture)
        XCTAssertNil(doing.filmFrame(main: "a"))
        XCTAssertEqual(doing.pictureFrames, [])
    }

    func testACommitForgetsTheFilmsAndThePicture() {
        var doing = PageDoing()
        doing.heard(frame: "a", saying: FrameDoing(video: true, picture: true))
        XCTAssertEqual(doing.news(camera: .none, microphone: .none)?.inPicture, true)
        doing.committed()
        XCTAssertNil(doing.filmFrame(main: "a"))
        XCTAssertEqual(doing.pictureFrames, [])
        XCTAssertNil(doing.news(camera: .none, microphone: .none), "a page that has just committed is doing none of it")
    }

    // MARK: Against WebKit

    func testAFilmThatPlaysIsSaidAndOneThatStopsIsSaidToHave() async throws {
        let done = try await filmPage()
        defer { done() }
        await play()
        XCTAssertEqual(doings(1).last?.playsSound, false, "a film with no sound is not heard")
        await run("film.pause()", in: 1)
        await wait(1, "the film said to have stopped") { _ in self.films(1) == ["plays", "still"] }
    }

    func testTheStandInPutsTheFilmThereAndBringsItBackAndThePageHearsNothingOfIt() async throws {
        XCTAssertEqual(engine.pictureInPicture, .standIn, "an engine nobody gave the system's stands in")
        let done = try await filmPage()
        defer { done() }
        await play()
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        await wait(1, "the film said to be there") { _ in self.films(1) == ["plays", "plays there"] }
        // Asked again, there is nothing more to do.
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
        await wait(1, "the film said to be back") { _ in self.films(1) == ["plays", "plays there", "plays"] }
        guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(films(1), ["plays", "plays there", "plays"], "nothing more")
        let heard = await events()
        XCTAssertFalse(heard.contains("pictureinpicture"), heard)
        XCTAssertFalse(heard.contains("presentationmode"), heard)
    }

    func testAFramesFilmGoesThereAndComesBackAndGoesWithItsFrame() async throws {
        let done = try await filmPage("/film-in-a-frame", titled: "Film in a frame")
        defer { done() }
        // A press of the frame's button: the frame is of the page's own origin.
        await run("document.getElementById('frame').contentDocument.getElementById('play').click()", in: 1)
        await wait(1, "the frame's film said to play") { _ in self.films(1) == ["plays"] }
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        await wait(1, "the frame's film said to be there") { _ in self.films(1) == ["plays", "plays there"] }
        guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
        await wait(1, "the frame's film said to be back") { _ in self.films(1) == ["plays", "plays there", "plays"] }
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        await wait(1, "there again") { _ in self.films(1).count == 4 }
        // The frame goes, and takes its film with it, and the stand-in's picture.
        await run("document.getElementById('frame').remove(); 0", in: 1)
        await wait(1, "the page said to play no film") { _ in self.films(1) == ["plays", "plays there", "plays", "plays there", "still"] }
    }

    func testAFilmTakenOutOfThePageIsSaidToPlayNoMore() async throws {
        let done = try await filmPage()
        defer { done() }
        await play()
        await run("film.remove(); 0", in: 1)
        await wait(1, "the film said to have stopped") { _ in self.films(1) == ["plays", "still"] }
    }

    /// A film the page keeps from picture in picture once it plays, of which nothing is said
    /// until its player next says something, is not put there: there is no other to put there.
    func testAFilmThePageKeepsFromPictureInPictureOnceItPlaysIsNotPutThere() async throws {
        let done = try await filmPage()
        defer { done() }
        await play()
        // Once the film has begun: what its player says as it begins would say that it is kept.
        await wait(1, "the film playing") { self.hasTitle("Played")($0) }
        await run("film.disablePictureInPicture = true; 0", in: 1)
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(films(1), ["plays"])
    }

    /// A video that plays only sound has no picture to put there: it is not said to play a film.
    func testAVideoWithNoPictureIsNotSaidToPlayAFilm() async throws {
        let done = try await filmPage()
        defer { done() }
        await run(
            "var tune = document.createElement('video'); tune.muted = true; tune.loop = true; tune.playsInline = true; "
                + "tune.src = '/tune.wav'; tune.addEventListener('playing', function () { document.title = 'Tune playing'; }); "
                + "document.body.append(tune); tune.play(); 0",
            in: 1
        )
        await wait(1, "the tune playing") { self.hasTitle("Tune playing")($0) }
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(films(1), [], "a video with no picture")
        await play()
    }

    /// The page's own film goes before a frame's, though the frame's said first that it plays;
    /// and one is asked back of the frame whose film is there, whichever would go now.
    func testThePagesOwnFilmGoesBeforeAFramesThatSaidFirst() async throws {
        let done = try await filmPage("/film-in-a-frame", titled: "Film in a frame")
        defer { done() }
        await run("document.getElementById('frame').contentDocument.getElementById('play').click()", in: 1)
        await wait(1, "the frame's film said to play") { _ in self.films(1) == ["plays"] }
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        await wait(1, "the frame's film said to be there") { _ in self.films(1) == ["plays", "plays there"] }
        // A film of the page's own, made by its script and played. Nothing new is said of the
        // page as a whole: a film plays still, and one is there.
        await run(
            "var own = document.createElement('video'); own.muted = true; own.loop = true; own.playsInline = true; "
                + "own.width = 320; own.height = 180; own.src = '/film.mp4'; "
                + "own.addEventListener('playing', function () { document.title = 'Own playing'; }); "
                + "document.body.prepend(own); own.play(); 0",
            in: 1
        )
        await wait(1, "the page's own film playing") { self.hasTitle("Own playing")($0) }
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(films(1), ["plays", "plays there"])
        // Asked back: the frame's, which is there, though the page's own would go now.
        guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
        await wait(1, "the frame's film said to be back") { _ in self.films(1) == ["plays", "plays there", "plays"] }
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        await wait(1, "a film said to be there") { _ in self.films(1).count == 4 }
        // The frame goes, and its film with it: the one there is the page's own, there still.
        await run("document.getElementById('frame').remove(); 0", in: 1)
        try? await Task.sleep(for: .milliseconds(600))
        XCTAssertEqual(films(1), ["plays", "plays there", "plays", "plays there"])
        guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
        await wait(1, "the film said to be back") { _ in self.films(1).count == 5 }
        XCTAssertEqual(films(1).last, "plays")
    }

    func testNothingComesOfAPageWithNoFilmAndAWebViewThatIsNotThereIsRefused() async throws {
        let done = try await filmPage()
        defer { done() }
        guard case let .error(error) = await picture(2, enter: true) else { return XCTFail("not refused") }
        XCTAssertEqual(error.code, "webview.unknown")
        // The film has not been played: there is none to put there, nor any to bring back.
        guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
        guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(films(1), [])
    }

    /// What a page's own script makes up is taken neither for a film that plays nor for one in
    /// picture in picture; and a film the page keeps from picture in picture is not said to play.
    func testWhatAPagesScriptMakesUpOrKeepsFromPictureInPictureIsNotSaid() async throws {
        let done = try await filmPage()
        defer { done() }
        await run("film.dispatchEvent(new Event('playing')); film.dispatchEvent(new Event('enterpictureinpicture')); 0", in: 1)
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(films(1), [])
        await run("film.disablePictureInPicture = true; document.getElementById('play').click()", in: 1)
        await wait(1, "the film playing") { self.hasTitle("Played")($0) }
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(films(1), [], "a film the page keeps from picture in picture")
        let heard = await events()
        XCTAssertTrue(heard.contains("Event enterpictureinpicture"), "the page heard what it made up: \(heard)")
    }

    #if os(iOS)
        /// An iPhone plays a film in the page where the page asks for that (D7), and full
        /// screen, WebKit's own, where it does not. An iPad plays every film in the page.
        func testAFilmPlaysInThePageWhereThePageAsksAndElsewhereFullScreen() async throws {
            let done = try await filmPage()
            defer { done() }
            await play()
            try? await Task.sleep(for: .milliseconds(400))
            let inPage = await events()
            XCTAssertFalse(inPage.contains("webkitbeginfullscreen"), inPage)
            XCTAssertFalse(doings(1).contains(where: \.fullScreen))
            guard UIDevice.current.userInterfaceIdiom == .phone else { return }
            let other = try await filmPage("/film?inline=no", id: 2)
            defer { other() }
            await run("document.getElementById('play').click()", in: 2)
            await wait(2, "the film said to be full screen") { _ in self.doings(2).contains(where: \.fullScreen) }
            let full = await events(2)
            XCTAssertTrue(full.contains("Event webkitbeginfullscreen"), full)
        }

        /// The system's own picture in picture is asked of the page's film. The iPhone simulator
        /// has none, and WebKit refuses the ask: nothing comes of it. Run by hand on the iPad
        /// simulator (D8), the film goes into the system's window and comes back; asked back on
        /// its way there, it comes back once it is there; and asked there as its web view leaves
        /// its window, it goes there and plays.
        func testTheSystemsPictureInPictureIsAskedOfThePagesFilm() async throws {
            engine.pictureInPicture = .system
            let done = try await filmPage()
            defer { done() }
            await play()
            let offered = await run("document.pictureInPictureEnabled", in: 1) as? Bool
            guard offered == true else {
                guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
                try? await Task.sleep(for: .milliseconds(600))
                XCTAssertEqual(films(1), ["plays"])
                let refused = await events()
                XCTAssertFalse(refused.contains("pictureinpicture"), refused)
                return
            }
            // A smaller film of the page's own, which plays too: the larger goes.
            await run(
                "var small = document.createElement('video'); small.muted = true; small.loop = true; small.playsInline = true; "
                    + "small.width = 32; small.height = 18; small.src = '/film.mp4'; document.body.append(small); small.play(); 0",
                in: 1
            )
            try? await Task.sleep(for: .milliseconds(600))
            guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
            await wait(1, "the film said to be there") { _ in self.films(1).last?.hasSuffix(" there") == true }
            // WebKit says it is going there before it is: the page's event says when it is.
            let there = await heard("Event enterpictureinpicture")
            XCTAssertTrue(there.contains("Event enterpictureinpicture"), there)
            let which = await run("document.pictureInPictureElement === film", in: 1) as? Bool
            XCTAssertEqual(which, true, "the larger film")
            guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
            await wait(1, "the film said to be back") { _ in self.films(1).last?.hasSuffix(" there") == false }
            let back = await heard("Event leavepictureinpicture")
            XCTAssertTrue(back.contains("Event leavepictureinpicture"), back)
            // Asked back as soon as it is said to be going there, before it is: it comes back
            // once it is there.
            guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
            await wait(1, "the film said to be there again") { _ in self.films(1).last?.hasSuffix(" there") == true }
            guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
            await wait(1, "the film said to be back again") { _ in self.films(1).last?.hasSuffix(" there") == false }
            let again = await heard("Event leavepictureinpicture", times: 2)
            XCTAssertEqual(again.components(separatedBy: "Event leavepictureinpicture").count - 1, 2, again)
            // Out of its window and asked there in one turn, as a tab's is when the tab is left:
            // WebKit pauses a silent film of a page out of sight, but not one asked there first.
            let webView = try XCTUnwrap(engine.webView(for: 1))
            let holder = try XCTUnwrap(webView.superview)
            webView.removeFromSuperview()
            guard case .ack = await picture(1, enter: true) else { return XCTFail("not answered") }
            await wait(1, "the film said to be there out of its window") { _ in self.films(1).last == "plays there" }
            let third = await heard("Event enterpictureinpicture", times: 3)
            XCTAssertEqual(third.components(separatedBy: "Event enterpictureinpicture").count - 1, 3, third)
            let paused = await run("film.paused", in: 1) as? Bool
            XCTAssertEqual(paused, false, "it plays there")
            holder.addSubview(webView)
            guard case .ack = await picture(1, enter: false) else { return XCTFail("not answered") }
            await wait(1, "the film said to be back in its window") { _ in self.films(1).last == "plays" }
        }
    #endif
}
