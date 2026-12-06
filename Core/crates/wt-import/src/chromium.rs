//! Importing from Chrome, Edge and Brave (098): their bookmarks.
//!
//! Reads a Chromium browser's own folder, and of it only the list of its
//! profiles (`Local State`) and, in each profile, its bookmarks files and its
//! preferences. It changes nothing, and never opens a profile's cookies,
//! passwords, history or sessions, nor its bookmarks where the browser keeps
//! them encrypted: their key is one the system keeps for the person (on a
//! Mac, in the keychain).
//!
//! Each profile that has bookmarks is a Space with logins of its own: its
//! bookmarks bar is the Space's Sites, in order, each folder a Group; the
//! other bookmarks and the mobile bookmarks are a Group each, named as the
//! browser named them in its file. Nothing here makes a word of its own.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use crate::arc::json::{self, Notes, ReadError};
use crate::{ImportError, LoginSet, Node, Portable, Space};

/// The deepest a folder is read: real files are shallow, and a file meddled
/// with may not be.
const MAX_DEPTH: usize = 32;

/// Microseconds between 1601-01-01 and 1970-01-01: a Chromium time counts
/// from the first.
const WINDOWS_EPOCH_MICROS: i64 = 11_644_473_600_000_000;

/// One kind of a profile's bookmarks: the file the browser keeps them in,
/// and the files it keeps them in where it encrypts them (Chromium's names).
struct Kind {
    plain: &'static str,
    encrypted: &'static [&'static str],
}

/// A profile's bookmarks, in the order they are read: its own, then those it
/// keeps in the browser's account.
const KINDS: [Kind; 2] = [
    Kind {
        plain: "Bookmarks",
        encrypted: &["EncryptedBookmarks2", "EncryptedBookmarks"],
    },
    Kind {
        plain: "AccountBookmarks",
        encrypted: &["EncryptedAccountBookmarks2", "EncryptedAccountBookmarks"],
    },
];

/// The folders of a bookmarks file's roots that are a Group each, after the
/// bookmarks bar's rows: the other bookmarks, and the mobile bookmarks,
/// which Chromium keeps under "synced".
const GROUPED_ROOTS: [&str; 2] = ["other", "synced"];

/// A browser that keeps its bookmarks as Chromium does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Browser {
    Chrome,
    Edge,
    Brave,
}

impl Browser {
    /// Its name in the portable file and on the command line.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Browser::Chrome => "chrome",
            Browser::Edge => "edge",
            Browser::Brave => "brave",
        }
    }

    /// Where the browser keeps its profiles on this machine, when it is there.
    #[must_use]
    pub fn default_folder(self) -> Option<PathBuf> {
        default_candidate(self).filter(|path| path.is_dir())
    }
}

#[cfg(target_os = "macos")]
fn default_candidate(browser: Browser) -> Option<PathBuf> {
    let parts: &[&str] = match browser {
        Browser::Chrome => &["Google", "Chrome"],
        Browser::Edge => &["Microsoft Edge"],
        Browser::Brave => &["BraveSoftware", "Brave-Browser"],
    };
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let support = home.join("Library").join("Application Support");
    Some(parts.iter().fold(support, |path, part| path.join(part)))
}

