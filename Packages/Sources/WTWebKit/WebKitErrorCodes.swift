// The contract's codes for what WebKit and the URL loading system say went wrong: a load's
// failure, a download's. The error's own words never leave the shell.
public import Foundation

public extension WebKitEngine {
    /// An engine error as one of the contract's codes. The error's own text never leaves the shell.
    nonisolated static func code(for error: NSError) -> String {
        if error.domain == "WebKitErrorDomain" {
            // 102: "Frame load interrupted", which is how a refused or replaced load ends.
            return error.code == 102 ? "net.cancelled" : "net.failed"
        }
        guard error.domain == NSURLErrorDomain else { return "net.failed" }
        switch error.code {
        case NSURLErrorCancelled: return "net.cancelled"
        case NSURLErrorNotConnectedToInternet, NSURLErrorDataNotAllowed, NSURLErrorInternationalRoamingOff: return "net.offline"
        case NSURLErrorCannotFindHost, NSURLErrorDNSLookupFailed: return "net.dns"
        case NSURLErrorCannotConnectToHost, NSURLErrorNetworkConnectionLost: return "net.connect"
        case NSURLErrorTimedOut: return "net.timeout"
        // A certificate that is not trusted says why (021), where WebKit says. One that is
        // another site's it calls untrusted, like one that signs itself.
        case NSURLErrorServerCertificateUntrusted, NSURLErrorServerCertificateHasUnknownRoot: return "net.tls.untrusted"
        case NSURLErrorServerCertificateHasBadDate, NSURLErrorServerCertificateNotYetValid: return "net.tls.date"
        case NSURLErrorSecureConnectionFailed, NSURLErrorClientCertificateRejected, NSURLErrorClientCertificateRequired,
             NSURLErrorAppTransportSecurityRequiresSecureConnection:
            return "net.tls"
        default: return "net.failed"
        }
    }
}
