//! What an imported file's Spaces are written as (085 §3): each Space with
//! its login set, its Groups and its row, all of them together or none.
//!
//! What a Space of a file becomes (its name, which rows it has, in what
//! order) is the core's rule: the store keeps what it is given.

use rusqlite::params;
use wt_core::{LoginSetId, SpaceId, Timestamp, Uuid};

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

/// A Space to be made of an imported file: what a Space is made with, and
/// its Groups and its row as a session keeps them.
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
}

impl Store {
    /// Makes the Spaces of an imported file, after the ones there are, in
    /// their order, each with its Groups and its row: all of them, or none.
    /// The Spaces as they were made.
    ///
    /// # Errors
    /// `Query` when the database refuses, and when a Space is to share the
    /// logins of one that is not before it in `spaces`; `Corrupt` when a row
    /// is not what the schema says. Nothing is then made.
    pub fn import_spaces(
        &mut self,
        spaces: &[ImportedSpace],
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
            transaction
                .execute(
                    "INSERT INTO space (name, position, login_set_id, created_at, colour, icon) \
                     VALUES (?1, (SELECT COALESCE(MAX(position), -1) + 1 FROM space), ?2, ?3, ?4, ?5)",
                    params![
                        imported.name,
                        login_set.0.as_bytes().as_slice(),
                        now.unix_millis(),
                        imported.colour,
                        imported.icon
                    ],
                )
                .map_err(|_| StoreError::Query)?;
            let id = transaction.last_insert_rowid();
            {
                let mut group = transaction
                    .prepare_cached(
                        "INSERT INTO node (space_id, position, kind, name, colour, shut) \
                         VALUES (?1, ?2, 'group', ?3, ?4, ?5)",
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
                        "INSERT INTO tab (space_id, position, url, title, front, site_home, site_name, site_group, favourite, shown_at, state_id, split, split_place) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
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
                        one.split_place
                    ])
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
        }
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
        let row = store.saved_tabs(made[0].id).unwrap();
        assert_eq!(
            row,
            [
                site("https://mail.example.com/", "Mail", 0, true),
                site("https://wiki.example.com/", "Wiki", 1, false),
            ]
        );
        assert_eq!(store.saved_tabs(made[1].id).unwrap(), []);
        for space in &made {
            let groups = store.saved_groups(space.id).unwrap();
            assert_eq!(groups.len(), 1);
            assert!(groups[0].shut && groups[0].name == "Clients");
        }
        // What was there keeps what it had.
        for space in &before {
            assert_eq!(store.saved_tabs(space.id).unwrap(), []);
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
        // it: nothing of the file is made, the first Space included.
        let refused = store.import_spaces(
            &[
                imported(
                    "Work",
                    ImportedLogins::Own(Uuid::from_bytes([1; 16])),
                    vec![site("https://mail.example.com/", "Mail", 0, true)],
                ),
                imported("Side", ImportedLogins::SameAs(1), Vec::new()),
            ],
            Timestamp(1_000),
        );
        assert_eq!(refused, Err(StoreError::Query));
        assert_eq!(store.spaces().unwrap(), before);
        // Two Spaces that would have the same new login set: the second is
        // refused by the database, and the first is not kept.
        let same = Uuid::from_bytes([4; 16]);
        let refused = store.import_spaces(
            &[
                imported("One", ImportedLogins::Own(same), Vec::new()),
                imported("Two", ImportedLogins::Own(same), Vec::new()),
            ],
            Timestamp(1_000),
        );
        assert_eq!(refused, Err(StoreError::Query));
        assert_eq!(store.spaces().unwrap(), before);
        // No Space at all is nothing made, and no failure.
        assert_eq!(store.import_spaces(&[], Timestamp(1_000)), Ok(Vec::new()));
        assert_eq!(store.spaces().unwrap(), before);
    }
}
