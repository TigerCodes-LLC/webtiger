//! The lists of rules a person added to Guard (081): each an address, the
//! text that was last fetched from it, and what is known of the fetching.
//!
//! What a list is, when it is fetched and what its rules do are the core's;
//! the store keeps what it is given. A list's text is kept apart from the
//! rest of what is said of it: the lists are listed often, and their texts
//! are read when the blocker is made.

use rusqlite::{OptionalExtension, params};

use crate::{Store, StoreError};

/// A list of rules, as the store keeps it, without its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptList {
    /// Its number. Never used twice: a list added later has a larger one.
    pub id: i64,
    /// Where it is fetched from, as it was given.
    pub address: String,
    /// What the list calls itself; empty when it says nothing, or has never
    /// arrived.
    pub title: String,
    pub on: bool,
    /// What the last answer said of itself, for asking only for what has
    /// changed since: empty when it said nothing.
    pub etag: String,
    pub last_modified: String,
    /// When its text last arrived, in milliseconds; nought when it never
    /// has.
    pub fetched_at: i64,
    /// When it was last asked for, in milliseconds; nought when it never
    /// was.
    pub tried_at: i64,
    /// The code of what went wrong at the last try; empty when nothing did.
    pub error: String,
}

/// What arrived of a list: its text, and what the answer said of itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrived<'a> {
    pub text: &'a str,
    pub title: &'a str,
    pub etag: &'a str,
    pub last_modified: &'a str,
}

impl Store {
    /// The lists, in the order they were added.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn guard_lists(&self) -> Result<Vec<KeptList>, StoreError> {
        self.connection
            .prepare_cached(
                "SELECT id, address, title, is_on, etag, last_modified, fetched_at, tried_at, error \
                 FROM guard_list ORDER BY id",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| {
                        Ok(KeptList {
                            id: row.get(0)?,
                            address: row.get(1)?,
                            title: row.get(2)?,
                            on: row.get::<_, i64>(3)? != 0,
                            etag: row.get(4)?,
                            last_modified: row.get(5)?,
                            fetched_at: row.get(6)?,
                            tried_at: row.get(7)?,
                            error: row.get(8)?,
                        })
                    })?
                    .collect()
            })
            .map_err(|_| StoreError::Query)
    }

    /// A list's text, as it last arrived: empty for one that never has.
    /// `None` when there is no such list.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn guard_list_text(&self, id: i64) -> Result<Option<String>, StoreError> {
        self.connection
            .prepare_cached("SELECT text FROM guard_list WHERE id = ?1")
            .and_then(|mut statement| {
                statement
                    .query_row(params![id], |row| row.get(0))
                    .optional()
            })
            .map_err(|_| StoreError::Query)
    }

    /// Adds a list by its address: on, with no text yet. Its number; `None`
    /// when a list of that address is already there.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn add_guard_list(&mut self, address: &str, now: i64) -> Result<Option<i64>, StoreError> {
        let added = self
            .connection
            .prepare_cached(
                "INSERT INTO guard_list (address, added_at) VALUES (?1, ?2) \
                 ON CONFLICT (address) DO NOTHING",
            )
            .and_then(|mut statement| statement.execute(params![address, now]))
            .map_err(|_| StoreError::Query)?;
        Ok((added == 1).then(|| self.connection.last_insert_rowid()))
    }

    /// Takes a list away, with its text. False when there was none such.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn remove_guard_list(&mut self, id: i64) -> Result<bool, StoreError> {
        self.connection
            .prepare_cached("DELETE FROM guard_list WHERE id = ?1")
            .and_then(|mut statement| statement.execute(params![id]))
            .map(|removed| removed == 1)
            .map_err(|_| StoreError::Query)
    }

    /// Turns a list on or off. False when there is none such.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn set_guard_list_on(&mut self, id: i64, on: bool) -> Result<bool, StoreError> {
        self.connection
            .prepare_cached("UPDATE guard_list SET is_on = ?2 WHERE id = ?1")
            .and_then(|mut statement| statement.execute(params![id, i64::from(on)]))
            .map(|changed| changed == 1)
            .map_err(|_| StoreError::Query)
    }

    /// A list's text has arrived: kept in place of what there was, with what
    /// the answer said of itself, and nothing wrong said of the list any
    /// more. False when there is no such list.
    ///
    /// # Errors
    /// `Query` when the database refuses; what was kept before is then what
    /// is still there.
    pub fn guard_list_arrived(
        &mut self,
        id: i64,
        arrived: Arrived<'_>,
        now: i64,
    ) -> Result<bool, StoreError> {
        self.connection
            .prepare_cached(
                "UPDATE guard_list SET text = ?2, title = ?3, etag = ?4, last_modified = ?5, \
                 fetched_at = ?6, tried_at = ?6, error = '' WHERE id = ?1",
            )
            .and_then(|mut statement| {
                statement.execute(params![
                    id,
                    arrived.text,
                    arrived.title,
                    arrived.etag,
                    arrived.last_modified,
                    now
                ])
            })
            .map(|changed| changed == 1)
            .map_err(|_| StoreError::Query)
    }

    /// A list was asked for, and nothing new came of it: it had not changed
    /// (no `error`), or the asking failed, by a code. Its text is what it
    /// was. False when there is no such list.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn guard_list_tried(&mut self, id: i64, now: i64, error: &str) -> Result<bool, StoreError> {
        self.connection
            .prepare_cached("UPDATE guard_list SET tried_at = ?2, error = ?3 WHERE id = ?1")
            .and_then(|mut statement| statement.execute(params![id, now, error]))
            .map(|changed| changed == 1)
            .map_err(|_| StoreError::Query)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fails the way its assertions do"
)]
mod tests {
    use rusqlite::Connection;
    use wt_core::{Timestamp, Uuid};

