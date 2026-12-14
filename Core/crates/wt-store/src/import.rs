//! What an imported file's Spaces are written as (085 §3): each Space with
//! its login set, its Groups, its row, and what its Archive is to list
//! (086); and the link rules that name them (087 §3.7): all of it together
//! or none.
//!
//! What a Space of a file becomes (its name, which rows it has, in what
//! order) is the core's rule: the store keeps what it is given.

use rusqlite::params;
use wt_core::{LoginSetId, SpaceId, Timestamp, Uuid};

use crate::archive::MAX_ARCHIVED;
use crate::session::remember_site_key;
use crate::space_gone::next_space_id;
use crate::{SavedGroup, SavedTab, Space, Store, StoreError};

/// Whose logins a Space of an imported file has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportedLogins {
    /// Its own: a new login set, by this id.
    Own(Uuid),
    /// Those of an earlier Space of the same file, by its place among the
    /// file's Spaces, from nought.
    SameAs(usize),
}

/// A tab an imported file says was put away (086), as a Space's Archive
/// lists one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedArchived {
    pub url: String,
    pub title: String,
    /// When it was put away, in milliseconds.
    pub tidied_at: i64,
}

/// A link rule of an imported file (087 §3.7), for one of the Spaces that
/// are made with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedRule {
    /// What it looks for.
    pub pattern: String,
    /// How: true when the address is to be the text, false when it is to
    /// have it in it.
    pub is: bool,
    /// The Space it names, by its place among the Spaces that are made,
    /// from nought.
    pub space: usize,
}

/// A Space to be made of an imported file: what a Space is made with, its
/// Groups and its row as a session keeps them, and what its Archive lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedSpace {
    pub name: String,
    /// The core's name for a colour, or empty for none.
    pub colour: String,
    /// An emoji of the core's list, or empty for none.
    pub icon: String,
    pub logins: ImportedLogins,
    pub groups: Vec<SavedGroup>,
    pub tabs: Vec<SavedTab>,
    /// What its Archive lists, the oldest first: the last is the newest,
    /// and the first the Archive shows. Of more than an Archive keeps, the
    /// last [`MAX_ARCHIVED`] are kept.
    pub archive: Vec<ImportedArchived>,
}

