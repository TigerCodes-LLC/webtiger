// A Quick window (101), on a Mac: one page under a bar, apart from the Spaces. The bar has Back,
// Forward, and Reload or Stop; the page's title and, under it, its address as words, with the
// padlock or the warning where there is one; and "Open in" the Space, which moves the page into
// it as a tab. What the page asks is asked under the bar, as in a browser window. The window is
// the core's: its tab, where it goes and when it is closed are the core's to say.
#if os(macOS)
    public import SwiftUI
    import WTContract
    import WTDesign

    public struct QuickWindowView: View {
        @State private var model: BrowserModel
        /// This drawing of the window: the commands it makes are told apart from another's by it.
        @State private var drawing = WindowDrawing()
        private let session: BrowserSession
        @FocusState private var findFocused: Bool
        @Environment(\.dismiss) private var dismiss
        /// The way words run: the menus say left and right as the window is drawn.
        @Environment(\.layoutDirection) private var direction

        /// Draws the Quick window the core opened as `windowID`.
        public init(session: BrowserSession, windowID: UInt64) {
            self.session = session
            let model = BrowserModel(session: session)
            model.drawsQuickWindow = windowID
            _model = State(initialValue: model)
        }

        public var body: some View {
            VStack(spacing: 0) {
                bar
                // What the page asks the person (014): under the bar, as in a browser window.
                if let asked = model.prompt {
                    PromptBar(prompt: asked) { model.answerPrompt(allow: $0, text: $1, silence: $2, secret: $3) }
                        .id(asked.promptID)
                }
                if model.isFinding {
                    FindBar(model: model, focused: $findFocused)
                }
                if model.isZooming {
                    ZoomBar(model: model)
                }
                progress
                Pages(model: model, engine: session.engine)
            }
            .navigationTitle(title)
            .focusedSceneValue(\.quickWindowCommands, commands)
            .task { await model.open() }
            // What its page opened in a window of its own (101): each a Quick window too.
            .modifier(OpensQuickWindows(model: model))
            // A page of it full screen: whose it is, and how to leave (112).
            .modifier(FullScreenNotices(model: model))
            // Moved into its Space, or ended by the core otherwise: the window goes.
            .onChange(of: model.isClosedByTheCore) { _, closed in
                if closed {
                    dismiss()
                }
            }
            .onDisappear { model.close() }
        }

        /// What the Quick window offers by menu (101): its model, and its find bar with the
        /// keyboard in it.
        private var commands: QuickWindowCommands {
            var commands = QuickWindowCommands(model: model, drawing: drawing) {
                model.openFind()
                findFocused = true
            }
            // What the menus show of the window, as it is now (034 D5).
            commands.state = MenuState(of: model, rightToLeft: direction == .rightToLeft)
            return commands
        }

        /// The page's title, or, before it has one, its host; the app's name before either.
        private var title: String {
            if !model.tab.title.isEmpty {
                return model.tab.title
            }
            if !model.tab.address.host.isEmpty {
                return model.tab.address.host
            }
            return Words.appName.string()
        }

        private var bar: some View {
            HStack(spacing: Tokens.Space.s) {
                ToolbarButton(
                    title: Words.toolbarBack,
                    symbol: "chevron.backward",
                    identifier: "quick-back",
                    enabled: model.pageShown.canGoBack
                ) {
                    model.perform(.back)
                }
                ToolbarButton(
                    title: Words.toolbarForward,
                    symbol: "chevron.forward",
                    identifier: "quick-forward",
                    enabled: model.pageShown.canGoForward
                ) {
                    model.perform(.forward)
                }
                if model.pageShownIsLoading {
                    ToolbarButton(title: Words.toolbarStop, symbol: "xmark", identifier: "quick-stop", enabled: true) {
                        model.perform(.stop)
                    }
                } else {
                    ToolbarButton(
                        title: Words.toolbarReload,
                        symbol: "arrow.clockwise",
                        identifier: "quick-reload",
                        enabled: model.hasPage
                    ) {
                        model.perform(.reload)
                    }
                }
                words
                    .frame(maxWidth: .infinity, alignment: .leading)
                openIn
            }
            .padding(.horizontal, Tokens.Space.m)
            .padding(.vertical, Tokens.Space.xs)
            .frame(minHeight: Tokens.Size.toolbarHeight)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Text(Words.quickLabel))
        }

        /// The page's title, and under it its address, as the address field would show it: words,
        /// not a field (D6). The mark says how the page came where there is something to say.
        private var words: some View {
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .font(.headline)
                    .lineLimit(1)
                    .accessibilityIdentifier("quick-title")
                HStack(spacing: Tokens.Space.xs) {
                    if model.tab.address.security == .secure || model.tab.address.security == .insecure {
                        SecurityMark(security: model.tab.address.security)
                            .imageScale(.small)
                    }
                    Text(verbatim: model.tab.address.display)
                        .lineLimit(1)
                        .truncationMode(.middle)
                        .foregroundStyle(.secondary)
                        .accessibilityIdentifier("quick-address")
                }
            }
        }

        /// "Open in" the Space, with its colour's mark: the page goes into it as a tab (⌘O).
        private var openIn: some View {
            Button {
                model.moveIntoItsSpace()
            } label: {
                HStack(spacing: Tokens.Space.xs) {
                    if Tokens.SpaceColour.paint(model.spaceColour) != nil {
                        SpaceMark(colour: model.spaceColour)
                    }
                    Text(verbatim: model.openInWords)
                        .lineLimit(1)
                }
                .frame(minHeight: BrowserWindowView.hitSize)
            }
            // Neutral, as every button with words is (F14).
            .buttonStyle(.bordered)
            .tint(.primary)
            .disabled(!model.canMoveIntoItsSpace)
            .accessibilityIdentifier("quick-open-in")
        }

        private var progress: some View {
            GeometryReader { geometry in
                Rectangle()
                    .fill(Tokens.Palette.accent)
                    .frame(width: geometry.size.width * (model.isLoading ? max(model.tab.progress, 0.05) : 0))
                    .animation(.easeOut(duration: 0.2), value: model.tab.progress)
            }
            .frame(height: Tokens.Size.progressHeight)
            .background(Tokens.Palette.hairline)
            .accessibilityHidden(true)
        }
    }
#endif
