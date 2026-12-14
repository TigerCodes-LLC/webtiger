//! The session (009): the tabs each kept window had in each Space, written
//! as they change so that they come back after a quit or a crash. Every
//! window that is not private is kept (096), each by a key that orders the
//! kept windows and names its tabs and Groups.

use rusqlite::{Connection, params};
use wt_core::SpaceId;

use crate::{Store, StoreError};

/// A tab as it is kept between runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedTab {
    /// Where the tab was. Empty for an empty tab.
    pub url: String,
    /// What the strip showed for it.
    pub title: String,
    /// It was the tab in front.
    pub front: bool,
    /// The tab is a Site (039), and this is its home: the address it was
    /// kept at. Empty for a tab that is no Site.
    pub home: String,
    /// A Site's name: the title it was kept with. It is what a Site is
    /// called while it is asleep, wherever it had wandered.
    pub name: String,
    /// The Group a Site is in (041): its place among its Space's Groups,
    /// counted from one. Nought for a tab that is in none.
    pub group: u32,
    /// The Site is one of its row's Favourites (042).
    pub favourite: bool,
    /// When the tab was last in front, in milliseconds (049): what a Space's
    /// tidying counts from. Nought for one that is not known to have been.
    pub shown_at: i64,
    /// The tab's kept state (051), by its id in the store. Nought: none.
    pub state: i64,
    /// The split the tab is of (084): its place among its row's splits,
    /// counted from one. Nought for a tab of none.
    pub split: u32,
    /// Where the tab is drawn in its split, counted from one. Nought for a
    /// tab of none.
    pub split_place: u32,
    /// The tab's share of its split's width, in thousandths (092). Nought for
    /// a tab of none, and for one kept before a split had shares: an even
    /// share.
    pub split_share: u32,
    /// The Site's key (113): a number of the core's that names it outside
    /// the app, kept with it for as long as it is a Site and never given to
    /// another. Nought for a tab that is no Site.
    pub site_key: i64,
}

/// The setting that remembers the largest key a Site has had (113): a key
/// whose Site is gone is not given again.
const LAST_SITE_KEY: &str = "site.last";

/// Remembers that a Site has had `key` (113), where it is the largest yet.
pub(crate) fn remember_site_key(connection: &Connection, key: i64) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO setting (key, value) VALUES (?1, ?2) \
         ON CONFLICT (key) DO UPDATE SET value = \
         CAST(MAX(CAST(value AS INTEGER), CAST(excluded.value AS INTEGER)) AS TEXT)",
        params![LAST_SITE_KEY, key.to_string()],
    )
}

/// A Group as it is kept between runs (041).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedGroup {
    pub name: String,
    /// The name of its colour, one of a Space's (025). Empty for none.
    pub colour: String,
    /// It is shut: its Sites are out of the way.
    pub shut: bool,
}

/// A window kept between runs (096): its key, which orders the kept windows
/// and names its tabs and Groups; and the Space it shows, where that is one
/// there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptWindow {
    pub key: u32,
    pub shown: Option<SpaceId>,
}

