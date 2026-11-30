// A list of rules a person added to Guard, fetched for the core (081 §3.2). The core does no
// networking: it asks its shell for an address, and is told what came of it. The adapter
// fetches, as it fetches a page's icon (046), and decides nothing: which lists there are,
// when each is asked for and what its text is taken for are the core's.
//
// The fetch is made as nobody. No cookie is sent and none is kept, there is no login to
// offer, nothing is cached, and no address is said to have referred it. It follows a server
// that sends it on only to an address it might have been asked for: a secure one, or this
// device's. What comes back is handed on as it comes, in parts no longer than a message of
// the contract carries, and the fetch takes no more than the core said it would.
import Foundation
import WTContract
import WTCoreClient

public extension WebKitEngine {
    /// Whether a list is fetched when the core asks for one, and from where. Never, unless
    /// the engine is made otherwise: only the app itself, started for real, fetches anything
    /// from the web that a page did not; a suite's lists are on this device.
    var listFetching: IconFetching {
        get { lists.fetching }
        set { lists.fetching = newValue }
    }
}

/// The fetches of lists the core asked for.
@MainActor
final class Lists {
    var fetching = WebKitEngine.IconFetching.never
    /// Sends the core what came of a fetch: each as it comes, in the order it came.
    private let send: @MainActor (WTFetched) -> Void

    init(send: @escaping @MainActor (WTFetched) -> Void) {
        self.send = send
    }

    /// The core asked for a list. Answered at once: begun, or a code where this engine does
    /// not fetch or the address is none it may ask. What comes of it is sent as it comes.
    func fetch(_ asked: WTFetch) -> WTHostResponse.OneOf_Kind {
        var error = WTError()
        guard fetching != .never else {
            error.code = "fetch.unavailable"
            return .error(error)
        }
        guard let url = URL(string: asked.url), IconFetch.allows(url, fetching) else {
            error.code = "fetch.not_allowed"
            return .error(error)
        }
        let (send, reach) = (send, fetching)
        Task {
            await ListFetch.run(asked, at: url, reach: reach) { what in
                var fetched = WTFetched()
                fetched.fetchID = asked.fetchID
                fetched.what = what
                await MainActor.run { send(fetched) }
            }
        }
        return .ack(WTAck())
    }
}

/// The fetch of a list, as nobody.
enum ListFetch {
    /// The longest part of a body that is handed on at once: well within what a message of
    /// the contract carries.
    static let partBytes = 512 * 1024
    /// How long a server is waited for to say anything more.
    static let seconds: TimeInterval = 60
    /// How long a whole fetch may take.
    static let wholeSeconds: TimeInterval = 240
    /// What the fetch says it is.
    static let agent = "WebTiger"

    /// Fetches, and says what came of it, in order: the parts of the body and then its end;
    /// or that what is there has not changed; or the code it failed by. Whatever happens it
    /// says one of the three, once, last.
    static func run(
        _ asked: WTFetch,
        at url: URL,
        reach: WebKitEngine.IconFetching,
        partBytes: Int = partBytes,
        says: @escaping @Sendable (WTFetched.OneOf_What) async -> Void
    ) async {
        // An address that may not be asked is asked nothing, whoever calls.
        guard IconFetch.allows(url, reach) else { return await says(.failed("fetch.not_secure")) }
        // A session of its own for each fetch, which keeps nothing and is given nothing to
        // send: it ends with the fetch. No cookie is sent, and none is taken: said to the
        // request, and to the session, which has nowhere to keep one.
        var request = URLRequest(url: url)
        request.httpShouldHandleCookies = false
        request.setValue("text/plain, */*;q=0.5", forHTTPHeaderField: "Accept")
        // It says whose fetch it is, and nothing of the device: what the system would say by
        // itself names the system's build (081 D10).
        request.setValue(agent, forHTTPHeaderField: "User-Agent")
        // Only what has changed since the answer the core names is asked for.
        if !asked.etag.isEmpty {
            request.setValue(asked.etag, forHTTPHeaderField: "If-None-Match")
        }
        if !asked.lastModified.isEmpty {
            request.setValue(asked.lastModified, forHTTPHeaderField: "If-Modified-Since")
        }
        let configuration = URLSessionConfiguration.ephemeral
        configuration.httpCookieStorage = nil
        configuration.httpShouldSetCookies = false
        configuration.httpCookieAcceptPolicy = .never
        configuration.urlCredentialStorage = nil
        configuration.urlCache = nil
        configuration.requestCachePolicy = .reloadIgnoringLocalCacheData
        configuration.timeoutIntervalForRequest = seconds
        configuration.timeoutIntervalForResource = wholeSeconds
        let nobody = Nobody(reach: reach)
        let session = URLSession(configuration: configuration, delegate: nobody, delegateQueue: nil)
        defer { session.invalidateAndCancel() }
        let most = Int(clamping: asked.mostBytes)
        do {
            let (bytes, response) = try await session.bytes(for: request)
            guard let answer = response as? HTTPURLResponse else { return await says(.failed("fetch.unreachable")) }
            if answer.statusCode == 304 {
                return await says(.notChanged(true))
            }
            guard (200 ..< 300).contains(answer.statusCode) else {
                // A server that sent the fetch on to where it does not go is not followed:
                // what is there is its saying so.
                return await says(.failed(nobody.wasSentWhereItDoesNotGo ? "fetch.not_secure" : "fetch.status"))
            }
            var part = Data()
            var taken = 0
            for try await byte in bytes {
                taken += 1
                if taken > most {
                    return await says(.failed("fetch.too_long"))
                }
                part.append(byte)
                if part.count >= partBytes {
                    await says(.part(part))
                    part = Data()
                }
            }
            if !part.isEmpty {
                await says(.part(part))
            }
            var end = WTFetchedEnd()
            end.etag = answer.value(forHTTPHeaderField: "ETag") ?? ""
            end.lastModified = answer.value(forHTTPHeaderField: "Last-Modified") ?? ""
            await says(.end(end))
        } catch {
            await says(.failed("fetch.unreachable"))
        }
    }

    /// What the fetch's session is told to do where a server asks something of it.
    private final class Nobody: NSObject, URLSessionTaskDelegate, @unchecked Sendable {
        private let reach: WebKitEngine.IconFetching
        private let lock = NSLock()
        private var refused = false

        init(reach: WebKitEngine.IconFetching) {
            self.reach = reach
        }

        /// Whether a server sent the fetch on to an address that is not asked.
        var wasSentWhereItDoesNotGo: Bool {
            lock.withLock { refused }
        }

        /// A server sends the fetch on: followed only to an address that may be asked.
        /// Otherwise the fetch ends there.
        func urlSession(
            _: URLSession,
            task _: URLSessionTask,
            willPerformHTTPRedirection _: HTTPURLResponse,
            newRequest request: URLRequest
        ) async -> URLRequest? {
            guard let url = request.url, IconFetch.allows(url, reach) else {
                lock.withLock { refused = true }
                return nil
            }
            return request
        }

        /// A server's certificate is the system's to judge, as for any request. A server that
        /// asks who is there is told nothing, and the fetch ends: nobody is there.
        func urlSession(
            _: URLSession,
            task _: URLSessionTask,
            didReceive challenge: URLAuthenticationChallenge
        ) async -> (URLSession.AuthChallengeDisposition, URLCredential?) {
            challenge.protectionSpace.authenticationMethod == NSURLAuthenticationMethodServerTrust
                ? (.performDefaultHandling, nil) : (.cancelAuthenticationChallenge, nil)
        }
    }
}
