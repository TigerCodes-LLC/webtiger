//! The phrases of Apple's App Shortcuts (103): what a person says to Siri,
//! or types in Spotlight, to run one of the apps' intents. App Intents reads
//! them, as the apps are built, from the Swift that declares the shortcuts,
//! and keys them by their own text; so they are written there, and are
//! checked here against the catalogue's (`shortcuts.phrase.…`), which holds
//! every user-visible string.

use crate::catalogue::Catalogue;

/// The keys of the catalogue's phrases begin so.
const PHRASE: &str = "shortcuts.phrase.";
/// The interpolation that names the app in a phrase, and how App Intents keys it.
const APP: (&str, &str) = (".applicationName", "${applicationName}");

/// The catalogue's phrases, in English, as App Intents keys them, sorted.
pub(crate) fn of(catalogue: &Catalogue) -> Vec<String> {
    let mut phrases: Vec<String> = catalogue
        .entries
        .iter()
        .filter(|entry| entry.key.starts_with(PHRASE))
        .map(|entry| entry.english().to_owned())
        .collect();
    phrases.sort();
    phrases
}

/// A piece of a string literal: its text, or what an interpolation has inside it.
enum Piece {
    Text(String),
    Interpolation(String),
}

/// The phrases a Swift file writes, sorted: each string literal that names
/// the app (`\(.applicationName)`), as App Intents keys it, with the app's
/// name as `${applicationName}` and a parameter (`\(\.$space)`) as
/// `${space}`. Comments are passed over. A phrase with anything else in it is
/// refused, since it could not be checked.
pub(crate) fn in_swift(swift: &str) -> Result<Vec<String>, String> {
    let chars: Vec<char> = swift.chars().collect();
    let mut phrases = Vec::new();
    let mut at = 0;
    while let Some(&c) = chars.get(at) {
        let next = chars.get(at + 1).copied();
        match (c, next) {
            // A comment, to the end of its line.
            ('/', Some('/')) => {
                while chars.get(at).is_some_and(|&c| c != '\n') {
                    at += 1;
                }
            }
            // A comment, to its end.
            ('/', Some('*')) => {
                at += 2;
                while chars.get(at).is_some()
                    && !(chars.get(at) == Some(&'*') && chars.get(at + 1) == Some(&'/'))
                {
                    at += 1;
                }
                at += 2;
            }
            // A literal of several lines: no phrase is one.
            ('"', Some('"')) if chars.get(at + 2) == Some(&'"') => {
                at += 3;
                while chars.get(at).is_some()
                    && !(chars.get(at) == Some(&'"')
                        && chars.get(at + 1) == Some(&'"')
                        && chars.get(at + 2) == Some(&'"'))
                {
                    at += 1;
                }
                at += 3;
            }
            ('"', _) => {
                let (pieces, end) = literal(&chars, at + 1)?;
                if let Some(phrase) = phrase(&pieces)? {
                    phrases.push(phrase);
                }
                at = end;
            }
            _ => at += 1,
        }
    }
    phrases.sort();
    Ok(phrases)
}

/// A string literal's pieces, from just after its opening quote, and where
/// it ends: after its closing quote.
fn literal(chars: &[char], start: usize) -> Result<(Vec<Piece>, usize), String> {
    let unended = || "a string literal that does not end on its line".to_owned();
    let mut pieces = Vec::new();
    let mut text = String::new();
    let mut at = start;
    loop {
        match (chars.get(at).copied(), chars.get(at + 1).copied()) {
            (None | Some('\n'), _) => return Err(unended()),
            (Some('"'), _) => {
                if !text.is_empty() {
                    pieces.push(Piece::Text(text));
                }
                return Ok((pieces, at + 1));
            }
            (Some('\\'), Some('(')) => {
                if !text.is_empty() {
                    pieces.push(Piece::Text(std::mem::take(&mut text)));
                }
                // An interpolation, to the parenthesis that closes it.
                let mut depth = 1;
                let mut inside = String::new();
                at += 2;
                loop {
                    match chars.get(at).copied() {
                        None | Some('\n') => return Err(unended()),
                        Some(')') if depth == 1 => break,
                        Some(c) => {
                            depth += usize::from(c == '(');
                            depth -= usize::from(c == ')');
                            inside.push(c);
                        }
                    }
                    at += 1;
                }
                pieces.push(Piece::Interpolation(inside));
                at += 1;
            }
            (Some('\\'), Some(escaped)) => {
                text.push('\\');
                text.push(escaped);
                at += 2;
            }
            (Some(c), _) => {
                text.push(c);
                at += 1;
            }
        }
    }
}

