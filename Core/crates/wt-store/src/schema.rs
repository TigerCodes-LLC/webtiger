//! The schema and its migrations. `PRAGMA user_version` holds the version;
//! each migration runs in one transaction with the version bump, so a
//! failure leaves the database at the version it had.
//!
//! A migration is never edited once it has shipped: a change is a new one.

use rusqlite::Connection;

use crate::StoreError;

/// The version this build's store is at.
pub const SCHEMA_VERSION: u32 = 26;

/// The migrations, in order: `MIGRATIONS[n]` takes version `n` to `n + 1`.
const MIGRATIONS: [&str; SCHEMA_VERSION as usize] = [
    // 1 (W0): identities and Spaces. Many Spaces may share one login set
    // (WT-D9), which the schema says from the first version.
    "CREATE TABLE login_set (
         id BLOB PRIMARY KEY NOT NULL CHECK (length(id) = 16),
         created_at INTEGER NOT NULL
     ) STRICT, WITHOUT ROWID;
     CREATE TABLE space (
         id INTEGER PRIMARY KEY,
         name TEXT NOT NULL,
         position INTEGER NOT NULL,
         login_set_id BLOB NOT NULL REFERENCES login_set (id),
         created_at INTEGER NOT NULL
     ) STRICT;
     CREATE INDEX space_login_set ON space (login_set_id);",
    // 2 (W1, 008): history. A visit names its login set, so a private one,
    // which has no row, can have none. Ids are never used twice: newest
    // first is by id, and a visit that was forgotten names nothing after.
    // The words of a visit's address and title are indexed beside it, kept
    // in step by triggers, and the index forgets what a row forgets.
    "CREATE TABLE visit (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         login_set_id BLOB NOT NULL REFERENCES login_set (id),
         url TEXT NOT NULL,
         title TEXT NOT NULL,
         visited_at INTEGER NOT NULL
     ) STRICT;
     CREATE INDEX visit_login_set ON visit (login_set_id, id);
     CREATE VIRTUAL TABLE visit_text USING fts5 (
         url, title,
         content = 'visit', content_rowid = 'id',
         tokenize = 'unicode61 remove_diacritics 2'
     );
     INSERT INTO visit_text (visit_text, rank) VALUES ('secure-delete', 1);
     CREATE TRIGGER visit_text_insert AFTER INSERT ON visit BEGIN
         INSERT INTO visit_text (rowid, url, title) VALUES (new.id, new.url, new.title);
     END;
     CREATE TRIGGER visit_text_delete AFTER DELETE ON visit BEGIN
         INSERT INTO visit_text (visit_text, rowid, url, title)
         VALUES ('delete', old.id, old.url, old.title);
     END;
     CREATE TRIGGER visit_text_update AFTER UPDATE OF url, title ON visit BEGIN
         INSERT INTO visit_text (visit_text, rowid, url, title)
         VALUES ('delete', old.id, old.url, old.title);
         INSERT INTO visit_text (rowid, url, title) VALUES (new.id, new.url, new.title);
     END;",
    // 3 (W1, 009): the tabs a Space's window had, so that they come back.
    // The table 000 §5.6 names, with the columns that need it so far.
    "CREATE TABLE tab (
         space_id INTEGER NOT NULL REFERENCES space (id),
         position INTEGER NOT NULL,
         url TEXT NOT NULL,
         title TEXT NOT NULL,
         front INTEGER NOT NULL CHECK (front IN (0, 1)),
         PRIMARY KEY (space_id, position)
     ) STRICT, WITHOUT ROWID;",
    // 4 (W1, 012): what a site is remembered by, in a login set: its zoom,
    // so far. The table 000 §5.6 names, with the one column that needs it.
    // A site at 100% has no row.
    "CREATE TABLE site_setting (
         login_set_id BLOB NOT NULL REFERENCES login_set (id),
         site TEXT NOT NULL,
         zoom INTEGER NOT NULL CHECK (zoom BETWEEN 25 AND 500),
         PRIMARY KEY (login_set_id, site)
     ) STRICT, WITHOUT ROWID;",
    // 5 (W1, 013): what was downloaded, per login set. The table 000 §5.6
    // names. Ids are never used twice, as a visit's are not: newest first is
    // by id. How far a download has got is not here: it changes many times
    // a second and means nothing after a quit. `state` is 'coming',
    // 'finished', or the code it failed with.
    "CREATE TABLE download (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         login_set_id BLOB NOT NULL REFERENCES login_set (id),
         url TEXT NOT NULL,
         file_name TEXT NOT NULL,
         mime_type TEXT NOT NULL,
         total_bytes INTEGER NOT NULL,
         state TEXT NOT NULL,
         started_at INTEGER NOT NULL,
         ended_at INTEGER
     ) STRICT;
     CREATE INDEX download_login_set ON download (login_set_id, id);",
    // 6 (W1, 014): what an origin was allowed to use, in a login set: a row
    // for each kind (the camera, the microphone, the location). By origin
    // and not by site: what one of a site's names was allowed, another was
    // not. Only 'allow' is written so far.
    "CREATE TABLE site_permission (
         login_set_id BLOB NOT NULL REFERENCES login_set (id),
         origin TEXT NOT NULL,
         kind TEXT NOT NULL,
         verdict TEXT NOT NULL CHECK (verdict IN ('allow', 'refuse')),
         PRIMARY KEY (login_set_id, origin, kind)
     ) STRICT, WITHOUT ROWID;",
    // 7 (W1, 020): the app's own settings, each a name and a value. They
    // are the whole app's: no login set and no Space has its own. Where
    // searches go is the first.
    "CREATE TABLE setting (
         key TEXT PRIMARY KEY NOT NULL,
         value TEXT NOT NULL
     ) STRICT, WITHOUT ROWID;",
    // 8 (W2, 025): a Space's colour, by the core's name for it. Empty: none,
    // which is what every Space from before has.
    "ALTER TABLE space ADD COLUMN colour TEXT NOT NULL DEFAULT '';",
    // 9 (W1, 033): the journal, in its first form. What the person did to
    // organise their browsing, written before it is done, so that it can
    // be undone. The table 000 §5.6 names, with the columns its one kind
    // of entry needs so far: a tab that was closed, by the Space it was
    // in, its place in the row, its address and its title. Ids are never
    // used twice: the newest entry is the one with the largest.
    "CREATE TABLE journal (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         at INTEGER NOT NULL,
         kind TEXT NOT NULL CHECK (kind IN ('tab.closed')),
         space_id INTEGER NOT NULL REFERENCES space (id),
         position INTEGER NOT NULL CHECK (position >= 0),
         url TEXT NOT NULL,
         title TEXT NOT NULL
     ) STRICT;
     CREATE INDEX journal_space ON journal (space_id, id);",
    // 10 (W2, 039): a tab that is kept is a Site, and a Site has a home, the
    // address it was kept at, and a name, the title it was kept with. A tab
    // that is no Site has neither. (The tree 000 §5.6 names, `node`, comes
    // with Groups: until a Site has a parent its place is its place in its
    // row.)
    "ALTER TABLE tab ADD COLUMN site_home TEXT NOT NULL DEFAULT '';
     ALTER TABLE tab ADD COLUMN site_name TEXT NOT NULL DEFAULT '';",
    // 11 (W2, 041): Groups. The table 000 §5.6 names, with the one kind of
    // node there is so far and the columns it needs: a Space's Groups by
    // their place, each with its name, its colour or none, and whether it
    // is shut. A Site says which Group it is in by that Group's place,
    // counted from one; nought is none.
    "CREATE TABLE node (
         space_id INTEGER NOT NULL REFERENCES space (id),
         position INTEGER NOT NULL CHECK (position >= 0),
         kind TEXT NOT NULL CHECK (kind IN ('group')),
         name TEXT NOT NULL,
         colour TEXT NOT NULL,
         shut INTEGER NOT NULL CHECK (shut IN (0, 1)),
         PRIMARY KEY (space_id, position)
     ) STRICT, WITHOUT ROWID;
     ALTER TABLE tab ADD COLUMN site_group INTEGER NOT NULL DEFAULT 0;",
    // 12 (W2, 042): Favourites. A Site says whether it is one of its row's.
    "ALTER TABLE tab ADD COLUMN favourite INTEGER NOT NULL DEFAULT 0;",
    // 13 (W2, 046): a site's icon. One picture for a host in a login set,
    // as the bytes it came as, and when a tab last showed it: the ones used
    // most lately are kept. (A table with a row number: its rows are larger
    // than a table without one is good for.)
    "CREATE TABLE icon (
         id INTEGER PRIMARY KEY,
         login_set_id BLOB NOT NULL REFERENCES login_set (id),
         host TEXT NOT NULL CHECK (host <> ''),
         png BLOB NOT NULL CHECK (length(png) BETWEEN 1 AND 65536),
         used_at INTEGER NOT NULL,
         UNIQUE (login_set_id, host)
     ) STRICT;
     CREATE INDEX icon_used ON icon (used_at);",
    // 14 (W2, 049): tidying. Each Space's time, in seconds, after which a
    // tab that is no Site and has not been in front is tidied (0: never);
    // when each saved tab was last in front, so that a quit does not start
    // every tab's time again; and the Archive, where a tidied tab is listed
    // by its Space until it is brought back or forgotten. Ids are never used
    // twice: newest first is by id.
    "ALTER TABLE space ADD COLUMN tidy_after INTEGER NOT NULL DEFAULT 0 CHECK (tidy_after >= 0);
     ALTER TABLE tab ADD COLUMN shown_at INTEGER NOT NULL DEFAULT 0;
     CREATE TABLE archive (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         space_id INTEGER NOT NULL REFERENCES space (id),
         url TEXT NOT NULL CHECK (url <> ''),
         title TEXT NOT NULL,
         tidied_at INTEGER NOT NULL
     ) STRICT;
     CREATE INDEX archive_space ON archive (space_id, id);",
    // 15 (W2, 050): a Space's icon, an emoji of the core's list; empty for
    // none, which is what every Space there was has.
    "ALTER TABLE space ADD COLUMN icon TEXT NOT NULL DEFAULT '';",
    // 16 (W3, 051): a tab's kept state. What an engine saved of a web view,
    // with the engine it is of; and the state a saved tab names (0: none).
    // Ids are never used twice.
    "CREATE TABLE tab_state (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         engine INTEGER NOT NULL,
         state BLOB NOT NULL
     ) STRICT;
     ALTER TABLE tab ADD COLUMN state_id INTEGER NOT NULL DEFAULT 0;",
    // 17 (W3, 059): the picture of a sleeping tab's page, with its state: a
    // JPEG and its size in pixels. NULL, and nought by nought, for a state
    // with none: which is every state there was.
    "ALTER TABLE tab_state ADD COLUMN picture BLOB;
     ALTER TABLE tab_state ADD COLUMN picture_width INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE tab_state ADD COLUMN picture_height INTEGER NOT NULL DEFAULT 0;",
    // 18 (W4, 067): Guard's switch for a site, in a login set: on (1) or
    // off (0). A site that says nothing has no row, which is every site
    // there was.
    "CREATE TABLE site_guard (
         login_set_id BLOB NOT NULL REFERENCES login_set (id),
         site TEXT NOT NULL,
         guard INTEGER NOT NULL CHECK (guard IN (0, 1)),
         PRIMARY KEY (login_set_id, site)
     ) STRICT, WITHOUT ROWID;",
    // 19 (W4, 081): the lists of rules a person added to Guard. Each is an
    // address, never there twice; the text last fetched from it (empty until
    // it has arrived); what the list calls itself; whether it is on; what
    // the last answer said of itself, for asking only for what has changed;
    // when it last arrived and when it was last asked for, in milliseconds
    // (nought: never); and the code of what went wrong at the last try. Its
    // number is never used twice.
    "CREATE TABLE guard_list (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         address TEXT NOT NULL UNIQUE,
         title TEXT NOT NULL DEFAULT '',
         text TEXT NOT NULL DEFAULT '',
         is_on INTEGER NOT NULL DEFAULT 1 CHECK (is_on IN (0, 1)),
         etag TEXT NOT NULL DEFAULT '',
         last_modified TEXT NOT NULL DEFAULT '',
         fetched_at INTEGER NOT NULL DEFAULT 0,
         tried_at INTEGER NOT NULL DEFAULT 0,
         error TEXT NOT NULL DEFAULT '',
         added_at INTEGER NOT NULL
     ) STRICT;",
    // 20 (W5, 084): split view. A saved tab says which split of its row it
    // is of, by that split's place among the row's, counted from one, and
    // where it is drawn in it, counted from one. Nought and nought for a
    // tab of none, which is every tab there was.
    "ALTER TABLE tab ADD COLUMN split INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE tab ADD COLUMN split_place INTEGER NOT NULL DEFAULT 0;",
    // 21 (W7, 087): link rules. What a rule looks for in an address that
    // comes from another app, how (1: the address has it in it; 2: the
    // address is it), and the Space such an address opens in. They are
    // tried in the order of their numbers, which are never used twice. One
    // rule is never there twice.
    "CREATE TABLE link_rule (
         id INTEGER PRIMARY KEY AUTOINCREMENT,
         pattern TEXT NOT NULL CHECK (pattern <> ''),
         how INTEGER NOT NULL CHECK (how IN (1, 2)),
         space_id INTEGER NOT NULL REFERENCES space (id),
         UNIQUE (pattern, how, space_id)
     ) STRICT;",
    // 22 (W2, 088): deleting a Space. The login sets that went with their
    // Spaces, and whose stores the engines have still to delete: each is
    // here until a shell says its engines have. It is no row of `login_set`
    // any more, and no Space has it.
    "CREATE TABLE login_set_gone (
         id BLOB PRIMARY KEY NOT NULL CHECK (length(id) = 16)
     ) STRICT, WITHOUT ROWID;",
    // 23 (W5, 092): a divider that moves. A saved tab of a split says its
    // share of the split's width, in thousandths. Nought, which every tab
    // there was says, is an even share.
    "ALTER TABLE tab ADD COLUMN split_share INTEGER NOT NULL DEFAULT 0;",
    // 24 (W5, 096): every window kept. The kept windows, each by a key that
    // orders them and names its tabs and Groups, with the Space it shows
    // (nought for none known); the tabs and the Groups say which window's
    // they are, by its key. What there was is the first window's, with the
    // Space the one window showed, until now a setting.
    "CREATE TABLE kept_window (
         window INTEGER PRIMARY KEY CHECK (window >= 1),
         space_id INTEGER NOT NULL DEFAULT 0
     ) STRICT;
     INSERT INTO kept_window (window, space_id)
         SELECT 1, COALESCE((SELECT CAST(value AS INTEGER) FROM setting WHERE key = 'session.space'), 0)
         WHERE EXISTS (SELECT 1 FROM tab) OR EXISTS (SELECT 1 FROM setting WHERE key = 'session.space');
     DELETE FROM setting WHERE key = 'session.space';
     CREATE TABLE kept_tab (
         window INTEGER NOT NULL CHECK (window >= 1),
         space_id INTEGER NOT NULL REFERENCES space (id),
         position INTEGER NOT NULL,
         url TEXT NOT NULL,
         title TEXT NOT NULL,
         front INTEGER NOT NULL CHECK (front IN (0, 1)),
         site_home TEXT NOT NULL DEFAULT '',
         site_name TEXT NOT NULL DEFAULT '',
         site_group INTEGER NOT NULL DEFAULT 0,
         favourite INTEGER NOT NULL DEFAULT 0,
         shown_at INTEGER NOT NULL DEFAULT 0,
         state_id INTEGER NOT NULL DEFAULT 0,
         split INTEGER NOT NULL DEFAULT 0,
         split_place INTEGER NOT NULL DEFAULT 0,
         split_share INTEGER NOT NULL DEFAULT 0,
         PRIMARY KEY (window, space_id, position)
     ) STRICT, WITHOUT ROWID;
     INSERT INTO kept_tab (window, space_id, position, url, title, front, site_home, site_name, site_group, favourite, shown_at, state_id, split, split_place, split_share)
         SELECT 1, space_id, position, url, title, front, site_home, site_name, site_group, favourite, shown_at, state_id, split, split_place, split_share FROM tab;
     DROP TABLE tab;
     ALTER TABLE kept_tab RENAME TO tab;
     CREATE TABLE kept_node (
         window INTEGER NOT NULL CHECK (window >= 1),
         space_id INTEGER NOT NULL REFERENCES space (id),
         position INTEGER NOT NULL CHECK (position >= 0),
         kind TEXT NOT NULL CHECK (kind IN ('group')),
         name TEXT NOT NULL,
         colour TEXT NOT NULL,
         shut INTEGER NOT NULL CHECK (shut IN (0, 1)),
         PRIMARY KEY (window, space_id, position)
     ) STRICT, WITHOUT ROWID;
     INSERT INTO kept_node (window, space_id, position, kind, name, colour, shut)
         SELECT 1, space_id, position, kind, name, colour, shut FROM node;
     DROP TABLE node;
     ALTER TABLE kept_node RENAME TO node;",
    // 25 (W7, 113): a Site's key. A Site is named outside the app by a
    // number of the core's that it keeps for as long as it is a Site, and
    // that no other Site is ever given: each Site there is has one, from
    // one, in the order of the windows, of their Spaces' numbers and of
    // their rows, and the setting that remembers the largest a Site has had
    // has the largest of them. Nought for a tab that is no Site.
    "ALTER TABLE tab ADD COLUMN site_key INTEGER NOT NULL DEFAULT 0;
     UPDATE tab SET site_key = (
         SELECT COUNT(*) FROM tab AS before
         WHERE before.site_home <> ''
           AND (before.window, before.space_id, before.position)
               <= (tab.window, tab.space_id, tab.position))
     WHERE site_home <> '';
     INSERT INTO setting (key, value)
         SELECT 'site.last', CAST(largest AS TEXT)
         FROM (SELECT MAX(site_key) AS largest FROM tab)
         WHERE largest > 0
         ON CONFLICT (key) DO UPDATE SET value =
             CAST(MAX(CAST(value AS INTEGER), CAST(excluded.value AS INTEGER)) AS TEXT);",
    // 26 (W8, 114): the plugins a person has loaded, each by its manifest's
    // id: the manifest and the script as they were loaded, what was read
    // from the manifest (so that the core reads no JSON as it starts), the
    // permissions granted, by a space, whether it is on, and what went
    // wrong last, as a code ('' for nothing). A script is up to a megabyte:
    // the table keeps its rowid. Each plugin's commands, in the manifest's
    // order, go with it.
    "CREATE TABLE plugin (
         id TEXT PRIMARY KEY NOT NULL,
         name TEXT NOT NULL,
         version TEXT NOT NULL,
         description TEXT NOT NULL,
         manifest TEXT NOT NULL,
         script TEXT NOT NULL,
         granted TEXT NOT NULL,
         switched_on INTEGER NOT NULL CHECK (switched_on IN (0, 1)),
         loaded_at INTEGER NOT NULL,
         went_wrong TEXT NOT NULL
     ) STRICT;
     CREATE TABLE plugin_command (
         plugin_id TEXT NOT NULL REFERENCES plugin (id) ON DELETE CASCADE,
         position INTEGER NOT NULL CHECK (position >= 0),
         id TEXT NOT NULL,
         title TEXT NOT NULL,
         PRIMARY KEY (plugin_id, id)
     ) STRICT, WITHOUT ROWID;",
];