impl Store {
    /// Makes the Spaces of an imported file, after the ones there are, in
    /// their order, each with its Groups and its row; and the file's link
    /// rules for them, after the rules there are, in their order: all of
    /// it, or none. The Spaces as they were made.
    ///
    /// # Errors
    /// `Query` when the database refuses; when a Space is to share the
    /// logins of one that is not before it in `spaces`; and when a rule
    /// names a Space that is not among them, or is there already. `Corrupt`
    /// when a row is not what the schema says. Nothing is then made.
    pub fn import_spaces(
        &mut self,
        spaces: &[ImportedSpace],
        rules: &[ImportedRule],
        now: Timestamp,
    ) -> Result<Vec<Space>, StoreError> {
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| StoreError::Query)?;
        let mut made: Vec<Space> = Vec::with_capacity(spaces.len());
        for imported in spaces {
            let login_set = match imported.logins {
                ImportedLogins::Own(new) => {
                    transaction
                        .execute(
                            "INSERT INTO login_set (id, created_at) VALUES (?1, ?2)",
                            params![new.as_bytes().as_slice(), now.unix_millis()],
                        )
                        .map_err(|_| StoreError::Query)?;
                    LoginSetId(new)
                }
                ImportedLogins::SameAs(place) => {
                    made.get(place).ok_or(StoreError::Query)?.login_set
                }
            };
            // Its number is one no Space has had (088).
            let id = next_space_id(&transaction).map_err(|_| StoreError::Query)?;
            transaction
                .execute(
                    "INSERT INTO space (id, name, position, login_set_id, created_at, colour, icon) \
                     VALUES (?1, ?2, (SELECT COALESCE(MAX(position), -1) + 1 FROM space), ?3, ?4, ?5, ?6)",
                    params![
                        id,
                        imported.name,
                        login_set.0.as_bytes().as_slice(),
                        now.unix_millis(),
                        imported.colour,
                        imported.icon
                    ],
                )
                .map_err(|_| StoreError::Query)?;
            {
                let mut group = transaction
                    .prepare_cached(
                        "INSERT INTO node (window, space_id, position, kind, name, colour, shut) \
                         VALUES (1, ?1, ?2, 'group', ?3, ?4, ?5)",
                    )
                    .map_err(|_| StoreError::Query)?;
                for (position, one) in imported.groups.iter().enumerate() {
                    let position = i64::try_from(position).map_err(|_| StoreError::Query)?;
                    group
                        .execute(params![id, position, one.name, one.colour, one.shut])
                        .map_err(|_| StoreError::Query)?;
                }
                let mut tab = transaction
                    .prepare_cached(
                        "INSERT INTO tab (window, space_id, position, url, title, front, site_home, site_name, site_group, favourite, shown_at, state_id, split, split_place, site_key) \
                         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                    )
                    .map_err(|_| StoreError::Query)?;
                for (position, one) in imported.tabs.iter().enumerate() {
                    let position = i64::try_from(position).map_err(|_| StoreError::Query)?;
                    tab.execute(params![
                        id,
                        position,
                        one.url,
                        one.title,
                        one.front,
                        one.home,
                        one.name,
                        one.group,
                        one.favourite,
                        one.shown_at,
                        one.state,
                        one.split,
                        one.split_place,
                        one.site_key
                    ])
                    .map_err(|_| StoreError::Query)?;
                }
                // Its Sites' keys are the core's, given as it planned the
                // import (113): none is given again.
                if let Some(largest) = imported
                    .tabs
                    .iter()
                    .map(|one| one.site_key)
                    .max()
                    .filter(|key| *key > 0)
                {
                    remember_site_key(&transaction, largest).map_err(|_| StoreError::Query)?;
                }
                // What its Archive lists (086): the newest an Archive keeps,
                // the oldest of them first.
                let mut archived = transaction
                    .prepare_cached(
                        "INSERT INTO archive (space_id, url, title, tidied_at) VALUES (?1, ?2, ?3, ?4)",
                    )
                    .map_err(|_| StoreError::Query)?;
                let over = imported.archive.len().saturating_sub(MAX_ARCHIVED);
                for one in imported.archive.iter().skip(over) {
                    archived
                        .execute(params![id, one.url, one.title, one.tidied_at])
                        .map_err(|_| StoreError::Query)?;
                }
            }
            made.push(Space {
                id: SpaceId(u64::try_from(id).map_err(|_| StoreError::Corrupt)?),
                name: imported.name.clone(),
                login_set,
                colour: imported.colour.clone(),
                icon: imported.icon.clone(),
            });
        }
        // The file's rules, each for the Space made of the one it names.
        {
            let mut rule = transaction
                .prepare_cached(
                    "INSERT INTO link_rule (pattern, how, space_id) VALUES (?1, ?2, ?3)",
                )
                .map_err(|_| StoreError::Query)?;
            for one in rules {
                let space = made.get(one.space).ok_or(StoreError::Query)?.id;
                let space = i64::try_from(space.get()).map_err(|_| StoreError::Query)?;
                rule.execute(params![one.pattern, if one.is { 2 } else { 1 }, space])
                    .map_err(|_| StoreError::Query)?;
            }
        }
        transaction.commit().map_err(|_| StoreError::Query)?;
        Ok(made)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a test fails the way its assertions do")]
mod tests {
    use wt_core::{Timestamp, Uuid};

    use super::*;
    use crate::Logins;

    fn site(address: &str, name: &str, group: u32, favourite: bool) -> SavedTab {
        SavedTab {
            url: address.to_owned(),
            title: name.to_owned(),
            front: false,
            home: address.to_owned(),
            name: name.to_owned(),
            group,
            favourite,
            shown_at: 0,
            state: 0,
            split: 0,
            split_place: 0,
            split_share: 0,
            site_key: 0,
        }
    }

    fn imported(name: &str, logins: ImportedLogins, tabs: Vec<SavedTab>) -> ImportedSpace {
        ImportedSpace {
            name: name.to_owned(),
            colour: "blue".to_owned(),
            icon: String::new(),
            logins,
            groups: vec![SavedGroup {
                name: "Clients".to_owned(),
                colour: String::new(),
                shut: true,
            }],
            tabs,
            archive: Vec::new(),
        }
    }

    fn put_away(address: &str, title: &str, at: i64) -> ImportedArchived {
        ImportedArchived {
            url: address.to_owned(),
            title: title.to_owned(),
            tidied_at: at,
        }
    }

    #[test]
    fn an_imported_sites_key_is_kept_with_it_and_none_is_given_again() {
        let mut store = Store::open_in_memory().unwrap();
        let mut mail = site("https://mail.example.com/", "Mail", 0, false);
        mail.site_key = 12;
        let mut board = site("https://board.example.com/", "Board", 0, false);
        board.site_key = 11;
        let made = store
            .import_spaces(
                &[imported(
                    "Work",
                    ImportedLogins::Own(Uuid::from_bytes([1; 16])),
                    vec![board.clone(), mail.clone()],
                )],
                &[],
                Timestamp(1_000),
            )
            .unwrap();

        assert_eq!(store.saved_tabs(1, made[0].id).unwrap(), [board, mail]);
        assert_eq!(store.last_site_key().unwrap(), 12);
        // Gone with its Space, 12 is had still (088).
        store.delete_space(made[0].id, &[]).unwrap();
        assert_eq!(store.last_site_key().unwrap(), 12);
    }

    #[test]
    fn a_files_archived_tabs_are_in_their_own_spaces_archives_the_last_given_first() {
        let mut store = Store::open_in_memory().unwrap();
        let before = store.spaces().unwrap();
        let mut work = imported(
            "Work",
            ImportedLogins::Own(Uuid::from_bytes([1; 16])),
            Vec::new(),
        );
        work.archive = vec![
            put_away("https://old.example.com/", "Old", 100),
            put_away("https://mid.example.com/", "", 200),
            put_away("https://new.example.com/", "New", 300),
        ];
        let mut play = imported(
            "Play",
            ImportedLogins::Own(Uuid::from_bytes([2; 16])),
            Vec::new(),
        );
        play.archive = vec![put_away("https://game.example.com/", "Game", 50)];
        let made = store
            .import_spaces(&[work, play], &[], Timestamp(1_000))
            .unwrap();
        // Each Space's own, the last given at the top, with its time.
        let (listed, more) = store.archived(made[0].id, 0, 10).unwrap();
        assert!(!more);
        assert_eq!(
            listed
                .iter()
                .map(|one| (one.url.as_str(), one.title.as_str(), one.tidied_at))
                .collect::<Vec<_>>(),
            [
                ("https://new.example.com/", "New", 300),
                ("https://mid.example.com/", "", 200),
                ("https://old.example.com/", "Old", 100),
            ]
        );
        let (listed, _) = store.archived(made[1].id, 0, 10).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].url, "https://game.example.com/");
        // What was there has nothing of it.
        for space in &before {
            assert_eq!(store.archived(space.id, 0, 10).unwrap().0, []);
        }
        // One of them is brought back, and a tab tidied there afterwards is
        // above them: an Archive that was imported is an Archive.
        let taken = store.take_archived(made[0].id, listed_id(&store, made[0].id, 1));
        assert_eq!(taken.unwrap().unwrap().url, "https://mid.example.com/");
        store
            .archive(made[0].id, "https://later.example.com/", "Later", 400)
            .unwrap();
        let (listed, _) = store.archived(made[0].id, 0, 10).unwrap();
        assert_eq!(
            listed
                .iter()
                .map(|one| one.title.as_str())
                .collect::<Vec<_>>(),
            ["Later", "New", "Old"]
        );
    }

