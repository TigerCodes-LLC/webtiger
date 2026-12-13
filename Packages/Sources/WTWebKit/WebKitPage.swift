// One web view of the WebKit adapter's (001 §5): the delegates that turn what WebKit says of
// it into the contract's events. It decides nothing: whether a navigation may happen is the
// core's answer, asked through the engine.
import WebKit
import WTContract

/// One web view and the delegates that turn its callbacks into the contract's events
/// (001 §5 has the mapping).
@MainActor
final class Page: NSObject, WKNavigationDelegate, WKUIDelegate {
    let id: UInt64
    let webView: WKWebView
    /// The login set the web view's pages run in, and whether it is a private one.
    let loginSet: UUID
    let isPrivate: Bool
    /// The web view's pages are told Global Privacy Control (069): the loads the shell begins
    /// for it carry the header.
    let tellsPrivacySignal: Bool
    private(set) weak var engine: WebKitEngine?
    private var observations: [NSKeyValueObservation] = []
    /// A main-frame load has started and not yet committed or failed.
    private(set) var provisional = false
    /// The address last reported as the page on screen, by a commit or an address change.
    private var reportedURL: URL?
    /// What the page is doing that would keep its tab awake (052), as far as is known.
    private var doing = PageDoing()
    /// The way to each frame of the page that has said what it is doing, by the name it gave
    /// itself (110): what the adapter tells it to pause or to play again goes there. Of the
    /// page, as what it is doing is.
    private var frames: [String: WKFrameInfo] = [:]
    /// A navigation was refused on the core's verdict while a load had started and not yet
    /// committed. If that load now ends as interrupted, the refusal was of where it was
    /// redirected to, and the load's end is the refusal's.
    var refusedWhileProvisional = false
    /// Where the adapter last sent the page on to, in place of a link that was pressed
    /// (074): the navigation that goes there is the adapter's own, and is not asked about.
    var sentOn: URL?
    /// The lists of Guard's rules the web view is under (076): those attached to it, the
    /// parts of one list (081). None where Guard is off for its page, and while there are
    /// no rules.
    var guardRules: [WKContentRuleList] = []

    init(id: UInt64, webView: WKWebView, loginSet: UUID, isPrivate: Bool, tellsPrivacySignal: Bool, engine: WebKitEngine) {
        self.id = id
        self.webView = webView
        self.loginSet = loginSet
        self.isPrivate = isPrivate
        self.tellsPrivacySignal = tellsPrivacySignal
        self.engine = engine
        super.init()
        webView.navigationDelegate = self
        webView.uiDelegate = self
        observe()
        engine.activity.attend(self)
        engine.refused.attend(self)
        engine.printAsks.attend(self)
        #if os(iOS)
            engine.touches.watch(webView)
        #endif
    }

    /// A frame of the page said what it is doing (052): that it plays sound, that it was
    /// typed into, that something of it is full screen (112), and that a film of it plays or
    /// is in picture in picture (111). It is reached again by the way it spoke (110).
    func heard(frame: String, saying said: FrameDoing, in frameInfo: WKFrameInfo) {
        frames[frame] = frameInfo
        doing.heard(frame: frame, saying: said)
        reportDoing()
    }

    /// The core asked that the page leave full screen (112): each frame that said something of
    /// its own is full screen is told, by the way it last spoke, in the adapter's world, and
    /// says what then is, as the page's own way out would have it. One that has gone is
    /// reached by nothing; none that is full screen, nothing is told.
    func leaveFullScreen() {
        for name in doing.fullScreenFrames {
            guard let frame = frames[name] else { continue }
            webView.callAsyncJavaScript(ActivityReports.leave, arguments: ["frame": name], in: frame, in: ActivityReports.world)
        }
    }

    /// The core asked that the page's film go into picture in picture, or come back (111). To
    /// go, the page's own frame is told, where a film of it plays, or else the first frame that
    /// said one of its does; to come back, each frame that said a film of it is there. Each by
    /// the way it last spoke, in the adapter's world, and each then says what became of it.
    /// With the stand-in, nothing of the system's is asked. None that has one, nothing is told.
    func picture(enter: Bool, standIn: Bool) {
        let main = frames.first { $0.value.isMainFrame }?.key
        let names = enter ? doing.filmFrame(main: main).map { [$0] } ?? [] : doing.pictureFrames
        for name in names {
            guard let frame = frames[name] else { continue }
            webView.callAsyncJavaScript(
                enter ? ActivityReports.pictureIn : ActivityReports.pictureOut,
                arguments: ["frame": name, "standIn": standIn],
                in: frame,
                in: ActivityReports.world
            )
        }
    }

    /// The person paused what the page plays, from a window, or asked it to play again (110).
    /// Each frame told to play says what it then plays. Where none was told, or none has said
    /// in a while (a frame that went meanwhile says nothing), the page is told of as it is:
    /// the core waits for a word.
    func sound(pause: Bool) {
        if pause {
            tell(doing.pause(), pause: true)
            return
        }
        guard tell(doing.play(), pause: false) else {
            reportDoing()
            return
        }
        Task { [weak self] in
            try? await Task.sleep(for: PageDoing.playedSaidWithin)
            // Unless the web view has gone meanwhile.
            guard let self, engine?.webView(for: id) === webView else { return }
            reportDoing()
        }
    }