/// For a test that makes a store of an older version from one of this
/// version (096): undoes migration 24, whose key on the tabs and Groups
/// cannot be dropped as a column is. The first window's are what there was.
/// Migration 25 goes with it: the tabs are made again without a Site's key
/// (113), and the largest key there has been is forgotten. And migration 26:
/// the plugins' tables go (114).
#[cfg(test)]
pub(crate) fn undo_24(old: &Connection) {
    old.execute_batch(UNDO_24).unwrap();
}

/// For a test that makes a store of version 25 or older from one of this
/// version: undoes migration 26, whose tables of plugins (114) go.
#[cfg(test)]
pub(crate) fn undo_26(old: &Connection) {
    old.execute_batch("DROP TABLE plugin_command; DROP TABLE plugin;")
        .unwrap();
}

#[cfg(test)]
const UNDO_24: &str = "CREATE TABLE tab_23 (
         space_id INTEGER NOT NULL REFERENCES space (id),
         position INTEGER NOT NULL,
         url TEXT NOT NULL,
         title TEXT NOT NULL,
         front INTEGER NOT NULL CHECK (front IN (0, 1)),
         site_home TEXT NOT NULL DEFAULT '',
         site_name TEXT NOT NULL DEFAULT '',
         site_group INTEGER NOT NULL DEFAULT 0,
         favourite INTEGER NOT NULL DEFAULT 0,
         shown_at INTEGER NOT NULL DEFAULT 0,
         state_id INTEGER NOT NULL DEFAULT 0,
         split INTEGER NOT NULL DEFAULT 0,
         split_place INTEGER NOT NULL DEFAULT 0,
         split_share INTEGER NOT NULL DEFAULT 0,
         PRIMARY KEY (space_id, position)
     ) STRICT, WITHOUT ROWID;
     INSERT INTO tab_23 SELECT space_id, position, url, title, front, site_home, site_name, site_group, favourite, shown_at, state_id, split, split_place, split_share FROM tab WHERE window = 1;
     DROP TABLE tab;
     ALTER TABLE tab_23 RENAME TO tab;
     CREATE TABLE node_23 (
         space_id INTEGER NOT NULL REFERENCES space (id),
         position INTEGER NOT NULL CHECK (position >= 0),
         kind TEXT NOT NULL CHECK (kind IN ('group')),
         name TEXT NOT NULL,
         colour TEXT NOT NULL,
         shut INTEGER NOT NULL CHECK (shut IN (0, 1)),
         PRIMARY KEY (space_id, position)
     ) STRICT, WITHOUT ROWID;
     INSERT INTO node_23 SELECT space_id, position, kind, name, colour, shut FROM node WHERE window = 1;
     DROP TABLE node;
     ALTER TABLE node_23 RENAME TO node;
     INSERT INTO setting (key, value) SELECT 'session.space', CAST(space_id AS TEXT) FROM kept_window WHERE window = 1 AND space_id <> 0;
     DROP TABLE kept_window;
     DELETE FROM setting WHERE key = 'site.last';
     DROP TABLE plugin_command;
     DROP TABLE plugin; ";

pub(crate) fn version(connection: &Connection) -> Result<u32, StoreError> {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|_| StoreError::Query)
}

pub(crate) fn migrate(connection: &mut Connection) -> Result<(), StoreError> {
    let at = version(connection)?;
    if at > SCHEMA_VERSION {
        return Err(StoreError::Newer);
    }
    for (index, sql) in MIGRATIONS.iter().enumerate() {
        let target = u32::try_from(index + 1).map_err(|_| StoreError::Migrate)?;
        if target <= at {
            continue;
        }
        let transaction = connection.transaction().map_err(|_| StoreError::Migrate)?;
        transaction
            .execute_batch(sql)
            .map_err(|_| StoreError::Migrate)?;
        transaction
            .pragma_update(None, "user_version", target)
            .map_err(|_| StoreError::Migrate)?;
        transaction.commit().map_err(|_| StoreError::Migrate)?;
    }
    Ok(())
}
