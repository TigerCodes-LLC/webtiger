// What a page is doing that would keep its tab awake (052): that it plays sound, holds the
// camera or the microphone, and was typed into. WebKit tells an app of the camera and the
// microphone. Of sound and of typing it tells an app nothing, so the adapter hears of them
// from a script of its own, which says yes or no and never what: not what was played, and
// nothing of what was typed. The same script pauses what a page plays, and plays it again,
// when the person asks from a window (110); says that the page is full screen, and has it
// leave when the core asks (112); and says that a film of it plays, and is in picture in
// picture, and puts it there and brings it back when the core asks (111).
import WebKit
import WTContract

/// The adapter's ear for sound and for typing. Its script is in every page and every frame,
/// in a world of the adapter's own: a page's scripts cannot see it, call what it calls, or
/// say anything in its name. It hears that a key the person pressed went into a field (an
/// event the engine made, not one a script did), and that an element of the page began or
/// stopped playing something that can be heard, and says so: each frame for itself, by a
/// name it makes up, with all it knows as it now is. And it pauses what its frame plays, and
/// plays it again, when the adapter calls it there (110).
@MainActor
final class ActivityReports: NSObject, WKScriptMessageHandler {
    static let world = WKContentWorld.world(name: "WebTigerActivity")
    static let name = "doing"
    /// The name of the function the script gives its frame, in this world alone (110): the
    /// adapter calls it to pause what the frame plays, or to play again what it paused.
    static let pauseOrPlayName = "pauseOrPlay"
    /// What the adapter runs in a frame to call it, with `pause` and the name the frame gave
    /// itself (`frame`): a frame that is another page by now has another name.
    static let pauseOrPlay = "return typeof \(pauseOrPlayName) === 'function' && \(pauseOrPlayName)(pause, frame);"
    /// The name of the function the script gives its frame, in this world alone (112): the
    /// adapter calls it to have what is full screen in the frame leave.
    static let leaveName = "leaveFullScreen"
    /// What the adapter runs in a frame to call it, with the name the frame gave itself.
    static let leave = "return typeof \(leaveName) === 'function' && \(leaveName)(frame);"
    /// The names of the functions the script gives its frame, in this world alone (111): the
    /// adapter calls them to have the frame's film go into picture in picture, and come back.
    static let pictureInName = "pictureIn"
    static let pictureOutName = "pictureOut"
    /// What the adapter runs in a frame to call them, with the name the frame gave itself and
    /// whether the adapter's stand-in answers for the system (`standIn`).
    static let pictureIn = "return typeof \(pictureInName) === 'function' && \(pictureInName)(frame, standIn);"
    static let pictureOut = "return typeof \(pictureOutName) === 'function' && \(pictureOutName)(frame, standIn);"