    fn rule(pattern: &str, is: bool, space: usize) -> ImportedRule {
        ImportedRule {
            pattern: pattern.to_owned(),
            is,
            space,
        }
    }

    #[test]
    fn a_files_rules_are_written_with_its_spaces_after_the_rules_there_are_in_their_order() {
        let mut store = Store::open_in_memory().unwrap();
        let home = store.spaces().unwrap();
        assert_eq!(home, []);
        let mine = store
            .default_space(Uuid::from_bytes([7; 16]), Timestamp(1))
            .unwrap();
        let there = store
            .add_link_rule("meet", false, mine.id)
            .unwrap()
            .unwrap();
        let made = store
            .import_spaces(
                &[
                    imported(
                        "Work",
                        ImportedLogins::Own(Uuid::from_bytes([1; 16])),
                        Vec::new(),
                    ),
                    imported(
                        "Play",
                        ImportedLogins::Own(Uuid::from_bytes([2; 16])),
                        Vec::new(),
                    ),
                ],
                // In the file's order, whichever Space each is for.
                &[
                    rule("games.example.com", false, 1),
                    rule("example.com/board", true, 0),
                    rule("meet", false, 0),
                ],
                Timestamp(1_000),
            )
            .unwrap();
        let rules = store.link_rules().unwrap();
        assert_eq!(
            rules
                .iter()
                .map(|rule| (rule.pattern.as_str(), rule.is, rule.space))
                .collect::<Vec<_>>(),
            [
                ("meet", false, mine.id),
                ("games.example.com", false, made[1].id),
                ("example.com/board", true, made[0].id),
                ("meet", false, made[0].id),
            ]
        );
        assert_eq!(rules[0].id, there);
        assert!(rules.windows(2).all(|pair| pair[0].id < pair[1].id));
    }