    /// Tells frames of the page, each by the way it last spoke, to pause what they play or to
    /// play again what they paused, in the adapter's world (110). True where any was told. One
    /// that has gone is reached by nothing; one that is another page by now is reached, and
    /// does nothing, as it is not the frame that was named.
    @discardableResult
    private func tell(_ names: [String], pause: Bool) -> Bool {
        let reached = names.compactMap { name in frames[name].map { (name, $0) } }
        for (name, frame) in reached {
            webView.callAsyncJavaScript(
                ActivityReports.pauseOrPlay, arguments: ["pause": pause, "frame": name], in: frame, in: ActivityReports.world
            )
        }
        return !reached.isEmpty
    }

    /// Tells the core what the page is doing, when it is not what the core was last told.
    private func reportDoing() {
        guard let news = doing.news(camera: webView.cameraCaptureState, microphone: webView.microphoneCaptureState) else { return }
        engine?.report(id, .pageActivityChanged(news))
    }

    /// Finds text in the page and shows the match, or with empty text clears what a find
    /// showed (010). WebKit's own find: it ignores case, wraps round, shows a match by
    /// selecting it, and says whether there was one. It does not count them.
    func find(_ text: String, backwards: Bool) {
        guard !text.isEmpty else {
            // What a find showed is the page's selection: letting go of it is how the marks
            // go. Asked in a world of the app's own, where no script of the page's runs.
            webView.evaluateJavaScript("getSelection().removeAllRanges()", in: nil, in: .defaultClient) { _ in }
            return
        }
        let configuration = WKFindConfiguration()
        configuration.backwards = backwards
        configuration.caseSensitive = false
        configuration.wraps = true
        webView.find(text, configuration: configuration) { [weak self] result in
            MainActor.assumeIsolated {
                guard let self else { return }
                var found = WTFindResult()
                found.found = result.matchFound
                self.engine?.report(self.id, .findResult(found))
            }
        }
    }

    /// Makes the web view what a state says (051): the list it goes back and forward through,
    /// at the page it was at, which WebKit then loads as it loads any page. False when WebKit
    /// would not take the state (it is not WebKit's, or is damaged, or says no page): the web
    /// view is as it was. WebKit says nothing either way; a state it took is seen by the place
    /// in its list, which is then another.
    func restore(_ state: Data) -> Bool {
        let before = webView.backForwardList.currentItem
        webView.interactionState = state
        let now = webView.backForwardList.currentItem
        return now != nil && now !== before
    }

    func close() {
        observations.removeAll()
        webView.navigationDelegate = nil
        webView.uiDelegate = nil
        webView.stopLoading()
        webView.removeFromSuperview()
    }