    static let script = """
    (function () {
        'use strict';
        var tell = window.webkit.messageHandlers.\(name);
        var frame = String(Math.random()).slice(2) + String(Date.now());
        var typed = false, sound = false, full = false, video = false, picture = false;
        function say() { tell.postMessage({ frame: frame, sound: sound, typed: typed, full: full, video: video, picture: picture }); }

        // Typing: what goes into a line, a larger field, or a part of the page that can be
        // edited. A box that is ticked, a slider and a button are not typing.
        var notText = { checkbox: 1, radio: 1, range: 1, color: 1, file: 1, button: 1, submit: 1, reset: 1, image: 1, hidden: 1 };
        window.addEventListener('input', function (event) {
            if (typed || !event.isTrusted) { return; }
            var path = event.composedPath();
            var on = path.length ? path[0] : event.target;
            if (!on || on.nodeType !== 1) { return; }
            var field = on.localName === 'textarea' || (on.localName === 'input' && !notText[on.type]) || on.isContentEditable === true;
            if (!field) { return; }
            typed = true;
            say();
        }, true);

        // Sound: the players of the page that are playing, with a sound that is not turned
        // off or all the way down.
        var playing = [];
        function heard(player) { return !player.paused && !player.ended && !player.muted && player.volume > 0; }
        function mind(event) {
            var player = event.target;
            if (!player || player.nodeType !== 1 || (player.localName !== 'audio' && player.localName !== 'video')) { return; }
            var at = playing.indexOf(player);
            if (heard(player)) {
                if (at < 0) { playing.push(player); }
            } else if (at >= 0) {
                playing.splice(at, 1);
            }
            var now = playing.length > 0;
            if (now !== sound) { sound = now; say(); }
        }
        ['play', 'playing', 'pause', 'ended', 'volumechange', 'emptied'].forEach(function (name) {
            window.addEventListener(name, mind, true);
        });
        // The person's pause and play, from a window (110), which the adapter calls in this
        // world, where no script of the page's can: what this frame plays is paused, and kept
        // in mind; asked to play again, what of it is still in the page plays, and the frame
        // says what it then plays, whatever became of it. The players' own pause and play are
        // this world's, which no script of the page's can stand in for.
        var paused = [];
        window.\(pauseOrPlayName) = function (pause, name) {
            if (name !== frame) { return false; }
            if (pause) {
                playing.slice().forEach(function (player) {
                    if (paused.indexOf(player) < 0) { paused.push(player); }
                    player.pause();
                });
                return true;
            }
            var again = paused.filter(function (player) { return player.isConnected; });
            paused = [];
            return Promise.all(again.map(function (player) {
                return Promise.resolve(player.play()).catch(function () {});
            })).then(function () { say(); return true; });
        };
        // Full screen (112): an element of this frame's document is, or a film of its own, as
        // an iPhone shows one. Read in this world, where no script of the page's can change
        // what the document says of it, nor make an event this world takes for the engine's.
        var film = null;
        function mindFull() {
            var now = !!document.fullscreenElement || film !== null;
            if (now !== full) { full = now; say(); }
        }
        ['fullscreenchange', 'webkitfullscreenchange'].forEach(function (name) {
            window.addEventListener(name, mindFull, true);
        });
        window.addEventListener('webkitbeginfullscreen', function (event) {
            if (!event.isTrusted || !event.target || event.target.localName !== 'video') { return; }
            film = event.target;
            mindFull();
        }, true);
        window.addEventListener('webkitendfullscreen', function (event) {
            if (!event.isTrusted || event.target !== film) { return; }
            film = null;
            mindFull();
        }, true);
        // The core's word that the page is to leave full screen (112), which the adapter calls
        // in this world: what is full screen here leaves, as the page's own way out would, and
        // the frame says so as the document does.
        window.\(leaveName) = function (name) {
            if (name !== frame) { return false; }
            if (document.fullscreenElement) { document.exitFullscreen().catch(function () {}); }
            if (film) { film.webkitExitFullscreen(); }
            return true;
        };
        // Picture in picture (111): this frame's films that play with a picture, which picture
        // in picture could take (not one the page keeps from it), and the one of them in the
        // system's window, whoever put it there. Read from what the players and the document
        // say in this world, which no script of the page's can change, whatever event it makes
        // up. Where the app gives the engine no picture in picture of the system's, a stand-in
        // plays its part: the film the adapter asks there is said to be there, and back when it
        // is asked back, and nothing of the system's is shown, nor anything of the page's changed.
        // WebKit says a film is going into the system's window before it is there: its
        // presentation mode changes first, and the document names it only once it is there,
        // with the page's event. One asked back on its way there comes back once it is there.
        var films = [], inPicture = null, standInFilm = null, backOnceThere = null;
        function takes(player) {
            return !player.paused && player.videoWidth > 0 && player.videoHeight > 0 && !player.disablePictureInPicture;
        }
        function there(player) {
            return document.pictureInPictureElement === player || player.webkitPresentationMode === 'picture-in-picture';
        }
        function tellFilms() {
            var nowVideo = films.length > 0, nowPicture = inPicture !== null || standInFilm !== null;
            if (nowVideo !== video || nowPicture !== picture) { video = nowVideo; picture = nowPicture; say(); }
        }
        function mindFilm(event) {
            var player = event.target;
            if (!player || player.nodeType !== 1 || player.localName !== 'video') { return; }
            var at = films.indexOf(player);
            if (takes(player)) {
                // Its pause is heard on itself, wherever it is: a film taken out of the page
                // stops where the window's events no longer reach.
                if (at < 0) { films.push(player); player.addEventListener('pause', mindFilm); }
            } else if (at >= 0) {
                films.splice(at, 1);
            }
            if (there(player)) {
                inPicture = player;
            } else if (inPicture === player) {
                inPicture = null;
            }
            if (backOnceThere === player && document.pictureInPictureElement === player) {
                backOnceThere = null;
                document.exitPictureInPicture().catch(function () {});
            } else if (backOnceThere === player && !there(player)) {
                backOnceThere = null;
            }
            tellFilms();
        }
        ['play', 'playing', 'ended', 'emptied', 'loadedmetadata', 'resize',
         'enterpictureinpicture', 'leavepictureinpicture', 'webkitpresentationmodechanged'].forEach(function (name) {
            window.addEventListener(name, mindFilm, true);
        });
        // The core's word that the frame's film go into picture in picture (111), which the
        // adapter calls in this world, as a person's press would: of the films that play, the
        // one with the most of its picture in sight goes. The page's events then say what
        // became of it; or the stand-in says it is there. The system is asked only where the
        // adapter says outright that the stand-in is not to answer.
        window.\(pictureInName) = function (name, standIn) {
            if (name !== frame || inPicture !== null) { return false; }
            var best = null, most = -1;
            films.forEach(function (player) {
                if (!takes(player)) { return; }
                var box = player.getBoundingClientRect();
                var seen = Math.max(0, Math.min(box.right, innerWidth) - Math.max(box.left, 0)) *
                    Math.max(0, Math.min(box.bottom, innerHeight) - Math.max(box.top, 0));
                if (seen > most) { best = player; most = seen; }
            });
            if (best === null) { return false; }
            if (standIn !== false) { standInFilm = best; tellFilms(); return true; }
            if (typeof best.requestPictureInPicture !== 'function') { return false; }
            return best.requestPictureInPicture().then(function () { return true; }, function () { return false; });
        };
        // And that it come back: the stand-in's, or the one in the system's window.
        window.\(pictureOutName) = function (name, standIn) {
            if (name !== frame) { return false; }
            if (standIn !== false) {
                standInFilm = null;
                tellFilms();
                return true;
            }
            if (document.pictureInPictureElement) {
                return document.exitPictureInPicture().then(function () { return true; }, function () { return false; });
            }
            if (inPicture === null) { return false; }
            backOnceThere = inPicture;
            return true;
        };
        // A frame that goes takes its sound with it, its full screen, and its films.
        window.addEventListener('pagehide', function () {
            if (sound || full || video || picture) {
                playing = []; sound = false; film = null; full = false;
                films = []; inPicture = null; standInFilm = null; backOnceThere = null; video = false; picture = false;
                say();
            }
        }, true);
    }());
    """

