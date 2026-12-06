// A Preview over a Site (100): the page a link pressed in the Site opened. Where the window is
// wide (a Mac's; an iPad's, but for its narrow ones), it is a panel over the Site, which is
// dimmed behind it and takes no press but the one that closes the Preview (D8). On a phone,
// and in an iPad's narrow window, it is a sheet over the window, which a swipe down closes as
// its button does (D7); the sheet covers the window's bar for what a page asks, and so asks
// what the Preview's page asks itself (D9). Each says the page's title and its address (once
// it has committed, as the core says it), how far it has come while it loads, as the window's
// line does, and has a way to keep it as a tab and a way to close it. The toolbar's Back,
// Forward, Reload and Stop are the Preview's while it is shown. What the core says of the
// Preview is the panel's to draw: it keeps nothing of its own.
import SwiftUI
import WTContract
import WTDesign
import WTWebKit

/// A Preview over the window's page: a panel where the window is wide, a sheet where it is not.
struct PreviewOver: ViewModifier {
    let model: BrowserModel
    let engine: WebKitEngine

    func body(content: Content) -> some View {
        content
            .overlay {
                if !model.previewIsASheet, let preview = model.preview {
                    PreviewPanel(model: model, engine: engine, preview: preview)
                }
            }
            .sheet(isPresented: Binding(get: { model.previewIsASheet }, set: { shown in
                // Swiped away. A Preview kept, or closed by the core, has gone already, and one
                // the window has grown wide enough for is a panel now: nothing is asked of either.
                if !shown, !model.hasRoomForSidebar {
                    model.closePreview()
                }
            })) {
                if let preview = model.preview {
                    PreviewPage(preview: preview, engine: engine, pageWaits: model.previewWaits, asks: asks) {
                        model.keepPreview()
                    } close: {
                        model.closePreview()
                    }
                    .presentationDragIndicator(.visible)
                    .accessibilityElement(children: .contain)
                    .accessibilityLabel(Text(Words.previewLabel))
                    .accessibilityIdentifier("preview")
                }
            }
    }

    /// What the Preview's page asks, in the sheet: the window's own bar is under it.
    @ViewBuilder private var asks: some View {
        if let asked = model.prompt {
            PromptBar(prompt: asked) { model.answerPrompt(allow: $0, text: $1, silence: $2, secret: $3) }
                .id(asked.promptID)
        }
    }
}

/// The panel over the Site, where the window is wide.
struct PreviewPanel: View {
    let model: BrowserModel
    let engine: WebKitEngine
    let preview: WTTabView

    /// How far the panel stands in from the edges of the place for pages, in points.
    static let inset: CGFloat = 32

    var body: some View {
        ZStack {
            // The Site behind, dimmed: a press on it closes the Preview, and does nothing else.
            Rectangle()
                .fill(Color.black.opacity(0.25))
                .contentShape(Rectangle())
                .onTapGesture { model.closePreview() }
                .accessibilityElement()
                .accessibilityLabel(Text(Words.previewClose))
                .accessibilityAddTraits(.isButton)
                .accessibilityAction { model.closePreview() }
                .accessibilityIdentifier("preview-behind")
            PreviewPage(preview: preview, engine: engine, pageWaits: model.previewWaits, asks: EmptyView()) {
                model.keepPreview()
            } close: {
                model.closePreview()
            }
            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
            // The panel's ground, and its shadow: the shadow is the ground's, and falls from
            // nothing drawn over it (a shadow under every word blurs what the words are said to
            // be drawn in, to the iPad's audit).
            .background {
                RoundedRectangle(cornerRadius: Tokens.Radius.tile)
                    .fill(.background)
                    .shadow(color: .black.opacity(0.2), radius: 16, y: 4)
            }
            .overlay {
                RoundedRectangle(cornerRadius: Tokens.Radius.tile)
                    .strokeBorder(Tokens.Palette.hairline)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
            .padding(Self.inset)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Text(Words.previewLabel))
            .accessibilityIdentifier("preview")
        }
    }
}

/// A Preview's page and what is said of it: its title and address, how far it has come, and the
/// ways to keep it and to close it. The panel draws it over the Site; on a phone it is the sheet,
/// which says under its header what the page asks.
struct PreviewPage<Asks: View>: View {
    let preview: WTTabView
    let engine: WebKitEngine
    /// The page waits for an answer to what it said (016).
    let pageWaits: Bool
    let asks: Asks
    let keep: () -> Void
    let close: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            asks
            progress
            // While the page waits for an answer to what it said, which the window's bar asks
            // (on a phone, the sheet's), it is offered to no assistive technology (016).
            WebViewHost(engine: engine, webViewID: preview.webViewID, made: engine.made.count, pageWaits: pageWaits)
        }
    }

    /// The page's title and address, and the two buttons.
    private var header: some View {
        HStack(spacing: Tokens.Space.s) {
            // Whole, on as many lines as they take, as the bar for what a page says writes who
            // says it: a line cut short would hide the end of a title or of an address at the
            // larger text sizes.
            VStack(alignment: .leading, spacing: 2) {
                (preview.title.isEmpty ? Text(Words.tabsUntitled) : Text(verbatim: preview.title))
                    .font(.headline)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("preview-title")
                // In the primary colour, smaller than the title: words a person must be able to
                // read (F14).
                Text(verbatim: preview.address.display)
                    .font(.caption)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("preview-address")
            }
            Spacer(minLength: Tokens.Space.s)
            Button(action: keep) {
                Text(Words.previewKeep)
            }
            // Neutral, as every button with words is (F14).
            .buttonStyle(.bordered)
            .tint(.primary)
            .accessibilityIdentifier("preview-keep")
            Button(action: close) {
                Label { Text(Words.previewClose) } icon: { Image(systemName: "xmark") }
                    .labelStyle(.iconOnly)
                    .frame(minWidth: BrowserWindowView.hitSize, minHeight: BrowserWindowView.hitSize)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.borderless)
            // Esc, as the find bar is closed (100 D4): on a Mac, and on an iPad with a keyboard.
            .keyboardShortcut(.cancelAction)
            .accessibilityIdentifier("preview-close")
        }
        .padding(.horizontal, Tokens.Space.m)
        .frame(minHeight: Tokens.Size.toolbarHeight)
    }

    /// The line under the header: how far the page has come while it loads, as the window's.
    private var progress: some View {
        GeometryReader { geometry in
            Rectangle()
                .fill(Tokens.Palette.accent)
                .frame(width: geometry.size.width * (preview.loadState == .loading ? max(preview.progress, 0.05) : 0))
                .animation(.easeOut(duration: 0.2), value: preview.progress)
        }
        .frame(height: Tokens.Size.progressHeight)
        .background(Tokens.Palette.hairline)
        .accessibilityHidden(true)
    }
}
