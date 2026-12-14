//! Deleting a Space (088 §3): the Space and everything that is its own, in
//! one writing; its login set with it, where no other Space has it; and the
//! list of login sets whose stores the engines have still to delete.
//!
//! Which Space may be deleted, and what is done with its pages, are the
//! core's: the store deletes what it is told to, or nothing.

use rusqlite::{Connection, OptionalExtension, params};
use wt_core::{LoginSetId, SpaceId, Uuid};

use crate::{Store, StoreError};

/// The setting that says the largest number a Space has had: a Space's
/// number is never another's, those that were deleted among them.
const LAST_SPACE: &str = "space.last";

/// What is kept by Space: each table's rows of a Space go with it.
const OF_A_SPACE: [&str; 5] = ["tab", "node", "journal", "archive", "link_rule"];

/// What is kept by login set: each table's rows of a login set go with it.
pub(crate) const OF_A_LOGIN_SET: [&str; 6] = [
    "visit",
    "site_setting",
    "site_guard",
    "site_permission",
    "icon",
    "download",
];

/// What became of a Space that was to be deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deleted {
    /// There is no such Space. Nothing has changed.
    Unknown,
    /// It is the only Space. Nothing has changed.
    Only,
    /// It is gone, with everything that was its own. With it its login set,
    /// where no other Space has it: that one is named, and is on the list of
    /// those whose stores the engines have still to delete.
    Gone(Option<LoginSetId>),
}

/// The number a new Space has: one more than the largest any Space has had.
pub(crate) fn next_space_id(connection: &Connection) -> rusqlite::Result<i64> {
    connection.query_row(
        "SELECT MAX(COALESCE((SELECT MAX(id) FROM space), 0), \
                    COALESCE((SELECT CAST(value AS INTEGER) FROM setting WHERE key = ?1), 0)) + 1",
        params![LAST_SPACE],
        |row| row.get(0),
    )
}

