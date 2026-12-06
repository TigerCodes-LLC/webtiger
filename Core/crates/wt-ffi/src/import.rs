//! The reader of an imported file (085): a portable file's bytes (002 §6),
//! or a file of bookmarks another browser exported (099), as what the app
//! makes Spaces of. Either file is read here and nowhere else in the core's
//! library; what a Space of it becomes is the app's rule.

use wt_app::{
    ImportArchived, ImportFile, ImportIcon, ImportNode, ImportRule, ImportSpace, ImportTab,
};
use wt_import::{Icon, Match, Node, Portable, PortableError, Target, bookmarks};

/// What a file says, or the code it is refused with: no text, not this
/// format, or one written by a later WebTiger. A file of bookmarks is known
/// by its first line; any other is read as a portable file.
pub(crate) fn read(bytes: &[u8]) -> Result<ImportFile, &'static str> {
    let text = std::str::from_utf8(bytes).map_err(|_| PortableError::Malformed.code())?;
    let file = if bookmarks::is_bookmarks_file(text) {
        bookmarks::read(text)
    } else {
        Portable::from_json(text).map_err(PortableError::code)?
    };
    Ok(ImportFile {
        source: file.source.app,
        spaces: file.spaces.into_iter().map(space).collect(),
        link_rules: file
            .link_rules
            .into_iter()
            .map(|rule| ImportRule {
                pattern: rule.pattern,
                is: rule.matching == Match::Equals,
                // Only a rule for a Space names one: one for the Space last
                // used, or for another app's small window, names none.
                space: rule.space.filter(|_| rule.target == Target::Space),
            })
            .collect(),
        tweaks: file.tweaks.len(),
        archive: file
            .archive
            .into_iter()
            .map(|one| ImportArchived {
                title: one.title,
                address: one.address,
                archived_at: one.archived_at,
                space: one.space,
            })
            .collect(),
        notes: file
            .notes
            .into_iter()
            .map(|note| (note.code, note.count))
            .collect(),
    })
}

fn space(space: wt_import::Space) -> ImportSpace {
    ImportSpace {
        name: space.name,
        colour: space.colour,
        icon: match space.icon {
            None => ImportIcon::None,
            Some(Icon::Emoji(emoji)) => ImportIcon::Emoji(emoji),
            Some(Icon::Name(_) | Icon::Symbol(_)) => ImportIcon::Other,
        },
        logins: space.login_set,
        favourites: space.favourites.into_iter().map(node).collect(),
        sites: space.sites.into_iter().map(node).collect(),
        tabs: space
            .tabs
            .into_iter()
            .map(|tab| ImportTab {
                title: tab.title,
                address: tab.address,
                last_active_at: tab.last_active_at,
            })
            .collect(),
    }
}

