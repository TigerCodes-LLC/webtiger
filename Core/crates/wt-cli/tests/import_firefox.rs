//! `webtiger import firefox`, run as a person runs it, against a made-up
//! Firefox folder: never a real one. Each run is given a home of the test's
//! own, so that no folder it looks for by itself is a person's, and a folder
//! of the test's own for the copies it makes.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rusqlite::{Connection, params};
use wt_import::{Node, Portable};

/// Runs the command in `directory`, with `home` as its home and `scratch`
/// as the folder for what it makes for a moment.
fn webtiger(arguments: &[&str], directory: &Path, home: &Path, scratch: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_webtiger"))
        .args(arguments)
        .current_dir(directory)
        .env("HOME", home)
        .env("APPDATA", home)
        .env("TMPDIR", scratch)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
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

/// A profile's database with the tables of Firefox's that hold bookmarks,
/// their places and the origins those refer to (their columns as in
/// Firefox's source, `nsPlacesTables.h`), its roots as Firefox makes them,
/// and these rows: (kind, parent, title, address). A row's id is its place
/// in the list, from 10.
fn places(path: &Path, rows: &[(i64, i64, &str, &str)]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE moz_origins (id INTEGER PRIMARY KEY, prefix TEXT NOT NULL, host TEXT NOT NULL,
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
             INSERT INTO moz_bookmarks (id, type, parent, position, title, guid) VALUES
                (1, 2, 0, 0, '', 'root________'), (2, 2, 1, 0, 'menu', 'menu________'),
                (3, 2, 1, 1, 'toolbar', 'toolbar_____'), (4, 2, 1, 2, 'tags', 'tags________'),
                (5, 2, 1, 3, 'unfiled', 'unfiled_____'), (6, 2, 1, 4, 'mobile', 'mobile______');",
        )
        .unwrap();
    for (index, (kind, parent, title, address)) in rows.iter().enumerate() {
        let id = 10 + i64::try_from(index).unwrap();
        let place = (!address.is_empty()).then_some(id);
        if place.is_some() {
            connection
                .execute(
                    "INSERT INTO moz_places (id, url) VALUES (?1, ?2)",
                    params![id, address],
                )
                .unwrap();
        }
        connection
            .execute(
                "INSERT INTO moz_bookmarks (id, type, fk, parent, position, title, guid, dateAdded) \
                 VALUES (?1, ?2, ?3, ?4, ?1, ?5, ?6, 1655510400000000)",
                params![id, kind, place, parent, title, format!("row{id:09}")],
            )
            .unwrap();
    }
}

const BOOKMARK: i64 = 1;
const FOLDER: i64 = 2;
const SEPARATOR: i64 = 3;
const MENU: i64 = 2;
const TOOLBAR: i64 = 3;

/// Firefox's folder, made by the test in `folder`: two profiles, listed.
fn firefox(folder: &Path) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(
        folder.join("profiles.ini"),
        "[General]\nStartWithLastProfile=1\nVersion=2\n\n\
         [Profile0]\nName=Personal\nIsRelative=1\nPath=Profiles/one.default-release\nDefault=1\n\n\
         [Profile1]\nName=Work\nIsRelative=1\nPath=Profiles/two.work\n",
    )
    .unwrap();
    places(
        &folder.join("Profiles/one.default-release/places.sqlite"),
        &[
            (
                BOOKMARK,
                TOOLBAR,
                "Example Mail",
                "https://mail.example.com/",
            ),
            (FOLDER, TOOLBAR, "Handbook", ""),
            (BOOKMARK, 11, "Board", "https://board.example.com/"),
            (BOOKMARK, MENU, "Reading", "https://news.example.com/"),
        ],
    );
    places(
        &folder.join("Profiles/two.work/places.sqlite"),
        &[
            (BOOKMARK, TOOLBAR, "Quiet wiki", "https://wiki.example.com/"),
            (SEPARATOR, TOOLBAR, "", ""),
            (
                BOOKMARK,
                TOOLBAR,
                "Most Visited",
                "place:sort=8&maxResults=10",
            ),
        ],
    );
}

fn site(title: &str, address: &str) -> Node {
    Node::Site {
        title: title.to_owned(),
        address: address.to_owned(),
        added_at: Some(1_655_510_400_000),
    }
}

fn group(name: &str, children: Vec<Node>) -> Node {
    Node::Group {
        name: name.to_owned(),
        children,
    }
}