impl Store {
    /// The kept windows, in the order of their keys (096): each window kept,
    /// and each that kept tabs or Groups name, which shows no Space known.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn kept_windows(&self) -> Result<Vec<KeptWindow>, StoreError> {
        let mut statement = self
            .connection
            .prepare_cached(
                "SELECT keys.window, space.id FROM \
                 (SELECT window FROM kept_window UNION SELECT window FROM tab UNION SELECT window FROM node) AS keys \
                 LEFT JOIN kept_window ON kept_window.window = keys.window \
                 LEFT JOIN space ON space.id = kept_window.space_id ORDER BY keys.window",
            )
            .map_err(|_| StoreError::Query)?;
        let rows: Vec<(i64, Option<i64>)> = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .and_then(Iterator::collect)
            .map_err(|_| StoreError::Query)?;
        rows.into_iter()
            .map(|(key, shown)| {
                Ok(KeptWindow {
                    key: u32::try_from(key).map_err(|_| StoreError::Corrupt)?,
                    shown: shown.and_then(|id| u64::try_from(id).ok()).map(SpaceId),
                })
            })
            .collect()
    }

    /// Keeps a window (096), with the Space it shows: a window kept by no
    /// such key until now, or the one that is.
    ///
    /// # Errors
    /// `Query` when the database refuses; what was kept before is then what
    /// is still there.
    pub fn keep_window(&mut self, key: u32, shown: SpaceId) -> Result<(), StoreError> {
        let shown = i64::try_from(shown.get()).map_err(|_| StoreError::Query)?;
        self.connection
            .execute(
                "INSERT INTO kept_window (window, space_id) VALUES (?1, ?2) \
                 ON CONFLICT (window) DO UPDATE SET space_id = excluded.space_id",
                params![key, shown],
            )
            .map(|_| ())
            .map_err(|_| StoreError::Query)
    }

    /// Forgets a kept window (096): it, its tabs and its Groups, as a whole.
    ///
    /// # Errors
    /// `Query` when the database refuses; the window is then kept still.
    pub fn forget_window(&mut self, key: u32) -> Result<(), StoreError> {
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| StoreError::Query)?;
        for sql in [
            "DELETE FROM tab WHERE window = ?1",
            "DELETE FROM node WHERE window = ?1",
            "DELETE FROM kept_window WHERE window = ?1",
        ] {
            transaction
                .execute(sql, params![key])
                .map_err(|_| StoreError::Query)?;
        }
        transaction.commit().map_err(|_| StoreError::Query)
    }

    /// Replaces the saved tabs a kept window has of a Space with `tabs`, in
    /// their order, as a whole: a half-written session is worse than an old
    /// one.
    ///
    /// # Errors
    /// `Query` when the database refuses; what was saved before is then
    /// what is still there.
    pub fn save_tabs(
        &mut self,
        window: u32,
        space: SpaceId,
        tabs: &[SavedTab],
    ) -> Result<(), StoreError> {
        let space = i64::try_from(space.get()).map_err(|_| StoreError::Query)?;
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| StoreError::Query)?;
        transaction
            .execute(
                "DELETE FROM tab WHERE window = ?1 AND space_id = ?2",
                params![window, space],
            )
            .map_err(|_| StoreError::Query)?;
        {
            let mut insert = transaction
                .prepare_cached(
                    "INSERT INTO tab (window, space_id, position, url, title, front, site_home, site_name, site_group, favourite, shown_at, state_id, split, split_place, split_share, site_key) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                )
                .map_err(|_| StoreError::Query)?;
            for (position, tab) in tabs.iter().enumerate() {
                let position = i64::try_from(position).map_err(|_| StoreError::Query)?;
                insert
                    .execute(params![
                        window,
                        space,
                        position,
                        tab.url,
                        tab.title,
                        tab.front,
                        tab.home,
                        tab.name,
                        tab.group,
                        tab.favourite,
                        tab.shown_at,
                        tab.state,
                        tab.split,
                        tab.split_place,
                        tab.split_share,
                        tab.site_key
                    ])
                    .map_err(|_| StoreError::Query)?;
            }
        }
        // A key written is one no other Site is given (113), whatever
        // becomes of its own.
        if let Some(largest) = tabs
            .iter()
            .map(|tab| tab.site_key)
            .max()
            .filter(|key| *key > 0)
        {
            remember_site_key(&transaction, largest).map_err(|_| StoreError::Query)?;
        }
        transaction.commit().map_err(|_| StoreError::Query)
    }

    /// The largest key a Site has had (113): of the Sites kept, and of those
    /// that are gone, which the store remembers. Nought where none has had
    /// one.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn last_site_key(&self) -> Result<i64, StoreError> {
        self.connection
            .query_row(
                "SELECT MAX(COALESCE((SELECT MAX(site_key) FROM tab), 0), \
                            COALESCE((SELECT CAST(value AS INTEGER) FROM setting WHERE key = ?1), 0))",
                params![LAST_SITE_KEY],
                |row| row.get(0),
            )
            .map_err(|_| StoreError::Query)
    }

    /// The saved tabs a kept window has of a Space, in their order. None
    /// saved is none.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn saved_tabs(&self, window: u32, space: SpaceId) -> Result<Vec<SavedTab>, StoreError> {
        let space = i64::try_from(space.get()).map_err(|_| StoreError::Query)?;
        let mut statement = self
            .connection
            .prepare_cached(
                "SELECT url, title, front, site_home, site_name, site_group, favourite, shown_at, state_id, split, split_place, split_share, site_key FROM tab \
                 WHERE window = ?1 AND space_id = ?2 ORDER BY position",
            )
            .map_err(|_| StoreError::Query)?;
        statement
            .query_map(params![window, space], |row| {
                Ok(SavedTab {
                    url: row.get(0)?,
                    title: row.get(1)?,
                    front: row.get(2)?,
                    home: row.get(3)?,
                    name: row.get(4)?,
                    group: row.get(5)?,
                    favourite: row.get(6)?,
                    shown_at: row.get(7)?,
                    state: row.get(8)?,
                    split: row.get(9)?,
                    split_place: row.get(10)?,
                    split_share: row.get(11)?,
                    site_key: row.get(12)?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(|_| StoreError::Query)
    }

    /// Replaces the saved Groups a kept window has of a Space with `groups`,
    /// in their order, as a whole (041).
    ///
    /// # Errors
    /// `Query` when the database refuses; what was saved before is then
    /// what is still there.
    pub fn save_groups(
        &mut self,
        window: u32,
        space: SpaceId,
        groups: &[SavedGroup],
    ) -> Result<(), StoreError> {
        let space = i64::try_from(space.get()).map_err(|_| StoreError::Query)?;
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| StoreError::Query)?;
        transaction
            .execute(
                "DELETE FROM node WHERE window = ?1 AND space_id = ?2",
                params![window, space],
            )
            .map_err(|_| StoreError::Query)?;
        {
            let mut insert = transaction
                .prepare_cached(
                    "INSERT INTO node (window, space_id, position, kind, name, colour, shut) \
                     VALUES (?1, ?2, ?3, 'group', ?4, ?5, ?6)",
                )
                .map_err(|_| StoreError::Query)?;
            for (position, group) in groups.iter().enumerate() {
                let position = i64::try_from(position).map_err(|_| StoreError::Query)?;
                insert
                    .execute(params![
                        window,
                        space,
                        position,
                        group.name,
                        group.colour,
                        group.shut
                    ])
                    .map_err(|_| StoreError::Query)?;
            }
        }
        transaction.commit().map_err(|_| StoreError::Query)
    }

    /// The saved Groups a kept window has of a Space, in their order. None
    /// saved is none.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn saved_groups(&self, window: u32, space: SpaceId) -> Result<Vec<SavedGroup>, StoreError> {
        let space = i64::try_from(space.get()).map_err(|_| StoreError::Query)?;
        let mut statement = self
            .connection
            .prepare_cached(
                "SELECT name, colour, shut FROM node \
                 WHERE window = ?1 AND space_id = ?2 AND kind = 'group' ORDER BY position",
            )
            .map_err(|_| StoreError::Query)?;
        statement
            .query_map(params![window, space], |row| {
                Ok(SavedGroup {
                    name: row.get(0)?,
                    colour: row.get(1)?,
                    shut: row.get(2)?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(|_| StoreError::Query)
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;
    use wt_core::{Timestamp, Uuid};

    use super::*;

    const MINE: Uuid = Uuid::from_random_bytes([0x11; 16]);

    fn tab(url: &str, title: &str, front: bool) -> SavedTab {
        SavedTab {
            url: url.to_owned(),
            title: title.to_owned(),
            front,
            home: String::new(),
            name: String::new(),
            group: 0,
            favourite: false,
            shown_at: 0,
            state: 0,
            split: 0,
            split_place: 0,
            split_share: 0,
            site_key: 0,
        }
    }

    fn three() -> Vec<SavedTab> {
        vec![
            tab("https://example.com/", "Example Domain", false),
            tab("https://example.org/a", "Another Place", true),
            tab("", "", false),
        ]
    }

    /// The tab made a Site (039), at its own address, with `key` (113).
    fn site(mut tab: SavedTab, key: i64) -> SavedTab {
        tab.home.clone_from(&tab.url);
        tab.name.clone_from(&tab.title);
        tab.site_key = key;
        tab
    }

    #[test]
    fn a_sites_key_is_kept_with_it_and_the_largest_a_site_has_had_is_remembered() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        // No Site has had one.
        assert_eq!(store.last_site_key().unwrap(), 0);
        let mut tabs = three();
        tabs[0] = site(tabs[0].clone(), 7);
        tabs[1] = site(tabs[1].clone(), 3);
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        assert_eq!(store.last_site_key().unwrap(), 7);
        drop(store);

        // After a restart, as they were.
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        assert_eq!(store.last_site_key().unwrap(), 7);
        // The Site of 7 is let go, and the row written without it: 7 has
        // been had still.
        tabs[0] = tab(&tabs[0].url, &tabs[0].title, false);
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.last_site_key().unwrap(), 7);
        // Another window's Site of 9, and that window forgotten (096): 9 has
        // been had.
        store
            .save_tabs(
                2,
                space,
                &[site(tab("https://example.net/", "Net", true), 9)],
            )
            .unwrap();
        assert_eq!(store.last_site_key().unwrap(), 9);
        store.forget_window(2).unwrap();
        assert_eq!(store.saved_tabs(2, space).unwrap(), []);
        assert_eq!(store.last_site_key().unwrap(), 9);
        // A row written with smaller keys does not make the largest smaller.
        store
            .save_tabs(
                1,
                space,
                &[site(tab("https://example.com/", "Example", true), 2)],
            )
            .unwrap();
        assert_eq!(store.last_site_key().unwrap(), 9);
        drop(store);
        let store = Store::open(&path).unwrap();
        assert_eq!(store.last_site_key().unwrap(), 9);
    }

    #[test]
    fn a_store_from_before_keys_gives_each_site_one_in_order_and_remembers_the_largest() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        store
            .connection
            .execute(
                "INSERT INTO space (name, position, login_set_id, created_at) VALUES ('Work', 1, ?1, 1)",
                params![MINE.as_bytes().as_slice()],
            )
            .unwrap();
        let work = SpaceId(u64::try_from(store.connection.last_insert_rowid()).unwrap());
        // Two windows (096): the second's Site, the first's of Work, the
        // first's two of its first Space, written in no order of theirs.
        let second = [site(tab("https://example.net/", "Net", true), 0)];
        let work_tabs = [
            tab("https://work.example.com/a", "A", false),
            site(tab("https://work.example.com/", "Work", true), 0),
        ];
        let mut first = three();
        first[1] = site(first[1].clone(), 0);
        first[0] = site(first[0].clone(), 0);
        store.save_tabs(2, space, &second).unwrap();
        store.save_tabs(1, work, &work_tabs).unwrap();
        store.save_tabs(1, space, &first).unwrap();
        drop(store);

        // The same store put back to version 24, what 096 left.
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_26(&old);
        old.execute_batch("ALTER TABLE tab DROP COLUMN site_key; PRAGMA user_version = 24;")
            .unwrap();
        drop(old);
        let store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);

        // Each Site has a key, from one, in the order of the windows, their
        // Spaces and their rows; a tab that is no Site has none.
        let keys = |window: u32, of: SpaceId| -> Vec<i64> {
            store
                .saved_tabs(window, of)
                .unwrap()
                .iter()
                .map(|tab| tab.site_key)
                .collect()
        };
        assert!(space.get() < work.get());
        assert_eq!(keys(1, space), [1, 2, 0]);
        assert_eq!(keys(1, work), [0, 3]);
        assert_eq!(keys(2, space), [4]);
        assert_eq!(store.last_site_key().unwrap(), 4);
        // And the largest is remembered, not only counted: the second
        // window's Site gone, 4 is had still.
        drop(store);
        let mut store = Store::open(&path).unwrap();
        store.forget_window(2).unwrap();
        assert_eq!(store.last_site_key().unwrap(), 4);
    }

    #[test]
    fn a_store_from_before_keys_with_no_site_remembers_none() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        store.save_tabs(1, space, &three()).unwrap();
        drop(store);
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_26(&old);
        old.execute_batch("ALTER TABLE tab DROP COLUMN site_key; PRAGMA user_version = 24;")
            .unwrap();
        drop(old);

        let store = Store::open(&path).unwrap();

        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        assert_eq!(store.saved_tabs(1, space).unwrap(), three());
        assert_eq!(store.last_site_key().unwrap(), 0);
        let remembered: i64 = store
            .connection
            .query_row(
                "SELECT COUNT(*) FROM setting WHERE key = 'site.last'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(remembered, 0);
    }

    #[test]
    fn each_kept_window_has_its_own_tabs_and_groups_of_a_space_and_one_is_forgotten_whole() {
        let mut store = Store::open_in_memory().unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        let group = |name: &str| SavedGroup {
            name: name.to_owned(),
            colour: String::new(),
            shut: false,
        };
        store.keep_window(1, space).unwrap();
        store.keep_window(2, space).unwrap();
        store.save_tabs(1, space, &three()).unwrap();
        store
            .save_tabs(2, space, &[tab("https://work.example.com/", "Work", true)])
            .unwrap();
        store.save_groups(1, space, &[group("Mine")]).unwrap();
        store.save_groups(2, space, &[group("Theirs")]).unwrap();
        // The same Space in two windows: each its own, in the same places.
        assert_eq!(store.saved_tabs(1, space).unwrap(), three());
        assert_eq!(store.saved_tabs(2, space).unwrap().len(), 1);
        assert_eq!(store.saved_groups(2, space).unwrap(), [group("Theirs")]);
        let keys = |store: &Store| -> Vec<u32> {
            store
                .kept_windows()
                .unwrap()
                .iter()
                .map(|window| window.key)
                .collect()
        };
        assert_eq!(keys(&store), [1, 2]);

        // Forgotten, the first goes with its tabs and Groups; the second is as
        // it was, and keeps its key.
        store.forget_window(1).unwrap();
        assert_eq!(keys(&store), [2]);
        assert_eq!(store.saved_tabs(1, space).unwrap(), []);
        assert_eq!(store.saved_groups(1, space).unwrap(), []);
        assert_eq!(store.saved_tabs(2, space).unwrap().len(), 1);

        // A window that kept tabs name and that was never kept itself is kept
        // all the same, showing no Space known.
        store.save_tabs(5, space, &three()).unwrap();
        assert_eq!(
            store.kept_windows().unwrap(),
            [
                KeptWindow {
                    key: 2,
                    shown: Some(space)
                },
                KeptWindow {
                    key: 5,
                    shown: None
                }
            ]
        );
    }

    #[test]
    fn a_store_of_one_window_is_one_kept_window_with_the_space_it_showed() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        let groups = [SavedGroup {
            name: "Work".to_owned(),
            colour: "blue".to_owned(),
            shut: true,
        }];
        store.save_groups(1, space, &groups).unwrap();
        store.save_tabs(1, space, &three()).unwrap();
        store.keep_window(1, space).unwrap();
        drop(store);

        // The same store put back to version 23: the one window's tabs and
        // Groups, and which Space it showed as a setting.
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch("PRAGMA user_version = 23;").unwrap();
        let setting: String = old
            .query_row(
                "SELECT value FROM setting WHERE key = 'session.space'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(setting, space.get().to_string(), "as version 23 kept it");
        drop(old);

        // Opened by this one: one kept window, with all of it.
        let store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        assert_eq!(
            store.kept_windows().unwrap(),
            [KeptWindow {
                key: 1,
                shown: Some(space)
            }]
        );
        assert_eq!(store.saved_tabs(1, space).unwrap(), three());
        assert_eq!(store.saved_groups(1, space).unwrap(), groups);
        drop(store);
        let old = Connection::open(&path).unwrap();
        let settings: i64 = old
            .query_row(
                "SELECT COUNT(*) FROM setting WHERE key = 'session.space'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(settings, 0, "the setting is the kept window's now");
    }

    #[test]
    fn a_store_of_no_session_has_no_kept_window_after_the_change() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        store.default_space(MINE, Timestamp(1)).unwrap();
        drop(store);
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch("PRAGMA user_version = 23;").unwrap();
        drop(old);
        let store = Store::open(&path).unwrap();
        assert_eq!(store.kept_windows().unwrap(), []);
    }

    #[test]
    fn tabs_are_saved_and_read_back_in_order_with_the_one_in_front() {
        let mut store = Store::open_in_memory().unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        assert_eq!(
            store.saved_tabs(1, space).unwrap(),
            [],
            "a new store has none"
        );

        store.save_tabs(1, space, &three()).unwrap();

        assert_eq!(store.saved_tabs(1, space).unwrap(), three());
    }

    #[test]
    fn saving_again_replaces_what_was_saved() {
        let mut store = Store::open_in_memory().unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        store.save_tabs(1, space, &three()).unwrap();

        // Fewer, in another order, another one in front.
        let fewer = vec![
            tab("https://example.org/a", "Another Place", false),
            tab("https://example.com/", "Example Domain", true),
        ];
        store.save_tabs(1, space, &fewer).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), fewer);

        store.save_tabs(1, space, &[]).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), []);
    }

    #[test]
    fn another_spaces_tabs_are_not_touched() {
        let mut store = Store::open_in_memory().unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        store
            .connection
            .execute(
                "INSERT INTO space (name, position, login_set_id, created_at) VALUES ('Work', 1, ?1, 1)",
                params![MINE.as_bytes().as_slice()],
            )
            .unwrap();
        let other = SpaceId(u64::try_from(store.connection.last_insert_rowid()).unwrap());
        store.save_tabs(1, space, &three()).unwrap();
        store
            .save_tabs(1, other, &[tab("https://work.example.com/", "Work", true)])
            .unwrap();

        store.save_tabs(1, space, &[]).unwrap();

        assert_eq!(store.saved_tabs(1, space).unwrap(), []);
        assert_eq!(store.saved_tabs(1, other).unwrap().len(), 1);
        // A Space the store does not have can have no tabs.
        assert_eq!(
            store.save_tabs(1, SpaceId(9_999), &three()).unwrap_err(),
            StoreError::Query
        );
    }

    #[test]
    fn tabs_survive_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        store.save_tabs(1, space, &three()).unwrap();
        // Dropped without a word, as a crash leaves it.
        drop(store);

        let store = Store::open(&path).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), three());
    }

    #[test]
    fn a_store_from_before_the_session_gains_it_and_keeps_its_history() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        // A store as this build makes it, put back to version 2 by taking
        // away the session's table and what came after it: what 008 left.
        let mut store = Store::open(&path).unwrap();
        let made = store.default_space(MINE, Timestamp(1)).unwrap();
        store
            .record_visit(
                made.login_set,
                "https://example.com/",
                "Example",
                Timestamp(2),
            )
            .unwrap();
        drop(store);
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch(
            "ALTER TABLE tab DROP COLUMN split_share; DROP TABLE login_set_gone; DROP TABLE link_rule; ALTER TABLE tab DROP COLUMN split_place; ALTER TABLE tab DROP COLUMN split; DROP TABLE guard_list; DROP TABLE site_guard; ALTER TABLE tab DROP COLUMN state_id; DROP TABLE tab_state; ALTER TABLE space DROP COLUMN icon; DROP INDEX archive_space; DROP TABLE archive; ALTER TABLE tab DROP COLUMN shown_at; ALTER TABLE space DROP COLUMN tidy_after; DROP TABLE icon; ALTER TABLE tab DROP COLUMN favourite; DROP TABLE node; ALTER TABLE tab DROP COLUMN site_group; ALTER TABLE tab DROP COLUMN site_home; ALTER TABLE tab DROP COLUMN site_name; DROP TABLE journal; ALTER TABLE space DROP COLUMN colour; DROP TABLE setting; DROP TABLE site_permission; DROP TABLE download; DROP TABLE site_setting; DROP TABLE tab; PRAGMA user_version = 2;",
        )
            .unwrap();
        drop(old);

        let mut store = Store::open(&path).unwrap();

        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        store.save_tabs(1, made.id, &three()).unwrap();
        assert_eq!(store.saved_tabs(1, made.id).unwrap(), three());
        let history = store.visits(made.login_set, "", None, 10).unwrap();
        assert_eq!(history.visits.len(), 1, "what was visited is still there");
    }

    #[test]
    fn a_sites_home_is_kept_with_it_and_a_tab_that_is_no_site_has_none() {
        let mut store = Store::open_in_memory().unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        let mut tabs = three();
        // The first is a Site, kept at one address and since gone to another.
        tabs[0].home = "https://example.com/".to_owned();
        tabs[0].name = "Mail".to_owned();
        tabs[0].url = "https://example.com/inbox/7".to_owned();

        store.save_tabs(1, space, &tabs).unwrap();

        let read = store.saved_tabs(1, space).unwrap();
        assert_eq!(read, tabs);
        assert_eq!(
            read.iter()
                .map(|tab| (tab.home.as_str(), tab.name.as_str()))
                .collect::<Vec<_>>(),
            [("https://example.com/", "Mail"), ("", ""), ("", "")]
        );
    }

    #[test]
    fn the_tabs_of_a_store_from_before_sites_are_tabs_with_no_home() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        // A store as this build makes it, put back to version 9 by taking a
        // tab's home away: what 033 left.
        let mut store = Store::open(&path).unwrap();
        let made = store.default_space(MINE, Timestamp(1)).unwrap();
        store.save_tabs(1, made.id, &three()).unwrap();
        drop(store);
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch("ALTER TABLE tab DROP COLUMN split_share; DROP TABLE login_set_gone; DROP TABLE link_rule; ALTER TABLE tab DROP COLUMN split_place; ALTER TABLE tab DROP COLUMN split; DROP TABLE guard_list; DROP TABLE site_guard; ALTER TABLE tab DROP COLUMN state_id; DROP TABLE tab_state; ALTER TABLE space DROP COLUMN icon; DROP INDEX archive_space; DROP TABLE archive; ALTER TABLE tab DROP COLUMN shown_at; ALTER TABLE space DROP COLUMN tidy_after; DROP TABLE icon; ALTER TABLE tab DROP COLUMN favourite; DROP TABLE node; ALTER TABLE tab DROP COLUMN site_group; ALTER TABLE tab DROP COLUMN site_home; ALTER TABLE tab DROP COLUMN site_name; PRAGMA user_version = 9;")
            .unwrap();
        drop(old);

        let mut store = Store::open(&path).unwrap();

        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        assert_eq!(
            store.saved_tabs(1, made.id).unwrap(),
            three(),
            "the tabs it had are still there, and none is a Site"
        );
        // And a Site can be kept in it now.
        let mut tabs = three();
        tabs[1].home = "https://example.org/".to_owned();
        tabs[1].name = "Another Place".to_owned();
        store.save_tabs(1, made.id, &tabs).unwrap();
        assert_eq!(store.saved_tabs(1, made.id).unwrap(), tabs);
    }

    #[test]
    fn a_spaces_groups_are_kept_in_their_order_and_a_site_says_which_it_is_in() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        assert_eq!(
            store.saved_groups(1, space).unwrap(),
            [],
            "a new store has none"
        );
        let group = |name: &str, colour: &str, shut: bool| SavedGroup {
            name: name.to_owned(),
            colour: colour.to_owned(),
            shut,
        };
        let groups = [group("Work", "blue", false), group("House", "", true)];
        let mut tabs = three();
        tabs[0].home = "https://example.com/".to_owned();
        tabs[0].name = "Example".to_owned();
        tabs[0].group = 2;

        store.save_groups(1, space, &groups).unwrap();
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.saved_groups(1, space).unwrap(), groups);
        assert_eq!(store.saved_tabs(1, space).unwrap()[0].group, 2);
        // Saved again, they are replaced as a whole.
        store
            .save_groups(1, space, std::slice::from_ref(&groups[1]))
            .unwrap();
        assert_eq!(
            store.saved_groups(1, space).unwrap(),
            [group("House", "", true)]
        );
        drop(store);

        // After a restart, as they were.
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.saved_groups(1, space).unwrap(),
            [group("House", "", true)]
        );
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
    }

    #[test]
    fn a_store_from_before_groups_has_none_and_its_sites_are_in_none() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        // A store as this build makes it, put back to version 10 by taking
        // the Groups away: what 039 left.
        let mut store = Store::open(&path).unwrap();
        let made = store.default_space(MINE, Timestamp(1)).unwrap();
        let mut tabs = three();
        tabs[0].home = "https://example.com/".to_owned();
        tabs[0].name = "Example".to_owned();
        store.save_tabs(1, made.id, &tabs).unwrap();
        drop(store);
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch(
            "ALTER TABLE tab DROP COLUMN split_share; DROP TABLE login_set_gone; DROP TABLE link_rule; ALTER TABLE tab DROP COLUMN split_place; ALTER TABLE tab DROP COLUMN split; DROP TABLE guard_list; DROP TABLE site_guard; ALTER TABLE tab DROP COLUMN state_id; DROP TABLE tab_state; ALTER TABLE space DROP COLUMN icon; DROP INDEX archive_space; DROP TABLE archive; ALTER TABLE tab DROP COLUMN shown_at; ALTER TABLE space DROP COLUMN tidy_after; DROP TABLE icon; ALTER TABLE tab DROP COLUMN favourite; DROP TABLE node; \
             ALTER TABLE tab DROP COLUMN site_group; PRAGMA user_version = 10;",
        )
        .unwrap();
        drop(old);

        let mut store = Store::open(&path).unwrap();

        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        assert_eq!(store.saved_groups(1, made.id).unwrap(), []);
        // With the key the store's migration gives a Site (113).
        tabs[0].site_key = 1;
        assert_eq!(
            store.saved_tabs(1, made.id).unwrap(),
            tabs,
            "its tabs and its Site are as they were, in no Group"
        );
        // And a Group can be kept in it now.
        let group = SavedGroup {
            name: "Work".to_owned(),
            colour: String::new(),
            shut: false,
        };
        store
            .save_groups(1, made.id, std::slice::from_ref(&group))
            .unwrap();
        assert_eq!(store.saved_groups(1, made.id).unwrap(), [group]);
    }

    #[test]
    fn a_site_says_whether_it_is_a_favourite_and_a_store_from_before_has_none() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        let mut tabs = three();
        tabs[0].home = "https://example.com/".to_owned();
        tabs[0].name = "Example".to_owned();
        tabs[0].favourite = true;
        tabs[1].home = "https://example.org/".to_owned();
        tabs[1].name = "Another".to_owned();
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        drop(store);

        // After a restart, as they were: the one that is, and the one that is not.
        let store = Store::open(&path).unwrap();
        let kept = store.saved_tabs(1, space).unwrap();
        assert_eq!(
            kept.iter().map(|tab| tab.favourite).collect::<Vec<_>>(),
            [true, false, false]
        );
        drop(store);

        // The same store put back to version 11, what 041 left: its tabs and Sites are
        // as they were, and none is a Favourite.
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch(
            "ALTER TABLE tab DROP COLUMN split_share; DROP TABLE login_set_gone; DROP TABLE link_rule; ALTER TABLE tab DROP COLUMN split_place; ALTER TABLE tab DROP COLUMN split; DROP TABLE guard_list; DROP TABLE site_guard; ALTER TABLE tab DROP COLUMN state_id; DROP TABLE tab_state; ALTER TABLE space DROP COLUMN icon; DROP INDEX archive_space; DROP TABLE archive; ALTER TABLE tab DROP COLUMN shown_at; ALTER TABLE space DROP COLUMN tidy_after; DROP TABLE icon; ALTER TABLE tab DROP COLUMN favourite; PRAGMA user_version = 11;",
        )
        .unwrap();
        drop(old);
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        tabs[0].favourite = false;
        // With the keys the store's migration gives the Sites (113).
        tabs[0].site_key = 1;
        tabs[1].site_key = 2;
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        // And one can be kept in it now.
        tabs[1].favourite = true;
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
    }

    #[test]
    fn a_tab_of_a_split_keeps_its_share_and_a_store_from_before_has_none() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        // The first and the second are shown together (084), and share the
        // width 650 to 350 (092).
        let mut tabs = three();
        (tabs[0].split, tabs[0].split_place, tabs[0].split_share) = (1, 1, 650);
        (tabs[1].split, tabs[1].split_place, tabs[1].split_share) = (1, 2, 350);
        store.save_tabs(1, space, &tabs).unwrap();
        drop(store);

        // After a restart, as they were.
        let store = Store::open(&path).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        drop(store);

        // The same store put back to version 22, what 091 left: its splits
        // are as they were, and no tab of them has a share.
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch("ALTER TABLE tab DROP COLUMN split_share; PRAGMA user_version = 22;")
            .unwrap();
        drop(old);
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        for tab in &mut tabs {
            tab.split_share = 0;
        }
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        // And a share can be kept in it now.
        (tabs[0].split_share, tabs[1].split_share) = (500, 500);
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
    }

    #[test]
    fn a_tab_says_which_split_it_is_of_and_a_store_from_before_has_none() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let space = store.default_space(MINE, Timestamp(1)).unwrap().id;
        // The first and the third are shown together (084), the third drawn
        // first.
        let mut tabs = three();
        (tabs[0].split, tabs[0].split_place) = (1, 2);
        (tabs[2].split, tabs[2].split_place) = (1, 1);
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        drop(store);

        // After a restart, as they were.
        let store = Store::open(&path).unwrap();
        let kept = store.saved_tabs(1, space).unwrap();
        assert_eq!(
            kept.iter()
                .map(|tab| (tab.split, tab.split_place))
                .collect::<Vec<_>>(),
            [(1, 2), (0, 0), (1, 1)]
        );
        drop(store);

        // The same store put back to version 19, what 081 left: its tabs are
        // as they were, and none is of a split.
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch(
            "ALTER TABLE tab DROP COLUMN split_share; DROP TABLE login_set_gone; DROP TABLE link_rule; ALTER TABLE tab DROP COLUMN split_place; ALTER TABLE tab DROP COLUMN split; PRAGMA user_version = 19;",
        )
        .unwrap();
        drop(old);
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        for tab in &mut tabs {
            (tab.split, tab.split_place) = (0, 0);
        }
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
        // And a split can be kept in it now.
        (tabs[1].split, tabs[1].split_place) = (1, 1);
        (tabs[2].split, tabs[2].split_place) = (1, 2);
        store.save_tabs(1, space, &tabs).unwrap();
        assert_eq!(store.saved_tabs(1, space).unwrap(), tabs);
    }
}
