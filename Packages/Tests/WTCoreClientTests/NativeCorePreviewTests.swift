// The fast path's question of a Preview (100), through the C ABI of a real core, as WebKit's
// adapter asks it: the navigation as the adapter says it (a press, a link), the page's address
// and the web view's. Which navigations go to a Preview, or back out of one, is the core's own
// suite's; this is the Swift client's half: that what it sends says what was asked.
#if WEBTIGER_CORE
    import WTContract
    import WTCoreClient
    import XCTest

    @MainActor
    final class NativeCorePreviewTests: XCTestCase {
        /// A host that answers every request as a shell whose engine did it, and keeps them.
        @MainActor
        private final class Host: HostServices {
            private(set) var requests: [WTHostRequest.OneOf_Kind] = []

            func answer(_ request: WTHostRequest.OneOf_Kind) async -> WTHostResponse.OneOf_Kind {
                requests.append(request)
                return .ack(WTAck())
            }

            /// The web views the core has asked for, in order.
            var made: [UInt64] {
                requests.compactMap {
                    if case let .webViewCreate(create) = $0 {
                        create.webViewID
                    } else {
                        nil
                    }
                }
            }
        }

        private func fakeConfig() -> WTCoreConfig {
            var config = WTCoreConfig()
            config.platform = .macos
            config.locale = "en-GB"
            config.testMode = .fake
            var engine = WTEngineInfo()
            engine.kind = .webkit
            engine.version = "test"
            config.engines = [engine]
            return config
        }

        func testTheQuestionIsAskedOfTheNavigationAsTheAdapterSaysIt() async throws {
            let host = Host()
            let core = try NativeCore.start(config: fakeConfig(), host: host)
            defer { core.stop() }
            let inbox = "https://mail.example.com/inbox"
            let order = "https://shop.example.net/order"

            // A tab at a page of mail.example.com, kept as a Site.
            guard case let .windowOpened(opened) = try await core.request(.openWindow(WTOpenWindow())) else {
                return XCTFail("expected WindowOpened")
            }
            var submit = WTSubmitAddress()
            submit.tabID = opened.tabID
            submit.text = inbox
            try await core.perform(.submitAddress(submit))
            let site = try XCTUnwrap(host.made.first, "a web view for the tab")
            var committed = WTEngineEvent()
            committed.webViewID = site
            committed.navigationCommitted.url = inbox
            core.report(committed)
            var keep = WTKeepTab()
            keep.tabID = opened.tabID
            try await core.perform(.keepTab(keep))

            func asked(_ url: String, in page: String = inbox, of webView: UInt64? = nil, press: Bool, link: Bool) -> PreviewVerdict {
                core.preview(for: url, inPage: page, webViewID: webView ?? site, userGesture: press, link: link)
            }
            // A link pressed to another site goes to a Preview. A form sent by a press, a
            // script's navigation, and a link within the site do not.
            XCTAssertEqual(asked(order, press: true, link: true), PreviewVerdict.open)
            XCTAssertEqual(asked(order, press: true, link: false), PreviewVerdict.none, "a form")
            XCTAssertEqual(asked(order, press: false, link: false), PreviewVerdict.none, "a script")
            XCTAssertEqual(asked("https://mail.example.com/sent", press: true, link: true), PreviewVerdict.none, "within the site")

            // The Preview, once the press is reported: its page sent back to the Site's site goes
            // back, with no press and no link (a server's doing); sent elsewhere, it does not.
            var pressed = WTEngineEvent()
            pressed.webViewID = site
            pressed.previewRequested.url = order
            pressed.previewRequested.from = "https://mail.example.com"
            core.report(pressed)
            for _ in 0 ..< 2000 {
                if host.made.count > 1 {
                    break
                }
                try await Task.sleep(for: .milliseconds(5))
            }
            let preview = try XCTUnwrap(host.made.dropFirst().first, "a web view for the Preview")
            let back = "https://mail.example.com/signed-in"
            XCTAssertEqual(asked(back, in: order, of: preview, press: false, link: false), PreviewVerdict.back)
            XCTAssertEqual(asked("https://news.example.org/", in: order, of: preview, press: true, link: true), PreviewVerdict.none)

            // A stopped core has nothing to say: the page goes where it is sent.
            core.stop()
            XCTAssertEqual(asked(order, press: true, link: true), PreviewVerdict.none)
        }
    }
#endif
