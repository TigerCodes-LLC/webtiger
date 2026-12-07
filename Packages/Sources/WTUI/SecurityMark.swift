// The mark beside an address (029): how its page came. A browser window's field has it, and a
// Quick window's address (101).
import SwiftUI
import WTContract
import WTDesign

/// How a page came (029), beside its address: a padlock, a warning, or, for nothing to vouch
/// for, the field's own glass.
struct SecurityMark: View {
    let security: WTAddressView.Security

    var body: some View {
        switch security {
        case .secure:
            Image(systemName: "lock.fill")
                .foregroundStyle(Tokens.Palette.secure)
                .accessibilityLabel(Text(Words.addressSecure))
                .accessibilityIdentifier("security-secure")
        case .insecure:
            Image(systemName: "exclamationmark.triangle.fill")
                .foregroundStyle(Tokens.Palette.insecure)
                .accessibilityLabel(Text(Words.addressInsecure))
                .accessibilityIdentifier("security-insecure")
        case .unspecified, .local, .UNRECOGNIZED:
            Image(systemName: "magnifyingglass")
                .foregroundStyle(.secondary)
                .accessibilityHidden(true)
        }
    }
}
