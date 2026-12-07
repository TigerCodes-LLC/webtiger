//! Importing from Firefox (102): its bookmarks.
//!
//! Reads Firefox's own folder, and of it only the list of its profiles
//! (`profiles.ini`) and, in each profile, the database Firefox keeps its
//! bookmarks in (`places.sqlite`). Nothing of the folder is written. Firefox
//! keeps that database in SQLite's write-ahead mode, where what it changed
//! lately may still be in the file beside it (`places.sqlite-wal`), and
//! SQLite writes beside any database it opens, even only to read it: so the
//! two files are copied into a folder of the importer's own, which only the
//! person can read, and the copy is read and removed. Of it only the
//! bookmarks and their addresses are read: never the history, and nothing
//! else of the profile (its cookies, passwords and sessions are in files of
//! their own, which are not opened).
//!
//! Each profile that has bookmarks is a Space with logins of its own: its
//! bookmarks toolbar is the Space's Sites, in order, each folder a Group;
//! the bookmarks menu, the other bookmarks and the mobile bookmarks are a
//! Group each. Firefox keeps no names for those three (it puts words on them
//! as it shows them), and nothing here makes a word of its own: whoever runs
//! the importer names them ([`Names`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use crate::arc::json::{self, Notes};
use crate::{ImportError, LoginSet, Node, Portable, Space};

/// The deepest a folder is read: real bookmarks are shallow, and a file
/// meddled with may not be.
const MAX_DEPTH: usize = 32;

/// The most of a profile's database that is copied, with its write-ahead
/// file: it holds the history as well as the bookmarks, and is far smaller
/// than this in use.
const MAX_PLACES: u64 = 1 << 30;

/// The largest list of profiles read: Firefox's is a few lines.
const MAX_PROFILES: u64 = 1 << 20;

/// The roots of the bookmarks, by the identifiers Firefox gives them. Their
/// titles are not names: Firefox stores `toolbar`, `menu` and the like.
const TOOLBAR: &str = "toolbar_____";
const MENU: &str = "menu________";
const UNFILED: &str = "unfiled_____";
const MOBILE: &str = "mobile______";

/// A row's kind, as Firefox numbers them.
const BOOKMARK: i64 = 1;
const FOLDER: i64 = 2;
const SEPARATOR: i64 = 3;

/// Microseconds after 1970 of the year 3000: a later time is none.
const YEAR_3000_MICROS: i64 = 32_503_680_000_000_000;

/// The names of the Groups Firefox keeps no names for, in the words of
/// whoever runs the importer.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// The bookmarks menu.
    pub menu: &'a str,
    /// The other bookmarks, which Firefox keeps as "unfiled".
    pub unfiled: &'a str,
    /// The bookmarks from Firefox on a phone.
    pub mobile: &'a str,
}

/// Where Firefox keeps its profiles on this machine, when it is there.
#[must_use]
pub fn default_folder() -> Option<PathBuf> {
    default_candidate().filter(|path| path.is_dir())
}

#[cfg(target_os = "macos")]
fn default_candidate() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(
        home.join("Library")
            .join("Application Support")
            .join("Firefox"),
    )
}

#[cfg(target_os = "windows")]
fn default_candidate() -> Option<PathBuf> {
    let roaming = PathBuf::from(std::env::var_os("APPDATA")?);
    Some(roaming.join("Mozilla").join("Firefox"))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn default_candidate() -> Option<PathBuf> {
    None
}

/// A profile to read: its folder, and its name.
struct Profile {
    folder: PathBuf,
    name: String,
}

/// Reads Firefox's folder into a portable file: each profile that has
/// bookmarks a Space.
///
/// # Errors
/// `firefox.folder_missing` when there is no such folder;
/// `firefox.no_bookmarks` when no profile has bookmarks that can be read. A
/// profile whose database cannot be read is a note, not an error.
pub fn import(folder: &Path, names: &Names<'_>) -> Result<Portable, ImportError> {
    import_copying_into(folder, names, &std::env::temp_dir())
}

/// [`import`], with each profile's database copied into a folder made
/// within `scratch`.
fn import_copying_into(
    folder: &Path,
    names: &Names<'_>,
    scratch: &Path,
) -> Result<Portable, ImportError> {
    if !folder.is_dir() {
        return Err(ImportError::new("firefox.folder_missing"));
    }
    let mut notes = Notes::default();
    let mut file = Portable::new("firefox");
    for profile in profiles(folder, &mut notes) {
        let sites = read_places(&profile.folder, scratch, &mut notes)
            .map(|rows| bookmarks(&rows, names, &mut notes))
            .unwrap_or_default();
        if sites.is_empty() {
            notes.add("firefox.profile_empty");
            continue;
        }
        let key = format!("profile-{}", file.login_sets.len() + 1);
        file.login_sets.push(LoginSet {
            key: key.clone(),
            name: profile.name.clone(),
        });
        file.spaces.push(Space {
            name: profile.name,
            icon: None,
            colour: None,
            login_set: key,
            favourites: Vec::new(),
            sites,
            tabs: Vec::new(),
        });
    }
    if file.spaces.is_empty() {
        return Err(ImportError::new("firefox.no_bookmarks"));
    }
    file.notes = notes.into_notes();
    Ok(file)
}

/// Firefox's profiles, as its list has them: `[Profile0]`, `[Profile1]` and
/// on, to the first that is not there, as Firefox reads it. Where there is no
/// list and the folder given is itself a profile's, that one.
fn profiles(folder: &Path, notes: &mut Notes) -> Vec<Profile> {
    let list = folder.join("profiles.ini");
    let text = match std::fs::metadata(&list) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if folder.join("places.sqlite").is_file() {
                return vec![Profile {
                    folder: folder.to_path_buf(),
                    name: folder_name(folder),
                }];
            }
            return Vec::new();
        }
        Ok(metadata) if metadata.is_file() && metadata.len() <= MAX_PROFILES => {
            std::fs::read(&list).ok()
        }
        Ok(_) | Err(_) => None,
    };
    let Some(text) = text else {
        notes.add("firefox.profiles_unreadable");
        return Vec::new();
    };
    let sections = sections(&String::from_utf8_lossy(&text));
    let mut found = Vec::new();
    for number in 0..sections.len() {
        // Firefox stops at the first profile without `IsRelative`.
        let Some(section) = sections.get(&format!("Profile{number}")) else {
            break;
        };
        let Some(relative) = section.get("IsRelative") else {
            break;
        };
        let Some(path) = section.get("Path").filter(|path| !path.is_empty()) else {
            notes.add("firefox.profile_malformed");
            continue;
        };
        let place = if relative == "1" {
            within(folder, path)
        } else {
            Some(PathBuf::from(path))
        };
        let Some(place) = place else {
            notes.add("firefox.profile_outside");
            continue;
        };
        let name = section
            .get("Name")
            .filter(|name| !name.is_empty())
            .cloned()
            .unwrap_or_else(|| folder_name(&place));
        found.push(Profile {
            folder: place,
            name,
        });
    }
    found
}