    /// The number of the entry at a place of a Space's Archive, from the top.
    fn listed_id(store: &Store, space: SpaceId, place: usize) -> i64 {
        store.archived(space, 0, 10).unwrap().0[place].id
    }

    #[test]
    fn of_more_than_an_archive_keeps_the_last_given_are_kept() {
        let mut store = Store::open_in_memory().unwrap();
        let mut work = imported(
            "Work",
            ImportedLogins::Own(Uuid::from_bytes([1; 16])),
            Vec::new(),
        );
        work.archive = (0..MAX_ARCHIVED + 2)
            .map(|at| {
                put_away(
                    &format!("https://example.com/{at}"),
                    "",
                    i64::try_from(at).unwrap(),
                )
            })
            .collect();
        let made = store.import_spaces(&[work], &[], Timestamp(1_000)).unwrap();
        let mut kept = Vec::new();
        let mut before = 0;
        loop {
            let (page, more) = store.archived(made[0].id, before, 400).unwrap();
            before = page.last().map_or(0, |one| one.id);
            kept.extend(page);
            if !more {
                break;
            }
        }
        assert_eq!(kept.len(), MAX_ARCHIVED);
        assert_eq!(
            kept.first().unwrap().url,
            format!("https://example.com/{}", MAX_ARCHIVED + 1)
        );
        assert_eq!(kept.last().unwrap().url, "https://example.com/2");
    }

    #[test]
    fn a_files_spaces_are_made_after_the_ones_there_are_each_with_its_groups_and_its_row() {
        let mut store = Store::open_in_memory().unwrap();
        let before = store.spaces().unwrap();
        let (one, two) = (Uuid::from_bytes([1; 16]), Uuid::from_bytes([2; 16]));
        let made = store
            .import_spaces(
                &[
                    imported(
                        "Work",
                        ImportedLogins::Own(one),
                        vec![
                            site("https://mail.example.com/", "Mail", 0, true),
                            site("https://wiki.example.com/", "Wiki", 1, false),
                        ],
                    ),
                    imported("Play", ImportedLogins::Own(two), Vec::new()),
                    imported("Side", ImportedLogins::SameAs(0), Vec::new()),
                ],
                &[],
                Timestamp(1_000),
            )
            .unwrap();
        // After the ones there were, in the file's order, each as it was given.
        let spaces = store.spaces().unwrap();
        assert_eq!(spaces.len(), before.len() + 3);
        assert_eq!(&spaces[..before.len()], &before[..]);
        assert_eq!(&spaces[before.len()..], &made[..]);
        assert_eq!(
            made.iter()
                .map(|space| space.name.as_str())
                .collect::<Vec<_>>(),
            ["Work", "Play", "Side"]
        );
        assert!(made.iter().all(|space| space.colour == "blue"));
        // Logins: each its own, but the one that shares the first's.
        assert_eq!(made[0].login_set.0, one);
        assert_eq!(made[1].login_set.0, two);
        assert_eq!(made[2].login_set, made[0].login_set);
        assert!(
            before
                .iter()
                .all(|space| space.login_set != made[0].login_set)
        );
        // Each Space's row and Groups are its own, as a session keeps them.
        let row = store.saved_tabs(1, made[0].id).unwrap();
        assert_eq!(
            row,
            [
                site("https://mail.example.com/", "Mail", 0, true),
                site("https://wiki.example.com/", "Wiki", 1, false),
            ]
        );
        assert_eq!(store.saved_tabs(1, made[1].id).unwrap(), []);
        for space in &made {
            let groups = store.saved_groups(1, space.id).unwrap();
            assert_eq!(groups.len(), 1);
            assert!(groups[0].shut && groups[0].name == "Clients");
        }
        // What was there keeps what it had.
        for space in &before {
            assert_eq!(store.saved_tabs(1, space.id).unwrap(), []);
        }
        // A Space made the usual way afterwards is after them.
        let later = store
            .create_space(
                "Later",
                Logins::Own(Uuid::from_bytes([3; 16])),
                "",
                "",
                Timestamp(2_000),
            )
            .unwrap()
            .unwrap();
        assert_eq!(store.spaces().unwrap().last(), Some(&later));
    }

