// A page full screen (112) in the design catalogue: the notice a Mac shows at the top of the
// screen, in a small window of the app's own over WebKit's. An iPhone's and an iPad's notice
// is WebKit's own, and none of the app's.
import SwiftUI
import WTDesign

#if os(macOS)
    /// The notice at the top of the picture, as at the top of the screen.
    struct CatalogueFullScreenNotice: View {
        var body: some View {
            FullScreenNoticeView(host: "www.example.com")
                .padding(Tokens.Space.xl)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
    }
#endif