/// The sections of an INI file, each with its keys and their values, as
/// Firefox writes `profiles.ini`: `[Section]` lines, `key=value` lines, and
/// lines that begin `;` or `#` said to be nothing. The first value of a key
/// is its value: Firefox writes each once. A line that begins `[` and is not
/// a section's name ends the section before it, so that what follows it is
/// given to no profile.
fn sections(text: &str) -> HashMap<String, HashMap<String, String>> {
    let mut found: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut current: Option<String> = None;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if line.starts_with('[') {
            current = line
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .map(|name| name.trim().to_owned());
            if let Some(name) = &current {
                found.entry(name.clone()).or_default();
            }
        } else if let (Some(section), Some((key, value))) = (&current, line.split_once('=')) {
            found
                .entry(section.clone())
                .or_default()
                .entry(key.trim().to_owned())
                .or_insert_with(|| value.trim().to_owned());
        }
    }
    found
}

/// A path Firefox's list gives as relative to its own folder, there; or
/// `None` where it would lead out of it.
fn within(folder: &Path, relative: &str) -> Option<PathBuf> {
    if relative.starts_with(['/', '\\']) {
        return None;
    }
    let mut place = folder.to_path_buf();
    let mut parts = 0;
    for part in relative.split(['/', '\\']) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." || part.contains([':', '\0']) {
            return None;
        }
        place.push(part);
        parts += 1;
    }
    (parts > 0).then_some(place)
}

fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A bookmark, a folder or a separator of a profile's: a row of
/// `moz_bookmarks`, with the address of its place.
struct Row {
    id: i64,
    kind: i64,
    parent: i64,
    title: String,
    /// Microseconds since 1970.
    added: Option<i64>,
    keyword: bool,
    guid: String,
    address: Option<String>,
}

/// A profile's bookmarks, read from a copy of its database, in the order
/// Firefox keeps them under each folder. `None`, with a note, where there is
/// a database and it cannot be read as Firefox's; and where there is none,
/// as a profile that was never opened has none.
fn read_places(profile: &Path, scratch: &Path, notes: &mut Notes) -> Option<Vec<Row>> {
    let database = profile.join("places.sqlite");
    let file = |path: &Path| std::fs::metadata(path).ok().filter(|meta| meta.is_file());
    let main = file(&database)?;
    let ahead = file(&profile.join("places.sqlite-wal"));
    if main
        .len()
        .saturating_add(ahead.map_or(0, |meta| meta.len()))
        > MAX_PLACES
    {
        notes.add("firefox.places_too_large");
        return None;
    }
    let rows = Copied::of(profile, scratch).and_then(|copy| rows(&copy.database()));
    if rows.is_none() {
        notes.add("firefox.places_unreadable");
    }
    rows
}