#[cfg(target_os = "windows")]
fn default_candidate(browser: Browser) -> Option<PathBuf> {
    let parts: &[&str] = match browser {
        Browser::Chrome => &["Google", "Chrome"],
        Browser::Edge => &["Microsoft", "Edge"],
        Browser::Brave => &["BraveSoftware", "Brave-Browser"],
    };
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(
        parts
            .iter()
            .fold(local, |path, part| path.join(part))
            .join("User Data"),
    )
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn default_candidate(_browser: Browser) -> Option<PathBuf> {
    None
}

/// A profile to read: its folder, and its key in the browser's list.
struct Profile {
    folder: PathBuf,
    key: String,
}

/// Reads a Chromium browser's folder into a portable file: each profile
/// that has bookmarks a Space.
///
/// # Errors
/// `chromium.folder_missing` when there is no such folder;
/// `chromium.bookmarks_encrypted` when no profile has bookmarks that can be
/// read and the browser keeps some encrypted; `chromium.no_bookmarks` when
/// no profile has bookmarks that can be read otherwise. A profile whose
/// files cannot be read is a note, not an error.
pub fn import(browser: Browser, folder: &Path) -> Result<Portable, ImportError> {
    if !folder.is_dir() {
        return Err(ImportError::new("chromium.folder_missing"));
    }
    let mut notes = Notes::default();
    let state = json::read_optional(
        &folder.join("Local State"),
        &mut notes,
        "chromium.local_state_unreadable",
    );
    let mut file = Portable::new(browser.name());
    let mut encrypted = false;
    for profile in profiles(folder, state.as_ref()) {
        let sites = bookmarks(&profile.folder, &mut notes, &mut encrypted);
        if sites.is_empty() {
            notes.add("chromium.profile_empty");
            continue;
        }
        let name = profile_name(&profile, state.as_ref(), &mut notes);
        let key = format!("profile-{}", file.login_sets.len() + 1);
        file.login_sets.push(LoginSet {
            key: key.clone(),
            name: name.clone(),
        });
        file.spaces.push(Space {
            name,
            icon: None,
            colour: None,
            login_set: key,
            favourites: Vec::new(),
            sites,
            tabs: Vec::new(),
        });
    }
    if file.spaces.is_empty() {
        return Err(ImportError::new(if encrypted {
            "chromium.bookmarks_encrypted"
        } else {
            "chromium.no_bookmarks"
        }));
    }
    file.notes = notes.into_notes();
    Ok(file)
}

/// The browser's profiles, in the order its list has them: those it orders,
/// then those it lists in no order, by name. Where it lists none (a copy of
/// its folder without `Local State`), its first profile's folder,
/// `Default`; and where the folder given is itself a profile's, that one.
fn profiles(folder: &Path, state: Option<&Value>) -> Vec<Profile> {
    let ordered = state.and_then(|state| json::at(state, &["profile", "profiles_order"]));
    let listed = state
        .and_then(|state| json::at(state, &["profile", "info_cache"]))
        .and_then(Value::as_object);
    let mut keys: Vec<String> = ordered
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    if let Some(listed) = listed {
        let mut rest: Vec<String> = listed
            .keys()
            .filter(|key| !keys.contains(key))
            .cloned()
            .collect();
        rest.sort();
        keys.extend(rest);
    }
    if keys.is_empty() {
        keys.push("Default".to_owned());
    }
    let mut seen = BTreeSet::new();
    let found: Vec<Profile> = keys
        .into_iter()
        .filter(|key| is_folder_name(key) && folder.join(key).is_dir() && seen.insert(key.clone()))
        .map(|key| Profile {
            folder: folder.join(&key),
            key,
        })
        .collect();
    if found.is_empty() && KINDS.iter().any(|kind| has_bookmarks(folder, kind)) {
        return vec![Profile {
            folder: folder.to_path_buf(),
            key: String::new(),
        }];
    }
    found
}

/// Whether a key of the browser's list names a folder of its own, and
/// nothing outside it.
fn is_folder_name(key: &str) -> bool {
    !key.is_empty() && key != "." && key != ".." && !key.contains(['/', '\\', ':', '\0'])
}

/// Whether a folder holds a profile's bookmarks of a kind, plain or encrypted.
fn has_bookmarks(folder: &Path, kind: &Kind) -> bool {
    folder.join(kind.plain).is_file()
        || kind
            .encrypted
            .iter()
            .any(|name| folder.join(name).is_file())
}

/// A profile's bookmarks as the portable file's rows: the bookmarks bar's,
/// then the other bookmarks and the mobile bookmarks a Group each, where
/// there are any. Each kind's file adds to the same parts, the profile's own
/// first. `encrypted` is set where a kind is kept encrypted alone.
fn bookmarks(profile: &Path, notes: &mut Notes, encrypted: &mut bool) -> Vec<Node> {
    let mut bar = Vec::new();
    let mut grouped: [(String, Vec<Node>); 2] = Default::default();
    for kind in &KINDS {
        let plain = profile.join(kind.plain);
        let sealed: Vec<PathBuf> = kind
            .encrypted
            .iter()
            .map(|name| profile.join(name))
            .filter(|path| path.is_file())
            .collect();
        let file = match json::read(&plain) {
            Ok(file) => file,
            Err(ReadError::Missing) => {
                if !sealed.is_empty() {
                    *encrypted = true;
                    notes.add("chromium.bookmarks_encrypted");
                }
                continue;
            }
            Err(ReadError::TooLarge) => {
                notes.add("chromium.bookmarks_too_large");
                continue;
            }
            Err(ReadError::Unreadable | ReadError::Malformed) => {
                notes.add("chromium.bookmarks_unreadable");
                continue;
            }
        };
        let Some(roots) = file.get("roots").filter(|roots| roots.is_object()) else {
            notes.add("chromium.bookmarks_unreadable");
            continue;
        };
        // Where the browser encrypts them, the plain copy it may keep as
        // well can be older than what it keeps encrypted.
        let written = written_at(&plain);
        if sealed.iter().any(|path| {
            written_at(path)
                .zip(written)
                .is_some_and(|(sealed, plain)| sealed > plain)
        }) {
            notes.add("chromium.plain_copy_older");
        }
        if let Some(node) = roots.get("bookmark_bar") {
            bar.extend(children(node, 0, notes));
        }
        for ((name, rows), key) in grouped.iter_mut().zip(GROUPED_ROOTS) {
            if let Some(node) = roots.get(key) {
                let inside = children(node, 0, notes);
                if name.is_empty() && !inside.is_empty() {
                    json::text(node, "name")
                        .unwrap_or_default()
                        .clone_into(name);
                }
                rows.extend(inside);
            }
        }
    }
    for (name, rows) in grouped {
        if !rows.is_empty() {
            bar.push(Node::Group {
                name,
                children: rows,
            });
        }
    }
    bar
}

/// When a file was last written, where the system says.
fn written_at(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// A folder's children as the portable file's rows: a bookmark of the web a
/// Site, a folder a Group of its own children.
fn children(folder: &Value, depth: usize, notes: &mut Notes) -> Vec<Node> {
    if depth >= MAX_DEPTH {
        notes.add("chromium.too_deep");
        return Vec::new();
    }
    let mut rows = Vec::new();
    for child in folder
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        match child.get("type").and_then(Value::as_str) {
            Some("url") => match json::web_address(json::text(child, "url")) {
                Some(address) => rows.push(Node::Site {
                    title: json::text(child, "name").unwrap_or_default().to_owned(),
                    address,
                    added_at: added_at(child),
                }),
                None => notes.add("chromium.address_not_web"),
            },
            Some("folder") => rows.push(Node::Group {
                name: json::text(child, "name").unwrap_or_default().to_owned(),
                children: children(child, depth + 1, notes),
            }),
            _ => notes.add("chromium.row_unknown"),
        }
    }
    rows
}

/// When a bookmark was made, as milliseconds since 1970: Chromium writes
/// microseconds since 1601, as a string.
fn added_at(row: &Value) -> Option<i64> {
    let micros: i64 = row.get("date_added")?.as_str()?.parse().ok()?;
    let since_1970 = micros.checked_sub(WINDOWS_EPOCH_MICROS)?;
    // Between 1970 and the year 3000: anything else is not a time.
    (0..32_503_680_000_000_000)
        .contains(&since_1970)
        .then_some(since_1970 / 1000)
}

/// The name the browser shows for a profile, as near as its files say. In
/// its list: the name of the account it is signed in to, where it keeps the
/// name it was first given; else its own (or the one its organisation gave
/// it). Else the name in its preferences; else its folder's.
fn profile_name(profile: &Profile, state: Option<&Value>, notes: &mut Notes) -> String {
    let entry =
        state.and_then(|state| json::at(state, &["profile", "info_cache", profile.key.as_str()]));
    let shown = entry.and_then(|entry| {
        let own = json::text(entry, "enterprise_label").or_else(|| json::text(entry, "name"));
        let account =
            json::text(entry, "gaia_given_name").or_else(|| json::text(entry, "gaia_name"));
        if entry.get("is_using_default_name").and_then(Value::as_bool) == Some(true) {
            account.or(own)
        } else {
            own.or(account)
        }
    });
    shown
        .map(str::to_owned)
        .or_else(|| {
            let preferences = json::read_optional(
                &profile.folder.join("Preferences"),
                notes,
                "chromium.preferences_unreadable",
            )?;
            json::at(&preferences, &["profile", "name"])
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| {
            profile
                .folder
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test fails the way its assertions do"
)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    /// A bookmark of a profile's file, made on 18 June 2022.
    fn url(name: &str, address: &str) -> Value {
        json!({ "type": "url", "name": name, "url": address, "date_added": "13300000000000000" })
    }

    fn folder(name: &str, children: Vec<Value>) -> Value {
        json!({ "type": "folder", "name": name, "children": children })
    }

    /// A bookmarks file: its bar, its other bookmarks and its mobile ones.
    fn bookmarks_file(bar: Vec<Value>, other: Vec<Value>, mobile: Vec<Value>) -> Value {
        json!({ "roots": {
            "bookmark_bar": folder("Bookmarks bar", bar),
            "other": folder("Other bookmarks", other),
            "synced": folder("Mobile bookmarks", mobile),
        }, "version": 1 })
    }

    fn one_bookmark() -> Value {
        bookmarks_file(
            vec![url("Mail", "https://mail.example.com/")],
            Vec::new(),
            Vec::new(),
        )
    }

    fn write(path: &Path, value: &Value) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
    }

    /// A browser's folder made by the test, never a real one: these profiles
    /// with these bookmarks, listed with these entries (none for a null),
    /// and these in this order.
    fn browser(profiles: &[(&str, Value, Value)], order: &[&str]) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        let mut listed = serde_json::Map::new();
        for (profile, entry, bookmarks) in profiles {
            write(&folder.path().join(profile).join("Bookmarks"), bookmarks);
            if !entry.is_null() {
                listed.insert((*profile).to_owned(), entry.clone());
            }
        }
        write(
            &folder.path().join("Local State"),
            &json!({ "profile": { "info_cache": listed, "profiles_order": order } }),
        );
        folder
    }

    /// A browser whose one profile has these bookmarks.
    fn browser_one(bookmarks: Value) -> tempfile::TempDir {
        browser(&[("Default", json!({}), bookmarks)], &[])
    }

    fn site(title: &str, address: &str) -> Node {
        Node::Site {
            title: title.to_owned(),
            address: address.to_owned(),
            added_at: Some(1_655_526_400_000),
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

    #[test]
    fn a_profiles_bookmarks_are_a_space_its_bar_its_sites_and_the_others_a_group_each() {
        let bar = vec![
            url("Mail", "https://mail.example.com/"),
            folder(
                "Work",
                vec![
                    url("Board", "https://board.example.com/"),
                    folder("Old", vec![url("Wiki", "https://wiki.example.com/")]),
                ],
            ),
        ];
        let other = vec![url("News", "https://news.example.com/")];
        let browser = browser(
            &[(
                "Default",
                json!({ "name": "Personal" }),
                bookmarks_file(bar, other, Vec::new()),
            )],
            &["Default"],
        );
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(file.source.app, "chrome");
        assert_eq!(file.spaces.len(), 1);
        let space = &file.spaces[0];
        assert_eq!(space.name, "Personal");
        assert_eq!(
            file.login_sets,
            [LoginSet {
                key: space.login_set.clone(),
                name: "Personal".to_owned()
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
                // The other bookmarks, named as the browser named them; the
                // mobile ones had none, and are no Group.
                group(
                    "Other bookmarks",
                    vec![site("News", "https://news.example.com/")]
                ),
            ]
        );
        assert!(space.favourites.is_empty() && space.tabs.is_empty());
        assert!(file.notes.is_empty(), "{:?}", file.notes);
    }

    #[test]
    fn profiles_come_in_the_browsers_order_each_with_its_own_logins_and_the_name_it_shows() {
        let browser = browser(
            &[
                ("Default", json!({ "name": "Personal" }), one_bookmark()),
                ("Profile 1", json!({ "name": "Work" }), one_bookmark()),
                // Named by default, and signed in: the account's name shows.
                (
                    "Profile 2",
                    json!({ "name": "Person 3", "is_using_default_name": true, "gaia_given_name": "Ada" }),
                    one_bookmark(),
                ),
                // Named by its organisation.
                (
                    "Profile 3",
                    json!({ "name": "Person 4", "enterprise_label": "Office" }),
                    one_bookmark(),
                ),
                // In no list: not one of the browser's profiles.
                ("Profile 4", Value::Null, one_bookmark()),
                // Named nowhere: its folder's name.
                ("Profile 5", json!({}), one_bookmark()),
                // Named by the person, and signed in: its own name shows.
                (
                    "Profile 6",
                    json!({ "name": "Studio", "is_using_default_name": false, "gaia_given_name": "Grace", "gaia_name": "Grace Hopper" }),
                    one_bookmark(),
                ),
                // Named by default, and signed in to an account that gives no
                // first name: the account's whole name.
                (
                    "Profile 7",
                    json!({ "name": "Person 8", "is_using_default_name": true, "gaia_given_name": "", "gaia_name": "Alan Turing" }),
                    one_bookmark(),
                ),
                // Named by default, and signed in to nothing, as the browser
                // writes such a profile: its own name.
                (
                    "Profile 8",
                    json!({ "name": "Person 9", "is_using_default_name": true, "gaia_given_name": "", "gaia_name": "" }),
                    one_bookmark(),
                ),
            ],
            &["Profile 1", "Default"],
        );
        let file = import(Browser::Edge, browser.path()).unwrap();
        let names: Vec<&str> = file
            .spaces
            .iter()
            .map(|space| space.name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "Work",
                "Personal",
                "Ada",
                "Office",
                "Profile 5",
                "Studio",
                "Alan Turing",
                "Person 9"
            ],
            "the list's order, then the rest by name"
        );
        let keys: BTreeSet<&str> = file
            .spaces
            .iter()
            .map(|space| space.login_set.as_str())
            .collect();
        assert_eq!(keys.len(), 8, "each its own logins");
        assert_eq!(file.source.app, "edge");
    }

    #[test]
    fn without_a_list_the_first_profile_is_read_and_its_preferences_name_it() {
        let browser = tempfile::tempdir().unwrap();
        write(
            &browser.path().join("Default").join("Bookmarks"),
            &one_bookmark(),
        );
        write(
            &browser.path().join("Default").join("Preferences"),
            &json!({ "profile": { "name": "Play" } }),
        );
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(file.spaces.len(), 1);
        assert_eq!(file.spaces[0].name, "Play");

        // The folder given is a profile's own: that one, named by its
        // preferences, else by its folder.
        let profile = browser.path().join("Default");
        let file = import(Browser::Chrome, &profile).unwrap();
        assert_eq!(file.spaces.len(), 1);
        assert_eq!(file.spaces[0].name, "Play");
        std::fs::remove_file(profile.join("Preferences")).unwrap();
        let file = import(Browser::Chrome, &profile).unwrap();
        assert_eq!(file.spaces[0].name, "Default");
    }

    #[test]
    fn the_bookmarks_kept_in_the_account_follow_the_profiles_own_in_each_part() {
        let own = bookmarks_file(
            vec![url("Mail", "https://mail.example.com/")],
            vec![url("News", "https://news.example.com/")],
            Vec::new(),
        );
        let browser = browser(&[("Default", json!({ "name": "Personal" }), own)], &[]);
        // Written when the browser spoke another language: each Group is
        // named by the first file that has bookmarks in it.
        write(
            &browser.path().join("Default").join("AccountBookmarks"),
            &json!({ "roots": {
                "bookmark_bar": folder("Lesezeichenleiste", vec![url("Board", "https://board.example.com/")]),
                "other": folder("Weitere Lesezeichen", vec![url("Notes", "https://notes.example.com/")]),
                "synced": folder("Mobile Lesezeichen", vec![url("Phone", "https://phone.example.com/")]),
            }, "version": 1 }),
        );
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(
            file.spaces[0].sites,
            [
                site("Mail", "https://mail.example.com/"),
                site("Board", "https://board.example.com/"),
                group(
                    "Other bookmarks",
                    vec![
                        site("News", "https://news.example.com/"),
                        site("Notes", "https://notes.example.com/"),
                    ]
                ),
                group(
                    "Mobile Lesezeichen",
                    vec![site("Phone", "https://phone.example.com/")]
                ),
            ]
        );
    }

    #[test]
    fn bookmarks_kept_encrypted_are_not_read_and_said() {
        // Encrypted alone: no Space, and why.
        let browser = tempfile::tempdir().unwrap();
        let profile = browser.path().join("Default");
        std::fs::create_dir_all(&profile).unwrap();
        std::fs::write(profile.join("EncryptedBookmarks2"), b"sealed").unwrap();
        assert_eq!(
            import(Browser::Chrome, browser.path()).unwrap_err().code(),
            "chromium.bookmarks_encrypted"
        );

        // A plain copy as well: read; and where it is older than the
        // encrypted file, said.
        write(&profile.join("Bookmarks"), &one_bookmark());
        let written = |name: &str, seconds_ago: u64| {
            let file = std::fs::File::options()
                .write(true)
                .open(profile.join(name))
                .unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(seconds_ago))
                .unwrap();
        };
        written("Bookmarks", 3600);
        written("EncryptedBookmarks2", 60);
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(file.spaces[0].sites.len(), 1);
        assert_eq!(count(&file, "chromium.plain_copy_older"), 1);
        written("Bookmarks", 10);
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(
            count(&file, "chromium.plain_copy_older"),
            0,
            "a plain copy newer"
        );

        // One profile's bookmarks plain, another's kept in the account and
        // encrypted: the plain ones read, and the others said.
        let second = browser.path().join("Profile 1");
        std::fs::create_dir_all(&second).unwrap();
        std::fs::write(second.join("EncryptedAccountBookmarks2"), b"sealed").unwrap();
        write(
            &browser.path().join("Local State"),
            &json!({ "profile": { "profiles_order": ["Default", "Profile 1"] } }),
        );
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(file.spaces.len(), 1);
        assert_eq!(count(&file, "chromium.bookmarks_encrypted"), 1);
        assert_eq!(count(&file, "chromium.profile_empty"), 1);
    }

    #[test]
    fn what_is_not_the_webs_or_not_known_is_left_out_and_counted() {
        let bar = vec![
            url("Settings", "chrome://settings/"),
            url("A script", "javascript:alert(1)"),
            url("A file", "file:///Users/someone/notes.txt"),
            url("Mail", "HTTPS://Mail.Example.com/"),
            json!({ "type": "separator" }),
        ];
        let browser = browser_one(bookmarks_file(bar, Vec::new(), Vec::new()));
        let file = import(Browser::Brave, browser.path()).unwrap();
        assert_eq!(
            file.spaces[0].sites,
            [site("Mail", "https://mail.example.com/")]
        );
        assert_eq!(count(&file, "chromium.address_not_web"), 3);
        assert_eq!(count(&file, "chromium.row_unknown"), 1);
        assert_eq!(file.source.app, "brave");
    }

    #[test]
    fn a_file_that_cannot_be_read_is_said_and_survived() {
        let browser = browser(
            &[("Default", json!({ "name": "Personal" }), one_bookmark())],
            &[],
        );
        let not_json = |path: &Path| std::fs::write(path, b"not json").unwrap();
        let no_roots = |path: &Path| std::fs::write(path, br#"{ "roots": "none" }"#).unwrap();
        // Sparse: its length is all that is looked at.
        let too_large = |path: &Path| {
            std::fs::File::create(path)
                .unwrap()
                .set_len(json::MAX_FILE + 1)
                .unwrap();
        };
        type Make = fn(&Path);
        let makes: [(&str, Make); 3] = [
            ("Profile 1", not_json),
            ("Profile 2", no_roots),
            ("Profile 3", too_large),
        ];
        for (profile, make) in makes {
            let folder = browser.path().join(profile);
            std::fs::create_dir_all(&folder).unwrap();
            make(&folder.join("Bookmarks"));
        }
        write(
            &browser.path().join("Local State"),
            &json!({ "profile": { "profiles_order": ["Default", "Profile 1", "Profile 2", "Profile 3"] } }),
        );
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(file.spaces.len(), 1, "the profile that can be read");
        assert_eq!(count(&file, "chromium.bookmarks_unreadable"), 2);
        assert_eq!(count(&file, "chromium.bookmarks_too_large"), 1);
        assert_eq!(count(&file, "chromium.profile_empty"), 3);

        // A list of profiles that is not JSON: said, and the first profile read.
        std::fs::write(browser.path().join("Local State"), b"not json").unwrap();
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(file.spaces.len(), 1);
        assert_eq!(count(&file, "chromium.local_state_unreadable"), 1);

        // A folder too deep: cut where it is too deep, and said; one level
        // less is read whole.
        let nested = |levels: usize| {
            let mut deep = url("Bottom", "https://bottom.example.com/");
            for level in 0..levels {
                deep = folder(&format!("Level {level}"), vec![deep]);
            }
            let browser = browser_one(bookmarks_file(vec![deep], Vec::new(), Vec::new()));
            import(Browser::Chrome, browser.path()).unwrap()
        };
        let whole = nested(MAX_DEPTH - 1);
        assert_eq!(count(&whole, "chromium.too_deep"), 0);
        assert!(whole.to_json().contains("https://bottom.example.com/"));
        let cut = nested(MAX_DEPTH);
        assert_eq!(count(&cut, "chromium.too_deep"), 1);
        assert!(!cut.to_json().contains("https://bottom.example.com/"));

        // No folder; a folder with no profile; a profile whose bookmarks are
        // none.
        assert_eq!(
            import(Browser::Chrome, Path::new("/nonexistent/folder"))
                .unwrap_err()
                .code(),
            "chromium.folder_missing"
        );
        let empty = tempfile::tempdir().unwrap();
        assert_eq!(
            import(Browser::Chrome, empty.path()).unwrap_err().code(),
            "chromium.no_bookmarks"
        );
        let browser = browser_one(bookmarks_file(Vec::new(), Vec::new(), Vec::new()));
        assert_eq!(
            import(Browser::Chrome, browser.path()).unwrap_err().code(),
            "chromium.no_bookmarks"
        );
    }

    #[test]
    fn a_bookmarks_time_is_milliseconds_since_1970_and_what_is_no_time_is_none() {
        let at = |text: &str| added_at(&json!({ "date_added": text }));
        assert_eq!(at("13300000000000000"), Some(1_655_526_400_000));
        assert_eq!(at("11644473600000000"), Some(0), "1970 itself");
        assert_eq!(at("0"), None, "before 1970");
        assert_eq!(at("99999999999999999"), None, "after the year 3000");
        assert_eq!(at("not a number"), None);
        assert_eq!(
            added_at(&json!({ "date_added": 13_300_000_000_000_000_i64 })),
            None,
            "not a string"
        );
    }

    #[test]
    fn a_profile_listed_outside_the_browsers_folder_or_twice_is_read_once_and_only_inside() {
        // Bookmarks that are no profile's: one level up from the browser's
        // folder, in a folder beside it, and in the browser's folder itself.
        let base = tempfile::tempdir().unwrap();
        let browser = base.path().join("Browser");
        write(&browser.join("Default").join("Bookmarks"), &one_bookmark());
        write(&base.path().join("Bookmarks"), &one_bookmark());
        write(
            &base.path().join("Outside").join("Bookmarks"),
            &one_bookmark(),
        );
        write(&browser.join("Bookmarks"), &one_bookmark());
        write(
            &browser.join("Local State"),
            &json!({ "profile": {
                "info_cache": { "Default": { "name": "Personal" } },
                "profiles_order": ["../Outside", "..", ".", "", "/", "Default", "Default"],
            } }),
        );
        let file = import(Browser::Chrome, &browser).unwrap();
        assert_eq!(file.spaces.len(), 1);
        assert_eq!(file.spaces[0].name, "Personal");
        assert!(file.notes.is_empty(), "{:?}", file.notes);
    }

    #[test]
    fn the_portable_file_written_is_read_back_as_it_was() {
        let browser = browser(
            &[("Default", json!({ "name": "Personal" }), one_bookmark())],
            &["Default"],
        );
        let file = import(Browser::Chrome, browser.path()).unwrap();
        assert_eq!(Portable::from_json(&file.to_json()).unwrap(), file);
    }
}
