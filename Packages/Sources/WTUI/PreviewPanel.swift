// A Preview over a Site (100): the page a link pressed in the Site opened, in a panel over the
// Site, which is dimmed behind it and takes no press but the one that closes the Preview (D8).
// The panel says the page's title and its address (once it has committed, as the core says
// it), how far it has come while it loads, as the window's line does, and has a way to keep it
// as a tab and a way to close it. The toolbar's Back, Forward, Reload and Stop are the
// Preview's while it is shown. What the core says of the Preview is the panel's to draw: it
// keeps nothing of its own.
import SwiftUI
import WTContract
import WTDesign
import WTWebKit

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
            VStack(spacing: 0) {
                header
                progress
                // While the page waits for an answer to what it said, which the window's bar
                // asks, it is offered to no assistive technology (016).
                WebViewHost(engine: engine, webViewID: preview.webViewID, made: engine.made.count, pageWaits: model.previewWaits)
            }
            .background(.background)
            .clipShape(RoundedRectangle(cornerRadius: Tokens.Radius.tile))
            .overlay {
                RoundedRectangle(cornerRadius: Tokens.Radius.tile)
                    .strokeBorder(Tokens.Palette.hairline)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
            .shadow(color: .black.opacity(0.2), radius: 16, y: 4)
            .padding(Self.inset)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(Text(Words.previewLabel))
            .accessibilityIdentifier("preview")
        }
    }

    /// The page's title and address, and the panel's two buttons.
    private var header: some View {
        HStack(spacing: Tokens.Space.s) {
            VStack(alignment: .leading, spacing: 2) {
                (preview.title.isEmpty ? Text(Words.tabsUntitled) : Text(verbatim: preview.title))
                    .font(.headline)
                    .lineLimit(1)
                    .accessibilityIdentifier("preview-title")
                Text(verbatim: preview.address.display)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
                    .accessibilityIdentifier("preview-address")
            }
            Spacer(minLength: Tokens.Space.s)
            Button {
                model.keepPreview()
            } label: {
                Text(Words.previewKeep)
            }
            // Neutral, as every button with words is (F14).
            .buttonStyle(.bordered)
            .tint(.primary)
            .accessibilityIdentifier("preview-keep")
            Button {
                model.closePreview()
            } label: {
                Label { Text(Words.previewClose) } icon: { Image(systemName: "xmark") }
                    .labelStyle(.iconOnly)
                    .frame(minWidth: BrowserWindowView.hitSize, minHeight: BrowserWindowView.hitSize)
                    .contentShape(Rectangle())
            }
            .buttonStyle(.borderless)
            // Esc, as the find bar is closed (100 D4).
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