/// Every row of the bookmarks, by parent and then by position.
fn rows(database: &Path) -> Option<Vec<Row>> {
    // Read-only: the copy is the importer's own, and nothing is written to
    // it either; SQLite reads the write-ahead file beside it all the same.
    let connection = Connection::open_with_flags(
        database,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()?;
    let mut statement = connection
        .prepare(
            "SELECT b.id, b.type, b.parent, b.title, b.dateAdded, b.keyword_id, b.guid, p.url \
             FROM moz_bookmarks b LEFT JOIN moz_places p ON p.id = b.fk \
             ORDER BY b.parent, b.position, b.id",
        )
        .ok()?;
    let found = statement
        .query_map([], |row| {
            Ok(Row {
                id: row.get(0)?,
                kind: row.get::<_, Option<i64>>(1)?.unwrap_or_default(),
                parent: row.get::<_, Option<i64>>(2)?.unwrap_or_default(),
                title: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                added: row.get(4)?,
                keyword: row.get::<_, Option<i64>>(5)?.is_some(),
                guid: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
                address: row.get(7)?,
            })
        })
        .ok()?;
    found.collect::<Result<Vec<Row>, _>>().ok()
}

/// A copy of a profile's database and its write-ahead file, in a folder of
/// the importer's own, made new for it within `scratch`, which only the
/// person can read. The folder goes when the copy does.
struct Copied {
    folder: PathBuf,
}

impl Copied {
    fn of(profile: &Path, scratch: &Path) -> Option<Copied> {
        let id = wt_core::Uuid::random().ok()?;
        let folder = scratch.join(format!("webtiger-firefox-{id}"));
        let mut maker = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt as _;
            maker.mode(0o700);
        }
        // Made here and now, or not at all: a folder that is there already
        // is not this importer's.
        maker.create(&folder).ok()?;
        let copy = Copied { folder };
        std::fs::copy(profile.join("places.sqlite"), copy.database()).ok()?;
        let ahead = profile.join("places.sqlite-wal");
        if ahead.is_file() {
            std::fs::copy(ahead, copy.folder.join("places.sqlite-wal")).ok()?;
        }
        Some(copy)
    }

    fn database(&self) -> PathBuf {
        self.folder.join("places.sqlite")
    }
}

impl Drop for Copied {
    fn drop(&mut self) {
        // Nothing more can be done where it cannot be removed: it is in a
        // folder only the person can read, among the system's scratch files.
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// A profile's bookmarks as the portable file's rows: the bookmarks
/// toolbar's, then the bookmarks menu, the other bookmarks and the mobile
/// bookmarks a Group each, where there are any. The tags are not read.
fn bookmarks(rows: &[Row], names: &Names<'_>, notes: &mut Notes) -> Vec<Node> {
    let mut children: HashMap<i64, Vec<&Row>> = HashMap::new();
    for row in rows {
        children.entry(row.parent).or_default().push(row);
    }
    let root = |guid: &str| {
        rows.iter()
            .find(|row| row.guid == guid && row.kind == FOLDER)
            .map(|row| row.id)
    };
    let mut sites = root(TOOLBAR)
        .map(|toolbar| inside(toolbar, &children, 0, notes))
        .unwrap_or_default();
    for (guid, name) in [
        (MENU, names.menu),
        (UNFILED, names.unfiled),
        (MOBILE, names.mobile),
    ] {
        let Some(folder) = root(guid) else {
            continue;
        };
        let rows = inside(folder, &children, 0, notes);
        if !rows.is_empty() {
            sites.push(Node::Group {
                name: name.to_owned(),
                children: rows,
            });
        }
    }
    sites
}

/// A folder's rows as the portable file's: a bookmark of the web a Site, a
/// folder a Group of its own rows.
fn inside(
    folder: i64,
    children: &HashMap<i64, Vec<&Row>>,
    depth: usize,
    notes: &mut Notes,
) -> Vec<Node> {
    if depth >= MAX_DEPTH {
        notes.add("firefox.too_deep");
        return Vec::new();
    }
    let mut nodes = Vec::new();
    for row in children.get(&folder).into_iter().flatten() {
        match row.kind {
            BOOKMARK => match json::web_address(row.address.as_deref()) {
                Some(address) => {
                    if row.keyword {
                        notes.add("firefox.keyword");
                    }
                    nodes.push(Node::Site {
                        title: row.title.clone(),
                        address,
                        added_at: added_at(row.added),
                    });
                }
                None => notes.add("firefox.address_not_web"),
            },
            FOLDER => nodes.push(Node::Group {
                name: row.title.clone(),
                children: inside(row.id, children, depth + 1, notes),
            }),
            SEPARATOR => notes.add("firefox.separator"),
            _ => notes.add("firefox.row_unknown"),
        }
    }
    nodes
}

/// When a bookmark was made, as milliseconds since 1970: Firefox writes
/// microseconds since 1970.
fn added_at(micros: Option<i64>) -> Option<i64> {
    let micros = micros?;
    (0..YEAR_3000_MICROS)
        .contains(&micros)
        .then_some(micros / 1000)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test fails the way its assertions do"
)]
mod tests {
    use std::collections::BTreeMap;

    use rusqlite::params;

    use super::*;

    const NAMES: Names<'static> = Names {
        menu: "Bookmarks Menu",
        unfiled: "Other Bookmarks",
        mobile: "Mobile Bookmarks",
    };