    #[test]
    fn a_file_that_cannot_be_written_whole_leaves_nothing() {
        let mut store = Store::open_in_memory().unwrap();
        let before = store.spaces().unwrap();
        // The second Space is to share the logins of one that is not before
        // it: nothing of the file is made, the first Space included, and
        // nothing of its Archive.
        let mut first = imported(
            "Work",
            ImportedLogins::Own(Uuid::from_bytes([1; 16])),
            vec![site("https://mail.example.com/", "Mail", 0, true)],
        );
        first.archive = vec![put_away("https://old.example.com/", "Old", 100)];
        let refused = store.import_spaces(
            &[
                first,
                imported("Side", ImportedLogins::SameAs(1), Vec::new()),
            ],
            &[rule("tracker.example.com", false, 0)],
            Timestamp(1_000),
        );
        assert_eq!(refused, Err(StoreError::Query));
        assert_eq!(store.spaces().unwrap(), before);
        assert_eq!(store.link_rules().unwrap(), []);
        // (The next Space made has the number the first of them would have
        // had: nothing was left under it.)
        let next = store
            .create_space(
                "Next",
                Logins::Own(Uuid::from_bytes([9; 16])),
                "",
                "",
                Timestamp(1_500),
            )
            .unwrap()
            .unwrap();
        assert_eq!(store.archived(next.id, 0, 10).unwrap().0, []);
        assert_eq!(store.saved_tabs(1, next.id).unwrap(), []);
        let before = store.spaces().unwrap();
        // Two Spaces that would have the same new login set: the second is
        // refused by the database, and the first is not kept.
        let same = Uuid::from_bytes([4; 16]);
        let refused = store.import_spaces(
            &[
                imported("One", ImportedLogins::Own(same), Vec::new()),
                imported("Two", ImportedLogins::Own(same), Vec::new()),
            ],
            &[],
            Timestamp(1_000),
        );
        assert_eq!(refused, Err(StoreError::Query));
        assert_eq!(store.spaces().unwrap(), before);
        // A rule for a Space that is not among those made, and the same rule
        // twice: each is refused, and neither the Spaces nor any rule is kept.
        for rules in [
            vec![rule("meet", false, 0), rule("tracker", true, 1)],
            vec![rule("meet", false, 0), rule("meet", false, 0)],
        ] {
            let refused = store.import_spaces(
                &[imported(
                    "Lone",
                    ImportedLogins::Own(Uuid::from_bytes([5; 16])),
                    Vec::new(),
                )],
                &rules,
                Timestamp(1_000),
            );
            assert_eq!(refused, Err(StoreError::Query));
            assert_eq!(store.spaces().unwrap(), before);
            assert_eq!(store.link_rules().unwrap(), []);
        }
        // No Space at all is nothing made, and no failure.
        assert_eq!(
            store.import_spaces(&[], &[], Timestamp(1_000)),
            Ok(Vec::new())
        );
        assert_eq!(store.spaces().unwrap(), before);
    }
}
