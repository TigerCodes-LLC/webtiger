// The field of the page of your rules (079), as the system has it: plain text in letters of
// one width, holding the rules, and told to correct, substitute and complete nothing. A rule
// is not prose: a quotation mark made curly, or two hyphens made a dash, is another rule.
//
// On the Mac the app's own test types such a line and reads it back as it was typed. On the
// iPhone simulator what is typed by a test is not substituted whatever the field says, so that
// test shows nothing there: what the field is told is read here, on both.
import SwiftUI
@testable import WTUI
import XCTest

@MainActor
final class GuardRulesFieldTests: XCTestCase {
    #if canImport(AppKit)
        private typealias PlatformView = NSView
        private typealias Field = NSTextView
    #else
        private typealias PlatformView = UIView
        private typealias Field = UITextView
    #endif

    /// The first text view in a view, however deep.
    private func field(in view: PlatformView) -> Field? {
        if let found = view as? Field {
            return found
        }
        for inner in view.subviews {
            if let found = field(in: inner) {
                return found
            }
        }
        return nil
    }

    /// The page with saved rules, drawn, and its field.
    private func drawn() async throws -> Field {
        let stage = Snapshot.Stage(CatalogueRulesPage(state: .saved), size: CGSize(width: 390, height: 720), dark: false)
        _ = await stage.settledPicture()
        return try XCTUnwrap(field(in: stage.rootView), "the page has the system's text view for its rules")
    }

    func testTheFieldHoldsTheRulesAsPlainTextInLettersOfOneWidth() async throws {
        let field = try await drawn()
        let rules = CatalogueRules.saved.model().saved
        XCTAssertFalse(rules.isEmpty)
        #if canImport(AppKit)
            XCTAssertEqual(field.string, rules)
            XCTAssertFalse(field.isRichText, "plain text")
            XCTAssertTrue(field.isEditable)
            XCTAssertEqual(field.font?.isFixedPitch, true, "letters of one width")
            XCTAssertEqual(field.accessibilityIdentifier(), "rules-text")
            XCTAssertEqual(field.accessibilityLabel(), "Rules")
        #else
            XCTAssertEqual(field.text, rules)
            XCTAssertTrue(field.isEditable)
            let traits = field.font?.fontDescriptor.symbolicTraits ?? []
            XCTAssertTrue(traits.contains(.traitMonoSpace), "letters of one width")
            XCTAssertTrue(field.adjustsFontForContentSizeCategory, "as large as the person reads")
            XCTAssertEqual(field.accessibilityIdentifier, "rules-text")
            XCTAssertEqual(field.accessibilityLabel, "Rules")
        #endif
    }

    func testTheFieldIsToldToCorrectSubstituteAndCompleteNothing() async throws {
        let field = try await drawn()
        #if canImport(AppKit)
            XCTAssertFalse(field.isAutomaticQuoteSubstitutionEnabled, "a quotation mark stays as it was typed")
            XCTAssertFalse(field.isAutomaticDashSubstitutionEnabled, "two hyphens stay two hyphens")
            XCTAssertFalse(field.isAutomaticTextReplacementEnabled)
            XCTAssertFalse(field.isAutomaticSpellingCorrectionEnabled)
            XCTAssertFalse(field.isAutomaticTextCompletionEnabled)
            XCTAssertFalse(field.isAutomaticLinkDetectionEnabled)
            XCTAssertFalse(field.isAutomaticDataDetectionEnabled)
            XCTAssertFalse(field.isContinuousSpellCheckingEnabled)
            XCTAssertFalse(field.isGrammarCheckingEnabled)
        #else
            XCTAssertEqual(field.smartQuotesType, .no, "a quotation mark stays as it was typed")
            XCTAssertEqual(field.smartDashesType, .no, "two hyphens stay two hyphens")
            XCTAssertEqual(field.smartInsertDeleteType, .no)
            XCTAssertEqual(field.autocorrectionType, .no)
            XCTAssertEqual(field.autocapitalizationType, UITextAutocapitalizationType.none)
            XCTAssertEqual(field.spellCheckingType, .no)
            XCTAssertEqual(field.inlinePredictionType, .no)
        #endif
    }
}