    /// The tables of Firefox's that hold bookmarks and their places, and the
    /// origins its places refer to, with their columns as Firefox's source
    /// makes them (`nsPlacesTables.h`, read on 2026-12-06, and its origins
    /// on 2026-12-07). SQLite will not write a place while the table it
    /// refers to is not there.
    const TABLES: &str = "
        CREATE TABLE moz_origins (id INTEGER PRIMARY KEY, prefix TEXT NOT NULL, host TEXT NOT NULL,
            frecency INTEGER NOT NULL, recalc_frecency INTEGER NOT NULL DEFAULT 0,
            alt_frecency INTEGER, recalc_alt_frecency INTEGER NOT NULL DEFAULT 0,
            block_until_ms INTEGER, block_pages_until_ms INTEGER, UNIQUE (host, prefix));
        CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url LONGVARCHAR, title LONGVARCHAR,
            rev_host LONGVARCHAR, visit_count INTEGER DEFAULT 0, hidden INTEGER DEFAULT 0 NOT NULL,
            typed INTEGER DEFAULT 0 NOT NULL, frecency INTEGER DEFAULT -1 NOT NULL,
            last_visit_date INTEGER, guid TEXT, foreign_count INTEGER DEFAULT 0 NOT NULL,
            url_hash INTEGER DEFAULT 0 NOT NULL, description TEXT, preview_image_url TEXT,
            site_name TEXT, origin_id INTEGER REFERENCES moz_origins(id),
            recalc_frecency INTEGER NOT NULL DEFAULT 0, alt_frecency INTEGER,
            recalc_alt_frecency INTEGER NOT NULL DEFAULT 0);
        CREATE TABLE moz_bookmarks (id INTEGER PRIMARY KEY, type INTEGER, fk INTEGER DEFAULT NULL,
            parent INTEGER, position INTEGER, title LONGVARCHAR, keyword_id INTEGER,
            folder_type TEXT, dateAdded INTEGER, lastModified INTEGER, guid TEXT,
            syncStatus INTEGER NOT NULL DEFAULT 0, syncChangeCounter INTEGER NOT NULL DEFAULT 1);
    ";

    /// The roots as Firefox makes them in a new profile: id, parent, position,
    /// identifier and the title it stores.
    const ROOTS: [(i64, i64, i64, &str, &str); 6] = [
        (1, 0, 0, "root________", ""),
        (2, 1, 0, "menu________", "menu"),
        (3, 1, 1, "toolbar_____", "toolbar"),
        (4, 1, 2, "tags________", "tags"),
        (5, 1, 3, "unfiled_____", "unfiled"),
        (6, 1, 4, "mobile______", "mobile"),
    ];
    const MENU_ID: i64 = 2;
    const TOOLBAR_ID: i64 = 3;
    const TAGS_ID: i64 = 4;
    const UNFILED_ID: i64 = 5;
    const MOBILE_ID: i64 = 6;

    /// 18 June 2022, as Firefox writes a time: microseconds since 1970.
    const ADDED: i64 = 1_655_510_400_000_000;

    /// A profile's database written by the test, with Firefox's tables and
    /// roots: never a real one.
    struct Places {
        connection: Connection,
        next: i64,
    }

    impl Places {
        fn create(path: &Path) -> Places {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let connection = Connection::open(path).unwrap();
            connection.execute_batch(TABLES).unwrap();
            for (id, parent, position, guid, title) in ROOTS {
                connection
                    .execute(
                        "INSERT INTO moz_bookmarks (id, type, parent, position, title, guid, dateAdded) \
                         VALUES (?1, 2, ?2, ?3, ?4, ?5, ?6)",
                        params![id, parent, position, title, guid, ADDED],
                    )
                    .unwrap();
            }
            Places {
                connection,
                next: 100,
            }
        }

        /// A row of `moz_bookmarks`: its id.
        fn row(
            &mut self,
            kind: i64,
            parent: i64,
            position: i64,
            title: &str,
            place: Option<i64>,
        ) -> i64 {
            let id = self.next;
            self.next += 1;
            self.connection
                .execute(
                    "INSERT INTO moz_bookmarks (id, type, fk, parent, position, title, guid, dateAdded) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![id, kind, place, parent, position, title, format!("row{id:09}"), ADDED],
                )
                .unwrap();
            id
        }

        /// A place: an address, as Firefox keeps each once.
        fn place(&mut self, address: &str) -> i64 {
            let id = self.next;
            self.next += 1;
            self.connection
                .execute(
                    "INSERT INTO moz_places (id, url, guid) VALUES (?1, ?2, ?3)",
                    params![id, address, format!("plc{id:09}")],
                )
                .unwrap();
            id
        }

        fn bookmark(&mut self, folder: i64, position: i64, title: &str, address: &str) -> i64 {
            let place = self.place(address);
            self.row(BOOKMARK, folder, position, title, Some(place))
        }

        fn folder(&mut self, parent: i64, position: i64, title: &str) -> i64 {
            self.row(FOLDER, parent, position, title, None)
        }

        fn separator(&mut self, parent: i64, position: i64) {
            self.row(SEPARATOR, parent, position, "", None);
        }
    }

    /// Firefox's folder made by the test, never a real one, with this list of
    /// profiles.
    fn firefox(list: &str) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("profiles.ini"), list).unwrap();
        folder
    }

    /// A list of profiles as Firefox writes one: each named, at a path
    /// within its folder.
    fn listed(profiles: &[(&str, &str)]) -> String {
        let mut list = String::from("[General]\nStartWithLastProfile=1\nVersion=2\n\n");
        for (number, (name, path)) in profiles.iter().enumerate() {
            list.push_str(&format!(
                "[Profile{number}]\nName={name}\nIsRelative=1\nPath={path}\n\n"
            ));
        }
        list.push_str("[Install4F96D1932A9F858E]\nDefault=Profiles/one\nLocked=1\n");
        list
    }

    /// Imports `folder`, copying into a folder of the test's own, which is
    /// empty again after.
    fn read(folder: &Path) -> Result<Portable, ImportError> {
        let scratch = tempfile::tempdir().unwrap();
        let read = import_copying_into(folder, &NAMES, scratch.path());
        assert_eq!(
            std::fs::read_dir(scratch.path()).unwrap().count(),
            0,
            "the copy was removed"
        );
        read
    }

    fn site(title: &str, address: &str) -> Node {
        Node::Site {
            title: title.to_owned(),
            address: address.to_owned(),
            added_at: Some(ADDED / 1000),
        }
    }

    fn group(name: &str, children: Vec<Node>) -> Node {
        Node::Group {
            name: name.to_owned(),
            children,
        }
    }

    fn count(file: &Portable, code: &str) -> u64 {
        file.notes
            .iter()
            .find(|note| note.code == code)
            .map_or(0, |note| note.count)
    }

    /// Every file in a folder, with what it holds.
    fn contents(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        let mut waiting = vec![folder.to_path_buf()];
        while let Some(next) = waiting.pop() {
            for entry in std::fs::read_dir(&next).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    waiting.push(path);
                } else {
                    let name = path.strip_prefix(folder).unwrap().to_path_buf();
                    files.insert(name, std::fs::read(&path).unwrap());
                }
            }
        }
        files
    }

    #[test]
    fn a_profiles_bookmarks_are_a_space_its_toolbar_its_sites_and_the_others_a_group_each() {
        let firefox = firefox(&listed(&[("Personal", "Profiles/one")]));
        let mut places = Places::create(&firefox.path().join("Profiles/one/places.sqlite"));
        places.bookmark(TOOLBAR_ID, 0, "Mail", "https://mail.example.com/");
        let work = places.folder(TOOLBAR_ID, 1, "Work");
        places.bookmark(work, 0, "Board", "https://board.example.com/");
        let old = places.folder(work, 1, "Old");
        places.bookmark(old, 0, "Wiki", "https://wiki.example.com/");
        places.bookmark(MENU_ID, 0, "News", "https://news.example.com/");
        places.bookmark(UNFILED_ID, 0, "Shop", "https://shop.example.com/");
        places.bookmark(MOBILE_ID, 0, "Maps", "https://maps.example.com/");
        drop(places);

        let file = read(firefox.path()).unwrap();
        assert_eq!(file.source.app, "firefox");
        assert_eq!(file.spaces.len(), 1);
        let space = &file.spaces[0];
        assert_eq!(space.name, "Personal");
        assert_eq!(
            file.login_sets,
            [LoginSet {
                key: space.login_set.clone(),
                name: "Personal".to_owned(),
            }]
        );
        assert_eq!(
            space.sites,
            [
                site("Mail", "https://mail.example.com/"),
                group(
                    "Work",
                    vec![
                        site("Board", "https://board.example.com/"),
                        group("Old", vec![site("Wiki", "https://wiki.example.com/")]),
                    ]
                ),
                group(
                    "Bookmarks Menu",
                    vec![site("News", "https://news.example.com/")]
                ),
                group(
                    "Other Bookmarks",
                    vec![site("Shop", "https://shop.example.com/")]
                ),
                group(
                    "Mobile Bookmarks",
                    vec![site("Maps", "https://maps.example.com/")]
                ),
            ]
        );
        assert!(space.favourites.is_empty() && space.tabs.is_empty());
        assert!(file.notes.is_empty(), "{:?}", file.notes);
    }

    #[test]
    fn rows_come_in_firefoxs_order_and_not_the_order_they_were_written() {
        let firefox = firefox(&listed(&[("Personal", "Profiles/one")]));
        let mut places = Places::create(&firefox.path().join("Profiles/one/places.sqlite"));
        places.bookmark(TOOLBAR_ID, 2, "Third", "https://third.example.com/");
        places.bookmark(TOOLBAR_ID, 0, "First", "https://first.example.com/");
        places.bookmark(TOOLBAR_ID, 1, "Second", "https://second.example.com/");
        drop(places);
        let file = read(firefox.path()).unwrap();
        assert_eq!(
            file.spaces[0].sites,
            [
                site("First", "https://first.example.com/"),
                site("Second", "https://second.example.com/"),
                site("Third", "https://third.example.com/"),
            ]
        );
    }

    #[test]
    fn what_is_not_kept_is_counted_and_a_root_with_nothing_kept_is_no_group() {
        let firefox = firefox(&listed(&[("Personal", "Profiles/one")]));
        let mut places = Places::create(&firefox.path().join("Profiles/one/places.sqlite"));
        places.bookmark(TOOLBAR_ID, 0, "Mail", "https://mail.example.com/");
        // Firefox's own query of the pages most visited, a script, a file and
        // a page of Firefox's own: none of them the web.
        places.bookmark(TOOLBAR_ID, 1, "Most Visited", "place:sort=8&maxResults=10");
        places.bookmark(TOOLBAR_ID, 2, "Script", "javascript:alert(1)");
        places.bookmark(TOOLBAR_ID, 3, "Notes", "file:///Users/someone/notes.txt");
        places.bookmark(TOOLBAR_ID, 4, "Settings", "about:preferences");
        places.separator(TOOLBAR_ID, 5);
        let searched = places.bookmark(TOOLBAR_ID, 6, "Search", "https://search.example.com/?q=%s");
        places
            .connection
            .execute(
                "UPDATE moz_bookmarks SET keyword_id = 1 WHERE id = ?1",
                params![searched],
            )
            .unwrap();
        places.row(9, TOOLBAR_ID, 7, "Of a kind to come", None);
        // The bookmarks menu: a separator alone, which is no Group.
        places.separator(MENU_ID, 0);
        drop(places);

        let file = read(firefox.path()).unwrap();
        assert_eq!(
            file.spaces[0].sites,
            [
                site("Mail", "https://mail.example.com/"),
                site("Search", "https://search.example.com/?q=%s"),
            ]
        );
        assert_eq!(count(&file, "firefox.address_not_web"), 4);
        assert_eq!(count(&file, "firefox.separator"), 2);
        assert_eq!(count(&file, "firefox.keyword"), 1);
        assert_eq!(count(&file, "firefox.row_unknown"), 1);
        assert_eq!(file.notes.len(), 4, "{:?}", file.notes);
    }

    #[test]
    fn the_tags_are_not_read() {
        let firefox = firefox(&listed(&[("Personal", "Profiles/one")]));
        let mut places = Places::create(&firefox.path().join("Profiles/one/places.sqlite"));
        let mail = places.place("https://mail.example.com/");
        places.row(BOOKMARK, TOOLBAR_ID, 0, "Mail", Some(mail));
        // A tag is a folder under the tags' root, with a row for each place it
        // is given to.
        let tag = places.folder(TAGS_ID, 0, "work");
        places.row(BOOKMARK, tag, 0, "", Some(mail));
        drop(places);
        let file = read(firefox.path()).unwrap();
        assert_eq!(
            file.spaces[0].sites,
            [site("Mail", "https://mail.example.com/")]
        );
        assert!(file.notes.is_empty(), "{:?}", file.notes);
    }

    #[test]
    fn what_firefox_changed_lately_is_read_and_its_folder_is_as_it_was() {
        let firefox = firefox(&listed(&[("Personal", "Profiles/one")]));
        let profile = firefox.path().join("Profiles/one");
        let mut places = Places::create(&profile.join("places.sqlite"));
        places.bookmark(TOOLBAR_ID, 0, "Mail", "https://mail.example.com/");
        // As Firefox keeps it: in write-ahead mode, the file beside it folded in
        // when it has grown (a thousand pages), or when the last connection
        // closes. This one stays open, as Firefox keeps it while it runs.
        let mode: String = places
            .connection
            .query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
        places.bookmark(TOOLBAR_ID, 1, "News", "https://news.example.com/");
        assert!(profile.join("places.sqlite-wal").is_file());
        let before = contents(firefox.path());

        let file = read(firefox.path()).unwrap();
        assert_eq!(
            file.spaces[0].sites,
            [
                site("Mail", "https://mail.example.com/"),
                site("News", "https://news.example.com/"),
            ]
        );
        assert_eq!(
            contents(firefox.path()),
            before,
            "nothing of Firefox's folder was written, and nothing was added to it"
        );

        // The database alone, without the file beside it, has not the second.
        let alone = tempfile::tempdir().unwrap();
        std::fs::copy(
            profile.join("places.sqlite"),
            alone.path().join("places.sqlite"),
        )
        .unwrap();
        let read_alone = rows(&alone.path().join("places.sqlite")).unwrap();
        assert!(read_alone.iter().any(|row| row.title == "Mail"));
        assert!(read_alone.iter().all(|row| row.title != "News"));
        drop(places);
    }

    #[test]
    fn profiles_come_in_the_order_firefox_numbers_them_wherever_they_are() {
        let elsewhere = tempfile::tempdir().unwrap();
        let work = elsewhere.path().join("work");
        // Written out of order, and with a gap before the last: Firefox reads
        // `Profile0`, `Profile1` and on, and stops at the first not there. The
        // sections it writes beside them are no profiles.
        let numbered = firefox(&format!(
            "[General]\nStartWithLastProfile=1\nVersion=2\n\n\
             [Profile1]\nName=Work\nIsRelative=0\nPath={}\n\n\
             [Install4F96D1932A9F858E]\nDefault=Profiles/one\nLocked=1\n\n\
             [Profile0]\nName=Personal\nIsRelative=1\nPath=Profiles/one\n\n\
             [Profile3]\nName=Lost\nIsRelative=1\nPath=Profiles/three\n",
            work.display()
        ));
        Places::create(&numbered.path().join("Profiles/one/places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Mail",
            "https://mail.example.com/",
        );
        Places::create(&work.join("places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Board",
            "https://board.example.com/",
        );
        Places::create(&numbered.path().join("Profiles/three/places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Wiki",
            "https://wiki.example.com/",
        );

        let file = read(numbered.path()).unwrap();
        let names: Vec<&str> = file
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect();
        assert_eq!(names, ["Personal", "Work"]);
        assert_eq!(
            file.spaces[1].sites,
            [site("Board", "https://board.example.com/")]
        );
        let keys: Vec<&str> = file.login_sets.iter().map(|set| set.key.as_str()).collect();
        assert_eq!(keys, ["profile-1", "profile-2"]);

        // And at the first that does not say whether its path is relative: the
        // one after it is not read either.
        let stopped = firefox(
            "[Profile0]\nName=Personal\nIsRelative=1\nPath=Profiles/one\n\n\
             [Profile1]\nName=Half\nPath=Profiles/half\n\n\
             [Profile2]\nName=After\nIsRelative=1\nPath=Profiles/after\n",
        );
        for path in ["Profiles/one", "Profiles/half", "Profiles/after"] {
            Places::create(&stopped.path().join(path).join("places.sqlite")).bookmark(
                TOOLBAR_ID,
                0,
                "Mail",
                "https://mail.example.com/",
            );
        }
        let file = read(stopped.path()).unwrap();
        let names: Vec<&str> = file
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect();
        assert_eq!(names, ["Personal"]);
    }

    #[test]
    fn a_profile_listed_out_of_firefoxs_folder_by_a_relative_path_is_not_read() {
        let parent = tempfile::tempdir().unwrap();
        let folder = parent.path().join("Firefox");
        Places::create(&parent.path().join("outside/places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Mail",
            "https://mail.example.com/",
        );
        Places::create(&folder.join("Profiles/in/places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Board",
            "https://board.example.com/",
        );
        std::fs::write(
            folder.join("profiles.ini"),
            format!(
                "[Profile0]\nName=Out\nIsRelative=1\nPath=../outside\n\n\
                 [Profile1]\nName=In\nIsRelative=1\nPath=Profiles/in\n\n\
                 [Profile2]\nName=Rooted\nIsRelative=1\nPath={}\n",
                parent.path().join("outside").display()
            ),
        )
        .unwrap();
        let file = read(&folder).unwrap();
        let names: Vec<&str> = file
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect();
        assert_eq!(names, ["In"]);
        assert_eq!(count(&file, "firefox.profile_outside"), 2);
    }

    #[test]
    fn without_a_list_a_profiles_own_folder_is_read() {
        let parent = tempfile::tempdir().unwrap();
        let profile = parent.path().join("abc.default-release");
        Places::create(&profile.join("places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Mail",
            "https://mail.example.com/",
        );
        let file = read(&profile).unwrap();
        assert_eq!(file.spaces.len(), 1);
        assert_eq!(file.spaces[0].name, "abc.default-release");
        assert_eq!(
            file.spaces[0].sites,
            [site("Mail", "https://mail.example.com/")]
        );
        // A folder that is neither has nothing to read.
        assert_eq!(
            read(parent.path()).unwrap_err().code(),
            "firefox.no_bookmarks"
        );
    }

    #[test]
    fn a_profile_with_nothing_to_read_is_no_space_and_is_counted() {
        let firefox = firefox(&listed(&[
            ("Empty", "Profiles/empty"),
            ("Never opened", "Profiles/never"),
            ("Personal", "Profiles/one"),
        ]));
        drop(Places::create(
            &firefox.path().join("Profiles/empty/places.sqlite"),
        ));
        std::fs::create_dir_all(firefox.path().join("Profiles/never")).unwrap();
        Places::create(&firefox.path().join("Profiles/one/places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Mail",
            "https://mail.example.com/",
        );
        let file = read(firefox.path()).unwrap();
        let names: Vec<&str> = file
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect();
        assert_eq!(names, ["Personal"]);
        assert_eq!(file.login_sets[0].key, "profile-1");
        assert_eq!(count(&file, "firefox.profile_empty"), 2);
    }

    #[test]
    fn a_database_that_cannot_be_read_as_firefoxs_is_said_and_is_no_space() {
        let firefox = firefox(&listed(&[
            ("Words", "Profiles/words"),
            ("Other", "Profiles/other"),
            ("Huge", "Profiles/huge"),
            ("Ahead", "Profiles/ahead"),
            ("Personal", "Profiles/one"),
        ]));
        let profiles = firefox.path().join("Profiles");
        std::fs::create_dir_all(profiles.join("words")).unwrap();
        std::fs::write(
            profiles.join("words/places.sqlite"),
            b"not a database at all",
        )
        .unwrap();
        std::fs::create_dir_all(profiles.join("other")).unwrap();
        Connection::open(profiles.join("other/places.sqlite"))
            .unwrap()
            .execute_batch("CREATE TABLE notes (words TEXT);")
            .unwrap();
        // Larger than any profile's database should be: a file with nothing
        // written in it, which takes no room on the disk.
        std::fs::create_dir_all(profiles.join("huge")).unwrap();
        std::fs::File::create(profiles.join("huge/places.sqlite"))
            .unwrap()
            .set_len(MAX_PLACES + 1)
            .unwrap();
        // A database of a size to read, with a write-ahead file that makes the
        // two too large.
        Places::create(&profiles.join("ahead/places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Board",
            "https://board.example.com/",
        );
        std::fs::File::create(profiles.join("ahead/places.sqlite-wal"))
            .unwrap()
            .set_len(MAX_PLACES)
            .unwrap();
        Places::create(&profiles.join("one/places.sqlite")).bookmark(
            TOOLBAR_ID,
            0,
            "Mail",
            "https://mail.example.com/",
        );
        let file = read(firefox.path()).unwrap();
        let names: Vec<&str> = file
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect();
        assert_eq!(names, ["Personal"]);
        assert_eq!(count(&file, "firefox.places_unreadable"), 2);
        assert_eq!(count(&file, "firefox.places_too_large"), 2);
        assert_eq!(count(&file, "firefox.profile_empty"), 4);
    }

    #[test]
    fn folders_are_read_32_deep_and_no_deeper() {
        for (depth, kept) in [(31, true), (32, false)] {
            let firefox = firefox(&listed(&[("Personal", "Profiles/one")]));
            let mut places = Places::create(&firefox.path().join("Profiles/one/places.sqlite"));
            places.bookmark(TOOLBAR_ID, 0, "Mail", "https://mail.example.com/");
            let mut folder = TOOLBAR_ID;
            for _ in 0..depth {
                folder = places.folder(folder, 1, "Deeper");
            }
            places.bookmark(folder, 0, "Deepest", "https://deep.example.com/");
            drop(places);
            let file = read(firefox.path()).unwrap();
            let mut rows = &file.spaces[0].sites[1..];
            let mut levels = 0;
            while let [Node::Group { children, .. }] = rows {
                rows = children.as_slice();
                levels += 1;
            }
            assert_eq!(levels, depth);
            assert_eq!(rows == [site("Deepest", "https://deep.example.com/")], kept);
            assert_eq!(count(&file, "firefox.too_deep"), u64::from(!kept));
        }
    }

    #[test]
    fn a_time_is_firefoxs_microseconds_made_milliseconds() {
        assert_eq!(added_at(Some(ADDED)), Some(1_655_510_400_000));
        assert_eq!(added_at(Some(0)), Some(0));
        assert_eq!(added_at(Some(-1)), None);
        assert_eq!(added_at(Some(YEAR_3000_MICROS)), None);
        assert_eq!(added_at(None), None);
    }

    #[test]
    fn a_profile_is_named_by_its_folder_where_the_list_names_it_not() {
        let firefox = firefox(
            "[Profile0]\nIsRelative=1\nPath=Profiles/abc.default\n\n\
             [Profile1]\nName=Nowhere\nIsRelative=1\n\n\
             [Profile2]\nName=Personal\nIsRelative=1\nPath=Profiles/one\n",
        );
        for path in ["Profiles/abc.default", "Profiles/one"] {
            Places::create(&firefox.path().join(path).join("places.sqlite")).bookmark(
                TOOLBAR_ID,
                0,
                "Mail",
                "https://mail.example.com/",
            );
        }
        let file = read(firefox.path()).unwrap();
        let names: Vec<&str> = file
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect();
        assert_eq!(names, ["abc.default", "Personal"]);
        assert_eq!(count(&file, "firefox.profile_malformed"), 1);
    }

    #[test]
    fn the_list_is_read_as_firefox_writes_it() {
        let found = sections(
            "\u{feff}[General]\r\nStartWithLastProfile=1\r\n\r\n# a comment\r\n\
             [Profile0]\r\nName = Personal \r\n; Name=Not this\r\n# Locked=1\r\n\
             Path=Profiles/one\r\nPath=Profiles/two\r\nloose line\r\n[Profile1\r\nIsRelative=1\r\n",
        );
        assert_eq!(found["General"]["StartWithLastProfile"], "1");
        assert_eq!(found["General"].len(), 1);
        assert_eq!(found["Profile0"]["Name"], "Personal");
        assert_eq!(
            found["Profile0"]["Path"], "Profiles/one",
            "a key's first value"
        );
        assert_eq!(
            found["Profile0"].len(),
            2,
            "what follows a section's name written wrongly is no section's"
        );
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn a_relative_path_stays_within_firefoxs_folder() {
        let folder = Path::new("/somewhere/Firefox");
        assert_eq!(
            within(folder, "Profiles/one"),
            Some(folder.join("Profiles").join("one"))
        );
        assert_eq!(
            within(folder, "Profiles\\one"),
            Some(folder.join("Profiles").join("one"))
        );
        assert_eq!(
            within(folder, "./Profiles//one"),
            Some(folder.join("Profiles").join("one"))
        );
        for out in [
            "../one",
            "Profiles/../../one",
            "/one",
            "\\one",
            "C:/one",
            "",
            ".",
        ] {
            assert_eq!(within(folder, out), None, "{out}");
        }
    }

    #[test]
    fn no_folder_and_a_folder_with_nothing_to_read_are_errors() {
        let scratch = tempfile::tempdir().unwrap();
        assert_eq!(
            read(&scratch.path().join("missing")).unwrap_err().code(),
            "firefox.folder_missing"
        );
        assert_eq!(
            read(scratch.path()).unwrap_err().code(),
            "firefox.no_bookmarks"
        );
        // A list that cannot be read is a list of none.
        std::fs::create_dir_all(scratch.path().join("profiles.ini")).unwrap();
        assert_eq!(
            read(scratch.path()).unwrap_err().code(),
            "firefox.no_bookmarks"
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_copy_is_in_a_folder_only_the_person_can_read_and_goes_with_it() {
        use std::os::unix::fs::PermissionsExt as _;

        let profile = tempfile::tempdir().unwrap();
        drop(Places::create(&profile.path().join("places.sqlite")));
        std::fs::write(profile.path().join("places.sqlite-wal"), b"").unwrap();
        let scratch = tempfile::tempdir().unwrap();
        let copy = Copied::of(profile.path(), scratch.path()).unwrap();
        let folder = copy.folder.clone();
        assert_eq!(folder.parent(), Some(scratch.path()));
        let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        assert!(copy.database().is_file());
        assert!(folder.join("places.sqlite-wal").is_file());
        drop(copy);
        assert!(!folder.exists());
    }
}
