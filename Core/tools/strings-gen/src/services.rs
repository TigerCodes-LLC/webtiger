//! The titles of the Mac's services (108): what another app's Services menu
//! offers WebTiger for. The system reads them from the app's `Info.plist`,
//! which `project.yml` writes; so they are written there, and are checked
//! here against the catalogue's (`services.…`), which holds every
//! user-visible string.

use crate::catalogue::{Catalogue, Platform, SOURCE};

/// The keys of the catalogue's titles of services begin so.
const SERVICE: &str = "services.";

/// The catalogue's titles, in English as Apple's systems show them, sorted.
pub(crate) fn of(catalogue: &Catalogue) -> Vec<String> {
    let mut titles: Vec<String> = catalogue
        .entries
        .iter()
        .filter(|entry| entry.key.starts_with(SERVICE))
        .map(|entry| {
            entry
                .text(Platform::Apple, SOURCE)
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    titles.sort();
    titles
}

/// The titles a `project.yml` writes, sorted: the `default:` on the line
/// after each `NSMenuItem:`, as it is written there.
pub(crate) fn in_project(yaml: &str) -> Vec<String> {
    let mut titles = Vec::new();
    let mut lines = yaml.lines().map(str::trim);
    while let Some(line) = lines.next() {
        if line.trim_start_matches("- ") != "NSMenuItem:" {
            continue;
        }
        if let Some(title) = lines.next().and_then(|next| next.strip_prefix("default:")) {
            titles.push(title.trim().to_owned());
        }
    }
    titles.sort();
    titles
}

/// Whether the services' titles in `project.yml` are the catalogue's, each
/// written once.
pub(crate) fn check(path: &str, yaml: Option<&str>, catalogue: &Catalogue) -> Result<(), String> {
    let wanted = of(catalogue);
    let written = match yaml {
        Some(yaml) => in_project(yaml),
        None if wanted.is_empty() => return Ok(()),
        None => {
            return Err(format!(
                "{path} is not there, and the catalogue has titles of services"
            ));
        }
    };
    if written == wanted {
        return Ok(());
    }
    let written_only: Vec<&String> = written.iter().filter(|t| !wanted.contains(t)).collect();
    let wanted_only: Vec<&String> = wanted.iter().filter(|t| !written.contains(t)).collect();
    Err(format!(
        "{path}: the services' titles are not the catalogue's (services.…): written there \
         and not in the catalogue {written_only:?}; in the catalogue and not written there \
         {wanted_only:?}; a title is written once"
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

    const YAML: &str = r#"
targets:
  WebTiger-macOS:
    info:
      properties:
        CFBundleDisplayName: WebTiger
        # NSMenuItem: in a comment is not a service.
        NSServices:
          - NSMessage: searchWords
            NSMenuItem:
              default: Search With WebTiger
          - NSMenuItem:
              default: Open in WebTiger
            NSMessage: openShared
"#;

    #[test]
    fn the_titles_are_the_defaults_under_each_menu_item_in_order() {
        assert_eq!(
            in_project(YAML),
            ["Open in WebTiger", "Search With WebTiger"]
        );
        assert_eq!(in_project("name: WebTiger\n"), Vec::<String>::new());
        // The catalogue's, in the order of their titles, not of their keys.
        let two = catalogue(
            r#""services.a": { "en": "Search With WebTiger", "note": "n" },
               "services.b": { "en": "Open in WebTiger", "note": "n" },
               "share.page": { "en": "Share", "note": "n" }"#,
        )
        .unwrap_or_else(|_| Catalogue { entries: vec![] });
        assert_eq!(of(&two), ["Open in WebTiger", "Search With WebTiger"]);
    }

    #[test]
    fn titles_that_are_not_the_catalogues_are_refused() {
        let both = catalogue(
            r#""services.open_shared": { "en": "Open in WebTiger", "note": "n" },
               "services.search_words": { "en": "Search with WebTiger", "apple": { "en": "Search With WebTiger" }, "note": "n" },
               "tabs.new": { "en": "New Tab", "note": "n" }"#,
        )
        .unwrap_or_else(|_| Catalogue { entries: vec![] });
        // Apple's own wording is the one the Mac's menu has.
        assert_eq!(check("project.yml", Some(YAML), &both), Ok(()));

        let one = catalogue(r#""services.open_shared": { "en": "Open in WebTiger", "note": "n" }"#)
            .unwrap_or_else(|_| Catalogue { entries: vec![] });
        let problem = check("project.yml", Some(YAML), &one)
            .err()
            .unwrap_or_default();
        assert!(
            problem.contains(r#"written there and not in the catalogue ["Search With WebTiger"]"#),
            "{problem}"
        );

        let twice =
            format!("{YAML}          - NSMenuItem:\n              default: Open in WebTiger\n");
        assert!(check("project.yml", Some(&twice), &both).is_err());
        assert_eq!(
            check("project.yml", None, &both),
            Err("project.yml is not there, and the catalogue has titles of services".to_owned())
        );
        let none = catalogue(r#""tabs.new": { "en": "New Tab", "note": "n" }"#)
            .unwrap_or_else(|_| Catalogue { entries: vec![] });
        assert_eq!(check("project.yml", None, &none), Ok(()));
    }
}
