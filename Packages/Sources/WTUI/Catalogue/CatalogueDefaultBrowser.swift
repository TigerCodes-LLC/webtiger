// The first run's question of the default browser (109) in the design catalogue: on a Mac, the
// only one of Apple's systems whose shell asks it, as its sheet shows it.
import SwiftUI

#if os(macOS)
    /// The question at the top of the picture, as at the top of its sheet.
    struct CatalogueDefaultBrowserQuestion: View {
        var body: some View {
            DefaultBrowserQuestionView(make: {}, notNow: {})
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
    }
#endif