    /// The page each web view is, to be told what its frames say. A web view that has gone
    /// takes its own away.
    private let pages = NSMapTable<WKWebView, Page>.weakToWeakObjects()

    /// Puts the script, and this ear, in what a web view's pages are given. Web views a page
    /// opens are given the same by WebKit.
    func listen(in controller: WKUserContentController) {
        controller.addUserScript(
            WKUserScript(source: Self.script, injectionTime: .atDocumentStart, forMainFrameOnly: false, in: Self.world)
        )
        controller.add(self, contentWorld: Self.world, name: Self.name)
    }

    /// What a page's frames say is told to that page from now.
    func attend(_ page: Page) {
        pages.setObject(page, forKey: page.webView)
    }

    func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) {
        guard let webView = message.webView, let body = message.body as? [String: Any], let frame = body["frame"] as? String
        else { return }
        let said = FrameDoing(
            sound: body["sound"] as? Bool ?? false, typed: body["typed"] as? Bool ?? false, full: body["full"] as? Bool ?? false,
            video: body["video"] as? Bool ?? false, picture: body["picture"] as? Bool ?? false
        )
        // The frame is reached again by the way it spoke (110).
        pages.object(forKey: webView)?.heard(frame: frame, saying: said, in: message.frameInfo)
    }
}

/// What one frame of a page says it is doing, all of it as it now is.
struct FrameDoing {
    /// It plays something that can be heard (052).
    var sound = false
    /// The person typed into a field of it (052).
    var typed = false
    /// An element of it, or a film of its own, is full screen (112).
    var full = false
    /// A film of it plays with a picture, which picture in picture could take (111).
    var video = false
    /// A film of it is in picture in picture, or the stand-in's is (111).
    var picture = false
}

/// What the adapter knows of one page that would keep its tab awake: which of its frames are
/// playing sound, whether it was typed into, and what was last reported of it; and which of
/// its frames the person paused from a window, and whether the core waits for a word (110);
/// which of its frames have something full screen (112); and which play a film, and which
/// have one in picture in picture (111). It is of the page: a commit starts it again.
struct PageDoing {
    /// How long frames told to play again have to say what they then play, before the page
    /// is told of as it is (110).
    static let playedSaidWithin: Duration = .seconds(2)

    /// The frames that are playing something that can be heard, by the names they gave
    /// themselves.
    private var playing: Set<String> = []
    /// The person typed into a field of the page, in whichever frame.
    private var typedInto = false
    /// The frames that have something full screen (112), by the names they gave themselves.
    private var full: Set<String> = []
    /// The frames that play a film with a picture (111), in the order they said so.
    private var films: [String] = []
    /// The frames that have a film in picture in picture (111).
    private var pictured: Set<String> = []
    /// What the core was last told. A page that has just committed has none of it, as the
    /// core takes it (engine.proto).
    private var reported = WTPageActivityChanged()
    /// The frames whose sound the person paused from a window, until they are asked to play
    /// again (110), in the order they were paused.
    private var paused: [String] = []
    /// The core waits to hear what the page plays once it was asked to play again (110): the
    /// next word is sent, even where it is what the core was last told.
    private var owed = false