/// A row of the file's tree. (A file's Groups are no deeper than its reader
/// lets JSON be.)
fn node(node: Node) -> ImportNode {
    match node {
        Node::Group { name, children } => ImportNode::Group {
            name,
            children: children.into_iter().map(self::node).collect(),
        },
        Node::Site { title, address, .. } => ImportNode::Site { title, address },
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a test fails the way its assertions do")]
mod tests {
    use wt_import::{Archived, LinkRule, Portable, Space};

    use super::*;

    #[test]
    fn what_a_file_says_was_put_away_is_handed_over_as_the_file_says_it() {
        // Two Spaces, and three tabs that were put away (086): one that says
        // its Space and its time, one that says the first Space and no time,
        // and one that says neither.
        let mut file = Portable::new("arc");
        for name in ["Work", "Play"] {
            file.spaces.push(Space {
                name: name.to_owned(),
                icon: None,
                colour: None,
                login_set: "a".to_owned(),
                favourites: Vec::new(),
                sites: Vec::new(),
                tabs: Vec::new(),
            });
        }
        let put_away =
            |title: &str, address: &str, at: Option<i64>, space: Option<usize>| Archived {
                title: title.to_owned(),
                address: address.to_owned(),
                archived_at: at,
                space,
            };
        file.archive = vec![
            put_away(
                "Fun",
                "https://fun.example.com/",
                Some(1_722_643_200_000),
                Some(1),
            ),
            put_away("Old", "https://old.example.com/", None, Some(0)),
            put_away("Stray", "https://stray.example.com/", None, None),
        ];
        let read = read(file.to_json().as_bytes()).unwrap();
        assert_eq!(
            read.archive,
            [
                ImportArchived {
                    title: "Fun".to_owned(),
                    address: "https://fun.example.com/".to_owned(),
                    archived_at: Some(1_722_643_200_000),
                    space: Some(1),
                },
                ImportArchived {
                    title: "Old".to_owned(),
                    address: "https://old.example.com/".to_owned(),
                    archived_at: None,
                    space: Some(0),
                },
                ImportArchived {
                    title: "Stray".to_owned(),
                    address: "https://stray.example.com/".to_owned(),
                    archived_at: None,
                    space: None,
                },
            ]
        );
        // A file with none hands none over.
        assert_eq!(
            super::read(Portable::new("arc").to_json().as_bytes())
                .unwrap()
                .archive,
            []
        );
    }

    #[test]
    fn a_files_link_rules_are_handed_over_each_with_the_space_it_names_or_none() {
        let mut file = Portable::new("arc");
        let rule =
            |matching: Match, pattern: &str, target: Target, space: Option<usize>| LinkRule {
                matching,
                pattern: pattern.to_owned(),
                target,
                space,
            };
        file.link_rules = vec![
            rule(Match::Contains, "jira.example.com", Target::Space, Some(1)),
            rule(Match::Equals, "example.org/board", Target::Space, Some(0)),
            // For the Space last used, and for another app's small window:
            // neither names a Space, whatever number is written beside it.
            rule(Match::Contains, "meet", Target::MostRecentSpace, None),
            rule(Match::Equals, "chat", Target::QuickWindow, Some(1)),
            // For a Space, and none is said.
            rule(Match::Contains, "docs", Target::Space, None),
        ];
        let read = read(file.to_json().as_bytes()).unwrap();
        let said: Vec<(&str, bool, Option<usize>)> = read
            .link_rules
            .iter()
            .map(|rule| (rule.pattern.as_str(), rule.is, rule.space))
            .collect();
        assert_eq!(
            said,
            [
                ("jira.example.com", false, Some(1)),
                ("example.org/board", true, Some(0)),
                ("meet", false, None),
                ("chat", true, None),
                ("docs", false, None),
            ]
        );
    }

    #[test]
    fn a_file_of_bookmarks_is_read_as_one_and_says_so() {
        let text = "\u{feff}<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n\
            <DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Bookmarks bar</H3>\n<DL><p>\n\
            <DT><A HREF=\"https://mail.example.com/\">Mail</A>\n</DL><p>\n\
            <DT><A HREF=\"https://news.example.com/\">News</A>\n</DL><p>\n";
        let read = read(text.as_bytes()).unwrap();
        assert_eq!(read.source, "bookmarks");
        assert_eq!(read.spaces.len(), 1);
        let space = &read.spaces[0];
        assert_eq!(space.name, "Bookmarks");
        assert_eq!(space.logins, "bookmarks");
        assert_eq!(
            space.sites,
            [
                ImportNode::Site {
                    title: "Mail".to_owned(),
                    address: "https://mail.example.com/".to_owned(),
                },
                ImportNode::Group {
                    name: "Bookmarks".to_owned(),
                    children: vec![ImportNode::Site {
                        title: "News".to_owned(),
                        address: "https://news.example.com/".to_owned(),
                    }],
                },
            ]
        );
        assert!(read.link_rules.is_empty() && read.archive.is_empty() && read.notes.is_empty());
        assert_eq!(read.tweaks, 0);
    }

    #[test]
    fn a_file_that_is_neither_or_no_text_is_refused_and_a_portable_file_is_read_as_before() {
        assert_eq!(
            read(b"<!DOCTYPE html>\n<DL><DT><A HREF=\"https://a.example.com/\">A</A>").err(),
            Some("portable.malformed")
        );
        assert_eq!(
            read(b"\xff\xfe<!DOCTYPE NETSCAPE-Bookmark-file-1>").err(),
            Some("portable.malformed"),
            "not UTF-8"
        );
        assert_eq!(
            read(Portable::new("arc").to_json().as_bytes())
                .unwrap()
                .source,
            "arc"
        );
    }
}
