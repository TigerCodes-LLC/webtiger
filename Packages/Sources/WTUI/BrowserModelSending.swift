// How a window's model asks the core for what a person does in it.
import WTContract

extension BrowserModel {
    func send(_ request: WTRequest.OneOf_Kind) {
        // Sent here and now, so what was done first reaches the core first. The answer is not
        // waited for: a refusal shows in the next snapshot (a failed load) or changes nothing
        // (a command for a tab with no page), and there is nothing more to tell the user here.
        _ = session.core.send(request)
    }
}