    private func observe() {
        // WebKit changes these on the main thread; the handlers say so to the compiler.
        observations = [
            webView.observe(\.title) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.titleChanged() }
            },
            webView.observe(\.estimatedProgress) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.progressChanged() }
            },
            webView.observe(\.canGoBack) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.historyChanged() }
            },
            webView.observe(\.canGoForward) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.historyChanged() }
            },
            webView.observe(\.url) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.urlChanged() }
            },
            // The camera and the microphone, which WebKit says of itself (052).
            webView.observe(\.cameraCaptureState) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.reportDoing() }
            },
            webView.observe(\.microphoneCaptureState) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.reportDoing() }
            },
        ]
    }

    private func titleChanged() {
        var changed = WTTitleChanged()
        changed.title = webView.title ?? ""
        engine?.report(id, .titleChanged(changed))
    }

    private func progressChanged() {
        var changed = WTProgressChanged()
        changed.fraction = webView.estimatedProgress
        engine?.report(id, .progressChanged(changed))
    }

    private func historyChanged() {
        var changed = WTHistoryChanged()
        changed.canGoBack = webView.canGoBack
        changed.canGoForward = webView.canGoForward
        engine?.report(id, .historyChanged(changed))
    }

    /// WebKit's `url` changed. It changes for many reasons, and only one of them is the page
    /// on screen changing its own address (a fragment, or the History API):
    ///
    /// - `load()` sets it to the address asked for, at once, and a state that is restored
    ///   (051) to the page the state is at;
    /// - a load that starts, or is redirected, sets it to where the load is heading;
    /// - a load that fails sets it back.
    ///
    /// None of those is reported from here: an address that has not committed is not the
    /// page's address, and reporting it would let a page put an address in the field that it
    /// has not become. WebKit is loading in every one of those cases, so a change is reported
    /// only while it is not. A page that changes its address while it is still loading is
    /// caught up with when the load ends (`reconcileAddress`).
    private func urlChanged() {
        guard !provisional, !webView.isLoading else { return }
        reconcileAddress()
    }

    /// Reports the page's address if it is not the one last reported.
    private func reconcileAddress() {
        guard let url = webView.url, url != reportedURL else { return }
        reportedURL = url
        var changed = WTAddressChanged()
        changed.url = url.absoluteString
        engine?.report(id, .addressChanged(changed))
    }

    // MARK: WKNavigationDelegate

    /// What WebKit cannot show, and what says it is to be saved, is a download (013). WebKit
    /// ends the load it was ("interrupted"), which the adapter reports as a load that stopped:
    /// the page on screen stays.
    func webView(_: WKWebView, decidePolicyFor response: WKNavigationResponse) async -> WKNavigationResponsePolicy {
        let disposition = (response.response as? HTTPURLResponse)?.value(forHTTPHeaderField: "Content-Disposition") ?? ""
        let attachment = disposition.trimmingCharacters(in: .whitespaces).lowercased().hasPrefix("attachment")
        return attachment || !response.canShowMIMEType ? .download : .allow
    }

    func webView(_: WKWebView, navigationResponse _: WKNavigationResponse, didBecome download: WKDownload) {
        engine?.downloads.adopt(download, from: id)
    }

    func webView(_: WKWebView, navigationAction _: WKNavigationAction, didBecome download: WKDownload) {
        engine?.downloads.adopt(download, from: id)
    }

    func webView(_ webView: WKWebView, didStartProvisionalNavigation _: WKNavigation?) {
        provisional = true
        engine?.certificates.loadBegan(in: id)
        var started = WTNavigationStarted()
        started.url = webView.url?.absoluteString ?? ""
        engine?.report(id, .navigationStarted(started))
    }

    func webView(_ webView: WKWebView, didCommit _: WKNavigation?) {
        provisional = false
        refusedWhileProvisional = false
        engine?.certificates.loadBegan(in: id)
        // The page that has come is the one Guard is on or off for (076). Its web view was
        // put under the rules, or under none, as the navigation was decided, which is in
        // time for everything the page fetches; asked again here, it is too late for what
        // the page asks for first, and is for what the decision could not know: a window a
        // page opened is one the core has heard of by now, and had not then.
        engine?.guardPage(self, at: webView.url)
        // And what Guard refuses for it is counted from here (083).
        beginsItsCount()
        reportedURL = webView.url
        var committed = WTNavigationCommitted()
        committed.url = webView.url?.absoluteString ?? ""
        engine?.report(id, .navigationCommitted(committed))
        historyChanged()
        // The page before's doings went with it (052), and its frames (110); a camera this one
        // holds already is said.
        doing.committed()
        frames.removeAll()
        reportDoing()
    }

    func webView(_ webView: WKWebView, didFinish _: WKNavigation?) {
        reconcileAddress()
        engine?.report(id, .navigationFinished(WTNavigationFinished()))
        engine?.icons.read(webView, id: id)
    }

    func webView(_: WKWebView, didFailProvisionalNavigation _: WKNavigation?, withError error: any Error) {
        provisional = false
        // "Frame load interrupted" after a refusal: the load was redirected to the address
        // that was refused, and ends with it.
        let interrupted = (error as NSError).domain == "WebKitErrorDomain" && (error as NSError).code == 102
        failed(error, refused: refusedWhileProvisional && interrupted, ownLoad: true)
        refusedWhileProvisional = false
    }

    func webView(_: WKWebView, didFail _: WKNavigation?, withError error: any Error) {
        failed(error)
    }

    func webViewWebContentProcessDidTerminate(_: WKWebView) {
        provisional = false
        engine?.report(id, .rendererGone(WTRendererGone()))
    }

    /// `ownLoad`: the page's own load, which never committed. Only then can the certificate it
    /// failed for be one a person is asked about (026).
    private func failed(_ error: any Error, refused: Bool = false, ownLoad: Bool = false) {
        let error = error as NSError
        let url = error.userInfo[NSURLErrorFailingURLErrorKey] as? URL
        var failed = WTNavigationFailed()
        failed.code = WebKitEngine.code(for: error)
        failed.url = url?.absoluteString ?? ""
        failed.refused = refused
        failed.certificateHeld = ownLoad && holdsCertificate(refusedWith: failed.code, at: url)
        engine?.report(id, .navigationFailed(failed))
    }

    // MARK: WKUIDelegate

    /// A page asked for a new window: a link with a target, or `window.open`. The engine makes
    /// the web view and reports it; WebKit loads the address in it. Its size and place, when
    /// the page asked for any, are not followed: every window a page opens is a tab.
    func webView(
        _: WKWebView,
        createWebViewWith configuration: WKWebViewConfiguration,
        for action: WKNavigationAction,
        windowFeatures _: WKWindowFeatures
    ) -> WKWebView? {
        engine?.newWindow(askedBy: self, configuration: configuration, url: action.request.url)
    }

    /// The page asked for its own window to be closed (`window.close()`). Whether it may is
    /// the core's answer: it closes a tab a page opened, and no other.
    func webViewDidClose(_: WKWebView) {
        engine?.report(id, .closeRequested(WTCloseRequested()))
    }
}
