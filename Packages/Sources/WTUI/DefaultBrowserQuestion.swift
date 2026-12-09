// The default browser (109), the window's part: the first run's question, over the window once
// where searches go is answered, where the core says to ask; and the command, where it says to
// offer it. Make Default tells the core, and once it has said yes has the session ask the system
// its way; Not Now, and the question closed any other way, tell the core and ask the system
// nothing (D3). Only a Mac's shell says that it may ask: an iPhone's and an iPad's say that the
// system lets WebTiger neither be the default nor ask (§3.7), and the core asks nothing there.
import SwiftUI
import WTContract
import WTDesign

public extension BrowserModel {
    /// The first run's question is over the window (109 §3.3): where the core says to ask, and
    /// only once where searches go is no longer asked, as the first run's questions come one at
    /// a time.
    var asksDefaultBrowser: Bool {
        defaultBrowser?.ask == true && !hasAnsweredDefaultBrowser && !asksWhereSearchesGo
    }

    /// Whether "Make WebTiger the Default Browser" can be chosen (109 §3.4): where the core says
    /// to offer it.
    var offersDefaultBrowser: Bool {
        defaultBrowser?.offer == true
    }

    /// Make Default (109 §3.2), from the question or the command: the core is told, and once it
    /// has said yes the system is asked, its way. A refusal asks nothing. The question goes at
    /// once, and is not shown again while the core takes the answer down.
    func makeDefaultBrowser() {
        hasAnsweredDefaultBrowser = true
        let answer = session.core.send(.makeDefaultBrowser(WTMakeDefaultBrowser()))
        let session = session
        Task {
            guard case .ack = try? await answer.value else { return }
            await session.askToBeDefaultBrowser()
        }
    }

    /// Not Now (109 §3.2), and the question closed any other way (D3): answered, and the system
    /// is asked nothing. Only while the question is before the person: a question that went
    /// because it was answered is not answered again as it goes.
    func declineDefaultBrowser() {
        guard asksDefaultBrowser else { return }
        hasAnsweredDefaultBrowser = true
        _ = session.core.send(.declineDefaultBrowser(WTDeclineDefaultBrowser()))
    }
}

/// The question as a sheet over the window (109 §3.3), after the one of where searches go.
/// Swiped away, or closed with Escape, it is Not Now (D3).
struct DefaultBrowserSheet: ViewModifier {
    let model: BrowserModel

    func body(content: Content) -> some View {
        content.sheet(isPresented: Binding(get: { model.asksDefaultBrowser }, set: { shown in
            if !shown {
                model.declineDefaultBrowser()
            }
        })) {
            DefaultBrowserQuestionView(make: { model.makeDefaultBrowser() }, notNow: { model.declineDefaultBrowser() })
        }
    }
}

/// The first run's question of the default browser (109 §3.3): a heading, what it means, and
/// the two buttons. Escape is Not Now. Make Default is the one marked, and Return does nothing
/// here: the system's browser is left as it is unless the person presses it (D3).
struct DefaultBrowserQuestionView: View {
    let make: () -> Void
    let notNow: () -> Void

    var body: some View {
        #if os(macOS)
            // A Mac's sheet is as tall as what it holds.
            question
                .frame(width: 480)
        #else
            ScrollView {
                question
            }
        #endif
    }

    private var question: some View {
        VStack(alignment: .leading, spacing: Tokens.Space.s) {
            Text(Words.defaultBrowserQuestionTitle)
                .font(.title2.weight(.semibold))
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityAddTraits(.isHeader)
                .accessibilityIdentifier("default-browser-question")
            // In the colour of the heading, as the search question's is: a quieter grey on a
            // sheet is too faint to read at this size.
            Text(Words.defaultBrowserQuestionDetail)
                .fixedSize(horizontal: false, vertical: true)
            HStack(spacing: Tokens.Space.s) {
                Button(action: make) {
                    Text(Words.defaultBrowserMake)
                        .frame(minHeight: BrowserWindowView.hitSize)
                }
                .buttonStyle(.borderedProminent)
                .accessibilityIdentifier("default-browser-make")
                Button(action: notNow) {
                    Text(Words.defaultBrowserNotNow)
                        .frame(minHeight: BrowserWindowView.hitSize)
                }
                .buttonStyle(.bordered)
                .tint(.primary)
                .keyboardShortcut(.cancelAction)
                .accessibilityIdentifier("default-browser-not-now")
            }
            .padding(.top, Tokens.Space.m)
        }
        .padding(Tokens.Space.l)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