impl Store {
    /// Deletes a Space and everything that is its own: its saved tabs and
    /// the states they sleep on, its Groups, its line of things to undo,
    /// its Archive, its link rules, and the settings `settings` names (the
    /// core's, for what it keeps of a Space by a setting). Where no other
    /// Space has its login set, that goes too, with everything kept by it
    /// (history, the list of downloads, what is kept by site, icons), and
    /// is put on the list of those whose stores the engines have still to
    /// delete. All of it, or nothing.
    ///
    /// What went is gone from the store's files too, as a forgotten visit
    /// is; a store that cannot say so has deleted the Space all the same.
    ///
    /// # Errors
    /// `Query` when the database refuses: nothing has changed.
    pub fn delete_space(
        &mut self,
        space: SpaceId,
        settings: &[&str],
    ) -> Result<Deleted, StoreError> {
        let Ok(id) = i64::try_from(space.0) else {
            return Ok(Deleted::Unknown);
        };
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| StoreError::Query)?;
        let login_set = transaction
            .query_row(
                "SELECT login_set_id FROM space WHERE id = ?1",
                params![id],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|_| StoreError::Query)?;
        let Some(login_set) = login_set else {
            return Ok(Deleted::Unknown);
        };
        let spaces: i64 = transaction
            .query_row("SELECT COUNT(*) FROM space", [], |row| row.get(0))
            .map_err(|_| StoreError::Query)?;
        if spaces < 2 {
            return Ok(Deleted::Only);
        }
        // The states its saved tabs sleep on, and their pictures, before
        // the tabs that name them.
        transaction
            .execute(
                "DELETE FROM tab_state WHERE id IN (SELECT state_id FROM tab WHERE space_id = ?1)",
                params![id],
            )
            .map_err(|_| StoreError::Query)?;
        for table in OF_A_SPACE {
            transaction
                .execute(
                    &format!("DELETE FROM {table} WHERE space_id = ?1"),
                    params![id],
                )
                .map_err(|_| StoreError::Query)?;
        }
        for key in settings {
            transaction
                .execute("DELETE FROM setting WHERE key = ?1", params![key])
                .map_err(|_| StoreError::Query)?;
        }
        transaction
            .execute("DELETE FROM space WHERE id = ?1", params![id])
            .map_err(|_| StoreError::Query)?;
        // Its number is nobody's from now on.
        transaction
            .execute(
                "INSERT INTO setting (key, value) VALUES (?1, ?2) \
                 ON CONFLICT (key) DO UPDATE SET value = \
                 CAST(MAX(CAST(value AS INTEGER), CAST(excluded.value AS INTEGER)) AS TEXT)",
                params![LAST_SPACE, id.to_string()],
            )
            .map_err(|_| StoreError::Query)?;
        let others: i64 = transaction
            .query_row(
                "SELECT COUNT(*) FROM space WHERE login_set_id = ?1",
                params![login_set],
                |row| row.get(0),
            )
            .map_err(|_| StoreError::Query)?;
        let gone = if others == 0 {
            for table in OF_A_LOGIN_SET {
                transaction
                    .execute(
                        &format!("DELETE FROM {table} WHERE login_set_id = ?1"),
                        params![login_set],
                    )
                    .map_err(|_| StoreError::Query)?;
            }
            transaction
                .execute("DELETE FROM login_set WHERE id = ?1", params![login_set])
                .map_err(|_| StoreError::Query)?;
            transaction
                .execute(
                    "INSERT INTO login_set_gone (id) VALUES (?1)",
                    params![login_set],
                )
                .map_err(|_| StoreError::Query)?;
            let bytes: [u8; 16] = login_set.try_into().map_err(|_| StoreError::Corrupt)?;
            Some(LoginSetId(Uuid::from_bytes(bytes)))
        } else {
            None
        };
        transaction.commit().map_err(|_| StoreError::Query)?;
        // The Space is gone whatever this says.
        let _ = self.leave_no_trace();
        Ok(Deleted::Gone(gone))
    }

    /// The login sets that went with their Spaces and whose stores the
    /// engines have still to delete, in a settled order.
    ///
    /// # Errors
    /// `Query` when the database refuses, `Corrupt` when a row is not what
    /// the schema says.
    pub fn login_sets_gone(&self) -> Result<Vec<LoginSetId>, StoreError> {
        let rows: Vec<Vec<u8>> = self
            .connection
            .prepare_cached("SELECT id FROM login_set_gone ORDER BY id")
            .and_then(|mut statement| statement.query_map([], |row| row.get(0))?.collect())
            .map_err(|_| StoreError::Query)?;
        rows.into_iter()
            .map(|id| {
                let bytes: [u8; 16] = id.try_into().map_err(|_| StoreError::Corrupt)?;
                Ok(LoginSetId(Uuid::from_bytes(bytes)))
            })
            .collect()
    }

    /// The engines have deleted their stores for a login set that went: it
    /// is taken off the list. Whether it was on it.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn login_set_deleted(&mut self, login_set: LoginSetId) -> Result<bool, StoreError> {
        self.connection
            .execute(
                "DELETE FROM login_set_gone WHERE id = ?1",
                params![login_set.0.as_bytes().as_slice()],
            )
            .map(|gone| gone > 0)
            .map_err(|_| StoreError::Query)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test fails the way its assertions do"
)]
mod tests {
    use wt_core::Timestamp;

    use super::*;
    use crate::{ImportedLogins, ImportedSpace, Logins, SavedGroup, SavedTab, Space};

    const FIRST: Uuid = Uuid::from_random_bytes([0x11; 16]);
    const WORK: Uuid = Uuid::from_random_bytes([0x22; 16]);
    const PLAY: Uuid = Uuid::from_random_bytes([0x33; 16]);

    /// A store with the app's own Space in it, and "Work" with logins of its
    /// own.
    fn a_store() -> (Store, Space, Space) {
        let mut store = Store::open_in_memory().unwrap();
        let own = store.default_space(FIRST, Timestamp(1)).unwrap();
        let work = store
            .create_space("Work", Logins::Own(WORK), "", "", Timestamp(2))
            .unwrap()
            .unwrap();
        (store, own, work)
    }

    fn names(store: &Store) -> Vec<String> {
        store
            .spaces()
            .unwrap()
            .into_iter()
            .map(|space| space.name)
            .collect()
    }