    /// A frame said what it is doing, all of it as it now is.
    mutating func heard(frame: String, saying doing: FrameDoing) {
        if doing.sound {
            playing.insert(frame)
        } else {
            playing.remove(frame)
        }
        // What was typed stays typed for as long as the page is the tab's (052 D1).
        typedInto = typedInto || doing.typed
        if doing.full {
            full.insert(frame)
        } else {
            full.remove(frame)
        }
        if !doing.video {
            films.removeAll { $0 == frame }
        } else if !films.contains(frame) {
            films.append(frame)
        }
        if doing.picture {
            pictured.insert(frame)
        } else {
            pictured.remove(frame)
        }
    }

    /// The frames to tell to leave full screen (112): each that has something full screen.
    var fullScreenFrames: [String] {
        full.sorted()
    }

    /// The frame to tell to put its film in picture in picture (111): the page's own (`main`),
    /// where a film of it plays, or else the first that said one of its does. None where none
    /// plays.
    func filmFrame(main: String?) -> String? {
        if let main, films.contains(main) {
            return main
        }
        return films.first
    }

    /// The frames to tell to bring their film back (111): each that has one there.
    var pictureFrames: [String] {
        pictured.sorted()
    }

    /// The person paused what the page plays, from a window (110): the frames to tell, each
    /// kept in mind. Each then says that it plays nothing, as its players stop.
    mutating func pause() -> [String] {
        let told = playing.sorted()
        for frame in told where !paused.contains(frame) {
            paused.append(frame)
        }
        return told
    }

    /// The person asked the page to play again what was paused (110): the frames to tell, each
    /// to play what it paused and to say what it then plays, once its players have started or
    /// would not. The core waits for that word, and is sent the next even where it is what it
    /// was told before. None where no frame was paused: nobody will say, and the page is to be
    /// told of now.
    mutating func play() -> [String] {
        owed = true
        let told = paused
        paused = []
        return told
    }

    /// Another page has committed: it is doing none of it yet, and none of it was paused.
    mutating func committed() {
        self = PageDoing()
    }

    /// What there is to tell the core now, with what WebKit says of the camera and the
    /// microphone: nil when it is what the core was last told, unless the core waits to be
    /// told (110).
    mutating func news(camera: WKMediaCaptureState, microphone: WKMediaCaptureState) -> WTPageActivityChanged? {
        var doing = WTPageActivityChanged()
        doing.playsSound = !playing.isEmpty
        doing.captures = Self.captures(camera: camera, microphone: microphone)
        doing.typedInto = typedInto
        doing.fullScreen = !full.isEmpty
        doing.playsVideo = !films.isEmpty
        doing.inPicture = !pictured.isEmpty
        guard doing != reported || owed else { return nil }
        owed = false
        reported = doing
        return doing
    }

    /// Whether the page holds the camera or the microphone. One that is held and muted is
    /// held: the page has it still.
    static func captures(camera: WKMediaCaptureState, microphone: WKMediaCaptureState) -> Bool {
        camera != .none || microphone != .none
    }
}

/// Whose picture in picture a page's film goes into when the core asks (111): the system's
/// window only where the app gives it. With none, a stand-in of the adapter's answers for the
/// system: the film is said to be there, and back when it is asked back, as the page's events
/// would say it, and nothing of the system's is shown, nor anything of the page's changed.
///
/// The engine does not ask AVKit whether the device has picture in picture: linked into the
/// app, AVKit had the system reach for the person's contacts as the process started (111 §8).
/// Where the device has none, WebKit refuses the script's ask, and nothing comes of it.
public struct PictureInPicture: Equatable, Sendable {
    let standsIn: Bool

    /// Nothing of the system's: for fake mode, a profile, and the adapter suite.
    public static let standIn = PictureInPicture(standsIn: true)
    /// The system's window, on a Mac, an iPhone and an iPad.
    public static let system = PictureInPicture(standsIn: false)
}

extension WebKitEngine {
    /// What the core asks of what a page does: that its sound pause or play again (110), that
    /// it leave full screen (112), and that its film go into picture in picture or come back
    /// (111). The adapter's script does each, in every frame of the page it concerns, and what
    /// then is is said as what the page does.
    func pageDoing(_ request: WTHostRequest.OneOf_Kind) -> WTHostResponse.OneOf_Kind {
        switch request {
        case let .webViewSound(sound):
            guard let page = pages[sound.webViewID] else { return failure("webview.unknown") }
            page.sound(pause: sound.pause)
        case let .webViewLeaveFullScreen(leave):
            guard let page = pages[leave.webViewID] else { return failure("webview.unknown") }
            page.leaveFullScreen()
        case let .webViewPictureInPicture(asked):
            guard let page = pages[asked.webViewID] else { return failure("webview.unknown") }
            page.picture(enter: asked.enter, standIn: pictureInPicture.standsIn)
        default:
            return failure("host.unsupported")
        }
        return .ack(WTAck())
    }
}