#[test]
fn it_writes_the_portable_file_says_what_it_found_and_changes_nothing_of_firefoxs() {
    let home = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let from = home.path().join("Firefox");
    firefox(&from);
    let before = contents(&from);
    let output = webtiger(
        &["import", "firefox", "--from", from.to_str().unwrap()],
        home.path(),
        home.path(),
        scratch.path(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));

    let written =
        std::fs::read_to_string(home.path().join("webtiger-firefox-import.json")).unwrap();
    let file = Portable::from_json(&written).unwrap();
    assert_eq!(file.source.app, "firefox");
    let names: Vec<&str> = file
        .spaces
        .iter()
        .map(|space| space.name.as_str())
        .collect();
    assert_eq!(names, ["Personal", "Work"]);
    assert_eq!(
        file.spaces[0].sites,
        [
            site("Example Mail", "https://mail.example.com/"),
            group(
                "Handbook",
                vec![site("Board", "https://board.example.com/")]
            ),
            // The command line names what Firefox keeps no name for, in its
            // own words.
            group(
                "Bookmarks Menu",
                vec![site("Reading", "https://news.example.com/")]
            ),
        ]
    );
    assert_eq!(contents(&from), before, "Firefox's folder is as it was");
    assert_eq!(
        std::fs::read_dir(scratch.path()).unwrap().count(),
        0,
        "the copies it made are gone"
    );

    // Run again, the file it wrote is kept, unless it is to be replaced.
    let again = webtiger(
        &["import", "firefox", "--from", from.to_str().unwrap()],
        home.path(),
        home.path(),
        scratch.path(),
    );
    assert!(!again.status.success());
    assert_eq!(
        text(&again.stderr),
        "error: webtiger-firefox-import.json exists; pass --force to replace it \
         (import.output_exists)\n"
    );
    let replaced = webtiger(
        &[
            "import",
            "firefox",
            "--from",
            from.to_str().unwrap(),
            "--force",
        ],
        home.path(),
        home.path(),
        scratch.path(),
    );
    assert!(replaced.status.success(), "{}", text(&replaced.stderr));

    let said = text(&output.stdout);
    assert!(
        said.contains(&format!("Read Firefox's data in {}", from.display())),
        "{said}"
    );
    assert!(
        said.contains("2 profiles, each a Space with logins of its own"),
        "{said}"
    );
    assert!(said.contains("2 folders, 4 bookmarks"), "{said}");
    assert!(said.contains("Left out or changed:"), "{said}");
    assert!(
        said.contains("1 × bookmark WebTiger cannot open (Firefox's own pages and queries"),
        "{said}"
    );
    assert!(said.contains("1 × separator"), "{said}");
    assert!(
        said.contains("Not read: passwords, cookies, history, open tabs, tags and keywords"),
        "{said}"
    );
    assert!(
        said.contains("It holds your addresses and titles: keep it somewhere private."),
        "{said}"
    );
    // What a person visited and named is in the file, and nowhere else.
    for private in [
        "example",
        "Example Mail",
        "Quiet wiki",
        "Handbook",
        "Reading",
        "Personal",
        "Board",
        "Most Visited",
    ] {
        assert!(
            !said.contains(private),
            "the report names {private}:\n{said}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn without_a_folder_it_reads_firefoxs_own_under_the_home_and_says_where_there_is_none() {
    let home = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let output = webtiger(
        &["import", "firefox"],
        home.path(),
        home.path(),
        scratch.path(),
    );
    assert!(!output.status.success());
    assert_eq!(
        text(&output.stderr),
        "error: Firefox's data folder was not found on this machine; name it with --from \
         (firefox.folder_missing)\n"
    );

    let own = home
        .path()
        .join("Library")
        .join("Application Support")
        .join("Firefox");
    firefox(&own);
    let output = webtiger(
        &["import", "firefox"],
        home.path(),
        home.path(),
        scratch.path(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
    let said = text(&output.stdout);
    assert!(
        said.contains(&format!("Read Firefox's data in {}", own.display())),
        "{said}"
    );
    let written =
        std::fs::read_to_string(home.path().join("webtiger-firefox-import.json")).unwrap();
    assert!(written.contains("\"app\": \"firefox\""), "{written}");
}

#[test]
fn a_folder_with_no_bookmarks_to_read_fails_with_words_and_a_code_and_writes_nothing() {
    let home = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let missing = home.path().join("missing");
    let output = webtiger(
        &["import", "firefox", "--from", missing.to_str().unwrap()],
        home.path(),
        home.path(),
        scratch.path(),
    );
    assert!(!output.status.success());
    assert_eq!(
        text(&output.stderr),
        "error: there is no such folder (firefox.folder_missing)\n"
    );
    let output = webtiger(
        &["import", "firefox", "--from", home.path().to_str().unwrap()],
        home.path(),
        home.path(),
        scratch.path(),
    );
    assert!(!output.status.success());
    assert_eq!(
        text(&output.stderr),
        "error: no profile in the folder has bookmarks that can be read (firefox.no_bookmarks)\n"
    );
    assert!(!home.path().join("webtiger-firefox-import.json").exists());
}
