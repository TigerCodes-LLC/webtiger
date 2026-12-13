// The notice of a page full screen on a Mac (112 §3.5). WebKit shows the page in a Space of
// its own and draws nothing over it, so the shell says whose page it is and how to leave, for
// three seconds, at the top of the screen, in a small window of its own over WebKit's. An
// iPhone's and an iPad's WebKit draws a notice of its own.
#if os(macOS)
    import AppKit
    import SwiftUI
    import WTContract
    import WTDesign

    /// What the notice says: the site of the page that is full screen, and how to leave.
    struct FullScreenNoticeView: View {
        /// The host of the page, which has committed, as the core says it.
        let host: String
        @Environment(\.locale) private var locale

        var body: some View {
            VStack(spacing: Tokens.Space.xs) {
                Text(verbatim: Words.fullScreenNotice.filled(host, locale: locale))
                    .font(.headline)
                Text(Words.fullScreenLeaveEscape)
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }
            .multilineTextAlignment(.center)
            .padding(.horizontal, Tokens.Space.xl)
            .padding(.vertical, Tokens.Space.m)
            .background {
                // The ground has the shadow, and the words none.
                RoundedRectangle(cornerRadius: Tokens.Radius.tile)
                    .fill(.background)
                    .shadow(color: .black.opacity(0.25), radius: Tokens.Space.s, y: 2)
                    .overlay(RoundedRectangle(cornerRadius: Tokens.Radius.tile).strokeBorder(Tokens.Palette.hairline))
            }
            .accessibilityElement(children: .combine)
            .accessibilityIdentifier("full-screen-notice")
        }
    }

    /// What becomes of the notice as a window's snapshot changes (112): shown with the site of
    /// a page that has gone full screen, or of another that has since; put away when none is.
    enum FullScreenNoticeChange: Equatable {
        case show(host: String)
        case hide
        case unchanged

        init(from before: WTFullScreenView?, to now: WTFullScreenView?) {
            guard let now else {
                self = before == nil ? .unchanged : .hide
                return
            }
            self = before?.tabID == now.tabID && before?.host == now.host ? .unchanged : .show(host: now.host)
        }
    }

    /// The small window of the app's own the notice is shown in: over every window, WebKit's
    /// full screen among them, on whichever Space is shown, at the top of the screen; it takes
    /// neither the keyboard nor a press, which stay the page's.
    @MainActor
    final class FullScreenNotice {
        /// How long it is shown.
        static let shownFor: Duration = .seconds(3)
        private var panel: NSPanel?
        private var hiding: Task<Void, Never>?

        func show(_ host: String, on screen: NSScreen?) {
            let panel = panel ?? Self.made()
            self.panel = panel
            // Room round the notice for its shadow, which the panel's edge would cut.
            let content = NSHostingView(rootView: FullScreenNoticeView(host: host).padding(Tokens.Space.l))
            panel.contentView = content
            let size = content.fittingSize
            if let frame = (screen ?? NSScreen.main)?.frame {
                // In the middle, a little below the top, where the menu bar is when it shows.
                let origin = NSPoint(x: frame.midX - size.width / 2, y: frame.maxY - size.height - Tokens.Space.xl)
                panel.setFrame(NSRect(origin: origin, size: size), display: true)
            }
            panel.orderFrontRegardless()
            hiding?.cancel()
            hiding = Task { [weak self] in
                try? await Task.sleep(for: Self.shownFor)
                guard !Task.isCancelled else { return }
                self?.hide()
            }
        }

        func hide() {
            hiding?.cancel()
            hiding = nil
            panel?.orderOut(nil)
        }

        private static func made() -> NSPanel {
            let panel = NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: true)
            panel.isFloatingPanel = true
            panel.level = .statusBar
            panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
            panel.hidesOnDeactivate = false
            panel.ignoresMouseEvents = true
            panel.isOpaque = false
            panel.backgroundColor = .clear
            panel.hasShadow = false
            panel.isReleasedWhenClosed = false
            return panel
        }
    }

    /// Shows a window's notice as a page of it goes full screen, on the screen the window is
    /// on, and puts it away as the page leaves.
    struct FullScreenNotices: ViewModifier {
        let model: BrowserModel
        @State private var host = HostWindow()
        @State private var notice = FullScreenNotice()

        func body(content: Content) -> some View {
            content
                .background { WindowReader { host.window = $0 } }
                .onChange(of: model.fullScreen) { before, now in
                    switch FullScreenNoticeChange(from: before, to: now) {
                    case let .show(site): notice.show(site, on: host.window?.screen)
                    case .hide: notice.hide()
                    case .unchanged: break
                    }
                }
                .onDisappear { notice.hide() }
        }
    }
#endif