    /// How many rows a table has.
    fn rows(store: &Store, table: &str) -> i64 {
        store
            .connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    /// How many rows of a table are a Space's.
    fn rows_of(store: &Store, table: &str, space: &Space) -> i64 {
        store
            .connection
            .query_row(
                &format!("SELECT COUNT(*) FROM {table} WHERE space_id = ?1"),
                params![i64::try_from(space.id.0).unwrap()],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// How many rows of a table are a login set's.
    fn rows_in(store: &Store, table: &str, login_set: LoginSetId) -> i64 {
        store
            .connection
            .query_row(
                &format!("SELECT COUNT(*) FROM {table} WHERE login_set_id = ?1"),
                params![login_set.0.as_bytes().as_slice()],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// Gives a Space one of everything that is kept by Space, and its login
    /// set one of everything that is kept by login set.
    fn fill(store: &mut Store, space: &Space, host: &str) {
        let id = i64::try_from(space.id.0).unwrap();
        let login_set = space.login_set.0.as_bytes().to_vec();
        let state: i64 = {
            store
                .connection
                .execute(
                    "INSERT INTO tab_state (engine, state) VALUES (1, x'0102')",
                    [],
                )
                .unwrap();
            store.connection.last_insert_rowid()
        };
        store
            .save_groups(
                1,
                space.id,
                &[SavedGroup {
                    name: "Reading".to_owned(),
                    colour: String::new(),
                    shut: false,
                }],
            )
            .unwrap();
        store
            .save_tabs(
                1,
                space.id,
                &[SavedTab {
                    url: format!("https://{host}/"),
                    title: host.to_owned(),
                    front: true,
                    home: String::new(),
                    name: String::new(),
                    group: 0,
                    favourite: false,
                    shown_at: 0,
                    state,
                    split: 0,
                    split_place: 0,
                    split_share: 0,
                    site_key: 0,
                }],
            )
            .unwrap();
        let batch = format!(
            "INSERT INTO journal (at, kind, space_id, position, url, title) \
                 VALUES (5, 'tab.closed', {id}, 0, 'https://{host}/closed', 'Closed');
             INSERT INTO archive (space_id, url, title, tidied_at) \
                 VALUES ({id}, 'https://{host}/old', 'Old', 6);
             INSERT INTO link_rule (pattern, how, space_id) VALUES ('{host}', 1, {id});
             INSERT INTO setting (key, value) VALUES ('guard.space.{id}', '0');"
        );
        store.connection.execute_batch(&batch).unwrap();
        for statement in [
            "INSERT INTO visit (login_set_id, url, title, visited_at) VALUES (?1, ?2, 'Seen', 7)",
            "INSERT INTO site_setting (login_set_id, site, zoom) VALUES (?1, ?2, 125)",
            "INSERT INTO site_guard (login_set_id, site, guard) VALUES (?1, ?2, 0)",
            "INSERT INTO site_permission (login_set_id, origin, kind, verdict) \
                 VALUES (?1, ?2, 'camera', 'allow')",
            "INSERT INTO icon (login_set_id, host, png, used_at) VALUES (?1, ?2, x'89', 8)",
            "INSERT INTO download \
                 (login_set_id, url, file_name, mime_type, total_bytes, state, started_at) \
                 VALUES (?1, ?2, 'file.zip', 'application/zip', 10, 'finished', 9)",
        ] {
            store
                .connection
                .execute(statement, params![login_set, format!("https://{host}/")])
                .unwrap_or_else(|error| panic!("{statement}: {error}"));
        }
    }

    #[test]
    fn a_space_goes_with_everything_that_is_its_own_and_another_keeps_its_own() {
        let (mut store, own, work) = a_store();
        fill(&mut store, &own, "home.example.com");
        fill(&mut store, &work, "work.example.com");
        for table in OF_A_SPACE {
            assert_eq!(rows_of(&store, table, &work), 1, "{table}");
        }
        for table in OF_A_LOGIN_SET {
            assert_eq!(rows_in(&store, table, work.login_set), 1, "{table}");
        }
        assert_eq!(rows(&store, "tab_state"), 2);

        let gone = store
            .delete_space(work.id, &[&format!("guard.space.{}", work.id.0)])
            .unwrap();

        // Its login set was its own: it went with it, and is named.
        assert_eq!(gone, Deleted::Gone(Some(LoginSetId(WORK))));
        assert_eq!(store.spaces().unwrap(), std::slice::from_ref(&own));
        for table in OF_A_SPACE {
            assert_eq!(rows_of(&store, table, &work), 0, "{table}");
            assert_eq!(rows_of(&store, table, &own), 1, "{table}: the other's");
        }
        for table in OF_A_LOGIN_SET {
            assert_eq!(rows_in(&store, table, work.login_set), 0, "{table}");
            assert_eq!(
                rows_in(&store, table, own.login_set),
                1,
                "{table}: the other's"
            );
        }
        assert_eq!(rows(&store, "tab_state"), 1, "the state its tab slept on");
        assert_eq!(rows(&store, "login_set"), 1);
        assert_eq!(
            store
                .setting(&format!("guard.space.{}", work.id.0))
                .unwrap(),
            None,
            "the setting that was named"
        );
        assert_eq!(
            store.setting(&format!("guard.space.{}", own.id.0)).unwrap(),
            Some("0".to_owned()),
            "and no other"
        );
        // What the index of visits had of its history is gone with it.
        assert!(
            store
                .visits(work.login_set, "", None, 10)
                .unwrap()
                .visits
                .is_empty()
        );
    }

    #[test]
    fn nothing_of_a_space_that_went_is_left_in_the_stores_files() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        store.default_space(FIRST, Timestamp(1)).unwrap();
        let work = store
            .create_space("Work", Logins::Own(WORK), "", "", Timestamp(2))
            .unwrap()
            .unwrap();
        // Its tab, its Archive, its closed tab, its rule; and its logins'
        // visit, sites, icon and download: each names the host.
        fill(&mut store, &work, "a-name-to-look-for.example.com");

        store.delete_space(work.id, &[]).unwrap();

        for entry in std::fs::read_dir(folder.path()).unwrap() {
            let file = entry.unwrap().path();
            let bytes = std::fs::read(&file).unwrap();
            let found = bytes
                .windows(b"a-name-to-look-for".len())
                .any(|window| window == b"a-name-to-look-for");
            assert!(!found, "{} still names the host", file.display());
        }
    }

    #[test]
    fn logins_that_another_space_has_stay_until_the_last_of_them_goes() {
        let (mut store, own, work) = a_store();
        let project = store
            .create_space("Project", Logins::Of(work.id), "", "", Timestamp(3))
            .unwrap()
            .unwrap();
        fill(&mut store, &work, "work.example.com");

        // Work goes: Project has its logins still, and everything kept by them.
        assert_eq!(
            store.delete_space(work.id, &[]).unwrap(),
            Deleted::Gone(None)
        );
        assert_eq!(names(&store), ["", "Project"]);
        for table in OF_A_LOGIN_SET {
            assert_eq!(rows_in(&store, table, project.login_set), 1, "{table}");
        }
        assert_eq!(store.login_sets_gone().unwrap(), []);

        // Project goes, the last that had them: so do they.
        assert_eq!(
            store.delete_space(project.id, &[]).unwrap(),
            Deleted::Gone(Some(LoginSetId(WORK)))
        );
        for table in OF_A_LOGIN_SET {
            assert_eq!(rows_in(&store, table, project.login_set), 0, "{table}");
        }
        assert_eq!(store.login_sets_gone().unwrap(), [LoginSetId(WORK)]);
        assert_eq!(store.spaces().unwrap(), [own]);
    }

    #[test]
    fn the_only_space_and_one_that_is_not_there_are_not_deleted() {
        let (mut store, own, work) = a_store();
        fill(&mut store, &own, "home.example.com");

        for nowhere in [SpaceId(4242), SpaceId(0), SpaceId(u64::MAX)] {
            assert_eq!(store.delete_space(nowhere, &[]).unwrap(), Deleted::Unknown);
        }
        assert_eq!(names(&store), ["", "Work"]);

        // The app's own Space can go while there is another.
        assert_eq!(
            store.delete_space(own.id, &[]).unwrap(),
            Deleted::Gone(Some(LoginSetId(FIRST)))
        );
        // And the one that is left cannot.
        assert_eq!(store.delete_space(work.id, &[]).unwrap(), Deleted::Only);
        assert_eq!(store.spaces().unwrap(), std::slice::from_ref(&work));
        assert_eq!(rows_in(&store, "visit", work.login_set), 0);
        assert_eq!(store.login_sets_gone().unwrap(), [LoginSetId(FIRST)]);
    }

    #[test]
    fn a_login_set_that_went_is_on_the_list_until_the_engines_have_deleted_it() {
        let (mut store, _, work) = a_store();
        let play = store
            .create_space("Play", Logins::Own(PLAY), "", "", Timestamp(3))
            .unwrap()
            .unwrap();
        assert_eq!(store.login_sets_gone().unwrap(), []);

        store.delete_space(work.id, &[]).unwrap();
        store.delete_space(play.id, &[]).unwrap();
        assert_eq!(
            store.login_sets_gone().unwrap(),
            [LoginSetId(WORK), LoginSetId(PLAY)]
        );

        assert!(store.login_set_deleted(LoginSetId(WORK)).unwrap());
        assert_eq!(store.login_sets_gone().unwrap(), [LoginSetId(PLAY)]);
        // One that is not on it: nothing.
        assert!(!store.login_set_deleted(LoginSetId(WORK)).unwrap());
        assert!(!store.login_set_deleted(LoginSetId(FIRST)).unwrap());
        assert_eq!(store.login_sets_gone().unwrap(), [LoginSetId(PLAY)]);
    }

    #[test]
    fn a_deleted_spaces_number_is_never_another_spaces() {
        let (mut store, own, work) = a_store();
        let play = store
            .create_space("Play", Logins::Own(PLAY), "", "", Timestamp(3))
            .unwrap()
            .unwrap();

        // The last made goes, and the next made does not have its number.
        store.delete_space(play.id, &[]).unwrap();
        let next = store
            .create_space("Next", Logins::Of(own.id), "", "", Timestamp(4))
            .unwrap()
            .unwrap();
        assert!(next.id.0 > play.id.0, "{next:?} after {play:?}");

        // One in the middle goes, and then the last: the largest number any
        // Space has had is what counts, not the last that was deleted.
        store.delete_space(next.id, &[]).unwrap();
        store.delete_space(work.id, &[]).unwrap();
        let after = store
            .create_space("After", Logins::Of(own.id), "", "", Timestamp(5))
            .unwrap()
            .unwrap();
        assert!(after.id.0 > next.id.0, "{after:?} after {next:?}");
        // After it is made, no kept window shows a Space that was deleted:
        // the one written is not a Space there is.
        store.keep_window(1, work.id).unwrap();
        assert_eq!(store.kept_windows().unwrap()[0].shown, None);
    }

    #[test]
    fn the_spaces_made_of_an_imported_file_have_numbers_no_space_has_had() {
        let (mut store, _, work) = a_store();
        store.delete_space(work.id, &[]).unwrap();
        let of_a_file = |name: &str, logins: ImportedLogins| ImportedSpace {
            name: name.to_owned(),
            colour: String::new(),
            icon: String::new(),
            logins,
            groups: Vec::new(),
            tabs: Vec::new(),
            archive: Vec::new(),
        };

        let made = store
            .import_spaces(
                &[
                    of_a_file("Research", ImportedLogins::Own(PLAY)),
                    of_a_file("Reading", ImportedLogins::SameAs(0)),
                ],
                &[],
                Timestamp(3),
            )
            .unwrap();

        assert!(made[0].id.0 > work.id.0, "{made:?} after {work:?}");
        assert!(made[1].id.0 > made[0].id.0, "{made:?}");
        assert_eq!(names(&store), ["", "Research", "Reading"]);
    }

    #[test]
    fn a_space_that_is_made_after_the_others_is_listed_after_them_still() {
        let (mut store, own, work) = a_store();
        let play = store
            .create_space("Play", Logins::Own(PLAY), "", "", Timestamp(3))
            .unwrap()
            .unwrap();
        store.delete_space(work.id, &[]).unwrap();
        let late = store
            .create_space("Late", Logins::Of(own.id), "", "", Timestamp(4))
            .unwrap()
            .unwrap();
        assert_eq!(store.spaces().unwrap(), [own, play, late]);
    }
}