    use super::*;

    const EASY: &str = "https://lists.example.org/easy.txt";
    const OTHER: &str = "https://lists.example.net/other.txt";

    fn arrived<'a>(text: &'a str, title: &'a str) -> Arrived<'a> {
        Arrived {
            text,
            title,
            etag: "\"v1\"",
            last_modified: "Sun, 29 Nov 2026 10:00:00 GMT",
        }
    }

    #[test]
    fn a_list_is_added_once_by_its_address_on_and_with_no_text() {
        let mut store = Store::open_in_memory().unwrap();
        assert_eq!(store.guard_lists().unwrap(), []);

        let easy = store.add_guard_list(EASY, 100).unwrap().unwrap();
        let other = store.add_guard_list(OTHER, 200).unwrap().unwrap();
        assert!(other > easy, "a list added later has a larger number");
        // The same address again adds nothing, and changes nothing.
        assert_eq!(store.add_guard_list(EASY, 300).unwrap(), None);

        let lists = store.guard_lists().unwrap();
        assert_eq!(
            lists,
            [
                KeptList {
                    id: easy,
                    address: EASY.to_owned(),
                    title: String::new(),
                    on: true,
                    etag: String::new(),
                    last_modified: String::new(),
                    fetched_at: 0,
                    tried_at: 0,
                    error: String::new(),
                },
                KeptList {
                    id: other,
                    address: OTHER.to_owned(),
                    title: String::new(),
                    on: true,
                    etag: String::new(),
                    last_modified: String::new(),
                    fetched_at: 0,
                    tried_at: 0,
                    error: String::new(),
                },
            ],
            "in the order they were added"
        );
        assert_eq!(store.guard_list_text(easy).unwrap().as_deref(), Some(""));
        assert_eq!(store.guard_list_text(easy + 100).unwrap(), None);
    }

    #[test]
    fn what_arrives_is_kept_in_place_of_what_there_was_and_a_try_that_brings_nothing_keeps_it() {
        let mut store = Store::open_in_memory().unwrap();
        let easy = store.add_guard_list(EASY, 100).unwrap().unwrap();
        let other = store.add_guard_list(OTHER, 100).unwrap().unwrap();

        // A try that fails before anything has arrived: said, and no text.
        assert!(
            store
                .guard_list_tried(easy, 150, "guard.list_unreachable")
                .unwrap()
        );
        let list = &store.guard_lists().unwrap()[0];
        assert_eq!((list.fetched_at, list.tried_at), (0, 150));
        assert_eq!(list.error, "guard.list_unreachable");

        // It arrives: its text, its name, what the answer said of itself; and
        // nothing is wrong with it any more.
        let text = "! Title: Easy\n||ads.example.com^\n";
        assert!(
            store
                .guard_list_arrived(easy, arrived(text, "Easy"), 200)
                .unwrap()
        );
        let list = &store.guard_lists().unwrap()[0];
        assert_eq!(list.title, "Easy");
        assert_eq!(list.etag, "\"v1\"");
        assert_eq!(list.last_modified, "Sun, 29 Nov 2026 10:00:00 GMT");
        assert_eq!((list.fetched_at, list.tried_at), (200, 200));
        assert_eq!(list.error, "");
        assert_eq!(store.guard_list_text(easy).unwrap().as_deref(), Some(text));
        // The other list is as it was.
        assert_eq!(store.guard_list_text(other).unwrap().as_deref(), Some(""));
        assert_eq!(store.guard_lists().unwrap()[1].fetched_at, 0);

        // Asked again, unchanged: tried, and what there was is kept.
        assert!(store.guard_list_tried(easy, 300, "").unwrap());
        let list = &store.guard_lists().unwrap()[0];
        assert_eq!((list.fetched_at, list.tried_at), (200, 300));
        assert_eq!(list.error, "");
        assert_eq!(store.guard_list_text(easy).unwrap().as_deref(), Some(text));
        // Asked again, and it fails: said, and what there was is kept.
        assert!(
            store
                .guard_list_tried(easy, 400, "guard.list_too_long")
                .unwrap()
        );
        let list = &store.guard_lists().unwrap()[0];
        assert_eq!((list.fetched_at, list.tried_at), (200, 400));
        assert_eq!(list.error, "guard.list_too_long");
        assert_eq!(list.title, "Easy");
        assert_eq!(store.guard_list_text(easy).unwrap().as_deref(), Some(text));

        // Another text in its place, with nothing said of itself.
        let newer = Arrived {
            text: "||ads.example.net^\n",
            title: "",
            etag: "",
            last_modified: "",
        };
        assert!(store.guard_list_arrived(easy, newer, 500).unwrap());
        let list = &store.guard_lists().unwrap()[0];
        assert_eq!(
            (
                list.title.as_str(),
                list.etag.as_str(),
                list.last_modified.as_str()
            ),
            ("", "", "")
        );
        assert_eq!(
            store.guard_list_text(easy).unwrap().as_deref(),
            Some("||ads.example.net^\n")
        );

        // Of a list there is none of, nothing is kept.
        assert!(
            !store
                .guard_list_arrived(easy + 100, arrived("x", "X"), 600)
                .unwrap()
        );
        assert!(!store.guard_list_tried(easy + 100, 600, "").unwrap());
        assert_eq!(store.guard_lists().unwrap().len(), 2);
    }