/// A literal as a phrase, where it names the app; nothing where it does not.
fn phrase(pieces: &[Piece]) -> Result<Option<String>, String> {
    let names_the_app = pieces
        .iter()
        .any(|piece| matches!(piece, Piece::Interpolation(inside) if inside.trim() == APP.0));
    if !names_the_app {
        return Ok(None);
    }
    let mut phrase = String::new();
    for piece in pieces {
        match piece {
            Piece::Text(text) if text.contains('\\') => {
                return Err(format!("a phrase with an escape in it: '{text}'"));
            }
            Piece::Text(text) => phrase.push_str(text),
            Piece::Interpolation(inside) => {
                let inside = inside.trim();
                let parameter = inside.strip_prefix("\\.$").filter(|name| {
                    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                });
                match (inside == APP.0, parameter) {
                    (true, _) => phrase.push_str(APP.1),
                    (false, Some(name)) => phrase.push_str(&format!("${{{name}}}")),
                    (false, None) => {
                        return Err(format!(
                            "a phrase with '\\({inside})' in it, which is neither the app's name nor a parameter"
                        ));
                    }
                }
            }
        }
    }
    Ok(Some(phrase))
}

/// Whether the phrases a Swift file writes are the catalogue's, each once.
/// Where the file is not there, the catalogue may have no phrases.
pub(crate) fn check(path: &str, swift: Option<&str>, catalogue: &Catalogue) -> Result<(), String> {
    let wanted = of(catalogue);
    let written = match swift {
        Some(swift) => in_swift(swift).map_err(|problem| format!("{path}: {problem}"))?,
        None if wanted.is_empty() => return Ok(()),
        None => {
            return Err(format!(
                "{path} is not there, and the catalogue has phrases of App Shortcuts"
            ));
        }
    };
    if written == wanted {
        return Ok(());
    }
    let written_only: Vec<&String> = written.iter().filter(|p| !wanted.contains(p)).collect();
    let wanted_only: Vec<&String> = wanted.iter().filter(|p| !written.contains(p)).collect();
    Err(format!(
        "{path}: the App Shortcuts' phrases are not the catalogue's (shortcuts.phrase.…): \
         written there and not in the catalogue {written_only:?}; in the catalogue and not \
         written there {wanted_only:?}; a phrase is written once"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::parse;

    fn catalogue(strings: &str) -> Result<Catalogue, String> {
        parse(&format!(
            r#"{{ "comment": "c", "strings": {{ {strings} }} }}"#
        ))
    }

    const SWIFT: &str = r#"
// "New tab in \(.applicationName)" is said in a comment: not a phrase.
/* Nor "Open \(\.$space) in \(.applicationName)" here. */
struct WebTigerShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: NewTabIntent(),
            phrases: ["New tab in \(.applicationName)"],
            shortTitle: "intents.new_tab",
            systemImageName: "plus.square.on.square"
        )
        AppShortcut(
            intent: OpenSpaceIntent(),
            phrases: [
                "Open \(\.$space) in \( .applicationName )",
                "Open a Space in \(.applicationName)",
            ],
            shortTitle: "intents.space",
            systemImageName: "square.stack"
        )
    }
}
"#;

    #[test]
    fn the_phrases_are_the_literals_that_name_the_app_as_app_intents_keys_them() {
        assert_eq!(
            in_swift(SWIFT),
            Ok(vec![
                "New tab in ${applicationName}".to_owned(),
                "Open ${space} in ${applicationName}".to_owned(),
                "Open a Space in ${applicationName}".to_owned(),
            ])
        );
        assert_eq!(
            in_swift(
                r#"let s = """
            "New tab in \(.applicationName)"
            """"#
            ),
            Ok(vec![])
        );
        assert_eq!(
            in_swift(r#"Text("\(name) and \(other(1, (2)))")"#),
            Ok(vec![])
        );
    }

    #[test]
    fn a_phrase_that_could_not_be_checked_is_refused() {
        let problem = in_swift(r#"["Open \(name) in \(.applicationName)"]"#)
            .err()
            .unwrap_or_default();
        assert!(problem.contains("'\\(name)'"), "{problem}");
        // An interpolation ends at the parenthesis that closes it, not at the first.
        let problem = in_swift(r#"["\((1)) in \(.applicationName)"]"#)
            .err()
            .unwrap_or_default();
        assert!(problem.contains("'\\((1))' in it"), "{problem}");
        let problem = in_swift(r#"["Open \"it\" in \(.applicationName)"]"#)
            .err()
            .unwrap_or_default();
        assert!(problem.contains("an escape"), "{problem}");
        let problem = in_swift("[\"Open it in \\(.applicationName)\n\"]")
            .err()
            .unwrap_or_default();
        assert!(problem.contains("does not end on its line"), "{problem}");
    }

    #[test]
    fn the_code_must_write_the_catalogues_phrases_each_once() {
        let phrases = catalogue(
            r#""shortcuts.phrase.new_tab": { "en": "New tab in ${applicationName}", "note": "n" },
               "shortcuts.phrase.space": { "en": "Open ${space} in ${applicationName}", "note": "n" },
               "shortcuts.phrase.a_space": { "en": "Open a Space in ${applicationName}", "note": "n" },
               "tabs.new": { "en": "New Tab", "note": "n" }"#,
        )
        .unwrap_or_else(|_| Catalogue { entries: vec![] });
        assert_eq!(of(&phrases).len(), 3);
        assert_eq!(check("S.swift", Some(SWIFT), &phrases), Ok(()));

        // One worded differently in the code.
        let changed = SWIFT.replace("New tab in", "A new tab in");
        let problem = check("S.swift", Some(&changed), &phrases)
            .err()
            .unwrap_or_default();
        assert!(
            problem.starts_with("S.swift: the App Shortcuts' phrases are not the catalogue's"),
            "{problem}"
        );
        assert!(
            problem.contains(
                r#"written there and not in the catalogue ["A new tab in ${applicationName}"]"#
            ),
            "{problem}"
        );
        assert!(
            problem.contains(
                r#"in the catalogue and not written there ["New tab in ${applicationName}"]"#
            ),
            "{problem}"
        );

        // One written twice.
        let twice = SWIFT.replace(
            r#"phrases: ["New tab in \(.applicationName)"]"#,
            r#"phrases: ["New tab in \(.applicationName)", "New tab in \(.applicationName)"]"#,
        );
        assert!(check("S.swift", Some(&twice), &phrases).is_err());

        // No file: only a catalogue with no phrases is content with that.
        let problem = check("S.swift", None, &phrases).err().unwrap_or_default();
        assert_eq!(
            problem,
            "S.swift is not there, and the catalogue has phrases of App Shortcuts"
        );
        let none = catalogue(r#""tabs.new": { "en": "New Tab", "note": "n" }"#)
            .unwrap_or_else(|_| Catalogue { entries: vec![] });
        assert_eq!(check("S.swift", None, &none), Ok(()));
    }
}
