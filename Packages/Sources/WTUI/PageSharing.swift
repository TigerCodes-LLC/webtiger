// How a page is shared with another app (106): by the system's own way, shown over the page; or,
// in fake mode and in every session a test makes, on a clipboard of the app's own, where a link
// fake mode copies goes too (018), so that no test puts a screen of the system's up or starts
// another app. What is shared, and of which page, is the core's word; this is only how.
public import Foundation
#if os(macOS)
    import AppKit
#else
    import LinkPresentation
    import UIKit
#endif
import WebKit

/// A way of sharing a page: its address, its title, and the web view that shows it, over which
/// the system's sharing is shown.
public struct PageSharing: Sendable {
    let share: @MainActor @Sendable (URL, String, WKWebView?) -> Void

    /// The system's sharing: on a Mac its picker of the ways to share, and on an iPhone or an
    /// iPad its share sheet, over the page. Nothing where the page is in no window.
    public static let system = PageSharing { url, title, page in
        SystemSharing.show(url, titled: title, over: page)
    }

    /// The address alone, on the app's own clipboard: fake mode's way, which shows nothing of
    /// the system's.
    public static let ownOfTheApp = PageSharing { url, _, _ in
        LinkClipboard.ownOfTheApp.copy(url)
    }
}

/// The system's sharing, over a page: at the top of the page, under the window's bar, where
/// the address field is.
@MainActor
enum SystemSharing {
    #if os(macOS)
        /// The picker's delegate while the picker is up, which the picker does not hold.
        private static var subject: Subject?

        static func show(_ url: URL, titled title: String, over page: WKWebView?) {
            guard let page, page.window != nil else { return }
            // The title stands at the head of the picker, with the address.
            let item = NSPreviewRepresentingActivityItem(item: url as NSURL, title: title, image: nil, icon: nil)
            let picker = NSSharingServicePicker(items: [item])
            let subject = Subject(title: title)
            Self.subject = subject
            picker.delegate = subject
            let bounds = page.bounds
            let top = page.isFlipped ? bounds.minY : bounds.maxY - 1
            picker.show(
                relativeTo: NSRect(x: bounds.midX, y: top, width: 1, height: 1),
                of: page,
                preferredEdge: page.isFlipped ? .maxY : .minY
            )
        }

        /// Gives the way the person chose the page's title, as its subject: a mail's. AppKit does
        /// not say on which thread it tells a picker's delegate, and it has told a delegate of
        /// its printing on one of its own (105): the subject is given where it is told, before
        /// the way chosen is performed, and only letting the delegate go waits for the main actor.
        private final class Subject: NSObject, NSSharingServicePickerDelegate, Sendable {
            let title: String

            init(title: String) {
                self.title = title
            }

            func sharingServicePicker(_: NSSharingServicePicker, didChoose service: NSSharingService?) {
                service?.subject = title
                Task { @MainActor in
                    if SystemSharing.subject === self {
                        SystemSharing.subject = nil
                    }
                }
            }
        }
    #else
        static func show(_ url: URL, titled title: String, over page: WKWebView?) {
            guard let page, var top = page.window?.rootViewController else { return }
            while let presented = top.presentedViewController {
                top = presented
            }
            let sheet = UIActivityViewController(activityItems: [PageItem(url: url, title: title)], applicationActivities: nil)
            // On an iPad, a popover from the top of the page, under the address field.
            if let popover = sheet.popoverPresentationController {
                popover.sourceView = page
                popover.sourceRect = CGRect(x: page.bounds.midX, y: page.bounds.minY, width: 1, height: 1)
                popover.permittedArrowDirections = .up
            }
            top.present(sheet, animated: true)
        }

        /// The page as the share sheet has it: its address, which is what is shared, and its
        /// title, at the sheet's head and as a mail's subject.
        private final class PageItem: NSObject, UIActivityItemSource {
            let url: URL
            let title: String

            init(url: URL, title: String) {
                self.url = url
                self.title = title
            }

            func activityViewControllerPlaceholderItem(_: UIActivityViewController) -> Any {
                url
            }

            func activityViewController(_: UIActivityViewController, itemForActivityType _: UIActivity.ActivityType?) -> Any? {
                url
            }

            func activityViewController(_: UIActivityViewController, subjectForActivityType _: UIActivity.ActivityType?) -> String {
                title
            }

            func activityViewControllerLinkMetadata(_: UIActivityViewController) -> LPLinkMetadata? {
                let metadata = LPLinkMetadata()
                metadata.originalURL = url
                metadata.url = url
                metadata.title = title
                return metadata
            }
        }
    #endif
}