    #[test]
    fn a_list_is_turned_off_and_on_and_taken_away_with_its_text() {
        let mut store = Store::open_in_memory().unwrap();
        let easy = store.add_guard_list(EASY, 100).unwrap().unwrap();
        let other = store.add_guard_list(OTHER, 100).unwrap().unwrap();
        store
            .guard_list_arrived(easy, arrived("||a.example.com^\n", "Easy"), 200)
            .unwrap();

        assert!(store.set_guard_list_on(easy, false).unwrap());
        let lists = store.guard_lists().unwrap();
        assert!(!lists[0].on);
        assert!(lists[1].on, "the other is as it was");
        // Off, it keeps its text.
        assert_eq!(
            store.guard_list_text(easy).unwrap().as_deref(),
            Some("||a.example.com^\n")
        );
        assert!(store.set_guard_list_on(easy, true).unwrap());
        assert!(store.guard_lists().unwrap()[0].on);
        assert!(!store.set_guard_list_on(easy + 100, false).unwrap());

        assert!(store.remove_guard_list(easy).unwrap());
        assert!(!store.remove_guard_list(easy).unwrap(), "it is gone");
        let lists = store.guard_lists().unwrap();
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].id, other);
        assert_eq!(store.guard_list_text(easy).unwrap(), None);
        // Its address can be added again, as a new list with a number never used.
        let again = store.add_guard_list(EASY, 300).unwrap().unwrap();
        assert!(again > other);
        assert_eq!(store.guard_list_text(again).unwrap().as_deref(), Some(""));
    }

    #[test]
    fn the_lists_are_there_when_the_store_is_opened_again_and_an_older_store_gains_the_table() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("store.sqlite");
        let mut store = Store::open(&path).unwrap();
        store
            .default_space(Uuid::from_random_bytes([0x11; 16]), Timestamp(1))
            .unwrap();
        let easy = store.add_guard_list(EASY, 100).unwrap().unwrap();
        store
            .guard_list_arrived(easy, arrived("||a.example.com^\n", "Easy"), 200)
            .unwrap();
        drop(store);

        let store = Store::open(&path).unwrap();
        let lists = store.guard_lists().unwrap();
        assert_eq!(lists.len(), 1);
        assert_eq!(
            (lists[0].address.as_str(), lists[0].title.as_str()),
            (EASY, "Easy")
        );
        assert_eq!(
            store.guard_list_text(easy).unwrap().as_deref(),
            Some("||a.example.com^\n")
        );
        drop(store);

        // A store from before there were lists: opened, it has the table, and none.
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch("ALTER TABLE tab DROP COLUMN split_share; DROP TABLE login_set_gone; DROP TABLE link_rule; ALTER TABLE tab DROP COLUMN split_place; ALTER TABLE tab DROP COLUMN split; DROP TABLE guard_list; PRAGMA user_version = 18;")
            .unwrap();
        drop(old);
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        assert_eq!(store.guard_lists().unwrap(), []);
        assert!(store.add_guard_list(EASY, 300).unwrap().is_some());
    }
}
