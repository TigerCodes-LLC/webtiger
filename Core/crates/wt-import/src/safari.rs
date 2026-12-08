//! Importing from Safari (104): its bookmarks and its Reading List.
//!
//! Reads the one file Safari keeps its bookmarks in, `Bookmarks.plist`, a
//! property list in Apple's binary form ([`crate::plist`]), and nothing else
//! of Safari's folder; nothing of it is written. Safari has one set of
//! bookmarks: it is one Space, with logins of its own, whose Sites are the
//! favourites bar's, each folder a Group; the Bookmarks Menu, the Reading
//! List and each other folder at the top are a Group each, and the bookmarks
//! at the top that are in no folder one more. Safari keeps no names for those
//! places (it stores `BookmarksBar` and the like), nor for the Space, and
//! nothing here makes a word of its own: whoever runs the importer names
//! them ([`Names`]).

use std::collections::HashSet;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};

use crate::arc::json::{self, Notes};
use crate::plist::{Dict, Malformed, Object, Plist, Ref};
use crate::{ImportError, LoginSet, Node, Portable, Space};

/// The deepest a folder is read: real bookmarks are shallow, and a file
/// meddled with may not be.
const MAX_DEPTH: usize = 32;

/// The largest file read, as for Chromium's bookmarks (098): Safari's holds
/// its bookmarks and its Reading List, and is far smaller in use.
const MAX_FILE: u64 = 64 << 20;

/// The file's name, in Safari's folder.
const FILE: &str = "Bookmarks.plist";

/// The titles Safari stores for the places at the top. They are not names.
const BAR: &str = "BookmarksBar";
const MENU: &str = "BookmarksMenu";
const READING_LIST: &str = "com.apple.ReadingList";

/// What an item is, as Safari says it.
const FOLDER: &str = "WebBookmarkTypeList";
const BOOKMARK: &str = "WebBookmarkTypeLeaf";
const SAFARIS_OWN: &str = "WebBookmarkTypeProxy";

/// The names of what Safari keeps no names for, in the words of whoever runs
/// the importer.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// The Space, and its logins.
    pub space: &'a str,
    /// The Bookmarks Menu.
    pub menu: &'a str,
    /// The Reading List.
    pub reading_list: &'a str,
    /// The bookmarks at the top that are in no folder.
    pub other: &'a str,
}

/// Where Safari keeps its bookmarks on a Mac: `Library/Safari/Bookmarks.plist`
/// in the home. Nothing there is looked at here: macOS guards Safari's
/// folder, and [`import`] says what it found. Elsewhere, nowhere.
#[must_use]
pub fn default_file() -> Option<PathBuf> {
    let home = home()?;
    Some(home.join("Library").join("Safari").join(FILE))
}

#[cfg(target_os = "macos")]
fn home() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    home.is_absolute().then_some(home)
}

#[cfg(not(target_os = "macos"))]
fn home() -> Option<PathBuf> {
    None
}

/// Reads Safari's file, or the one in a folder, into a portable file: one
/// Space.
///
/// # Errors
/// `safari.file_missing` where there is no such file; `safari.not_permitted`
/// where the system will not let it be read; `safari.too_large` and
/// `safari.unreadable` for a file that is not one Safari wrote;
/// `safari.no_bookmarks` where it has no bookmark of the web.
pub fn import(path: &Path, names: &Names<'_>) -> Result<Portable, ImportError> {
    let file = if path.is_dir() {
        path.join(FILE)
    } else {
        path.to_path_buf()
    };
    let bytes = read(&file)?;
    let unreadable = |_: Malformed| ImportError::new("safari.unreadable");
    let plist = Plist::parse(&bytes).map_err(unreadable)?;
    let mut notes = Notes::default();
    let sites = places(&plist, names, &mut notes).map_err(unreadable)?;
    if sites.is_empty() {
        return Err(ImportError::new("safari.no_bookmarks"));
    }
    let mut portable = Portable::new("safari");
    let key = "safari".to_owned();
    portable.login_sets.push(LoginSet {
        key: key.clone(),
        name: names.space.to_owned(),
    });
    portable.spaces.push(Space {
        name: names.space.to_owned(),
        icon: None,
        colour: None,
        login_set: key,
        favourites: Vec::new(),
        sites,
        tabs: Vec::new(),
    });
    portable.notes = notes.into_notes();
    Ok(portable)
}

/// The file's bytes, where it is no larger than any of Safari's should be.
fn read(file: &Path) -> Result<Vec<u8>, ImportError> {
    let refused = |error: &std::io::Error| match error.kind() {
        ErrorKind::NotFound => ImportError::new("safari.file_missing"),
        ErrorKind::PermissionDenied => ImportError::new("safari.not_permitted"),
        _ => ImportError::new("safari.unreadable"),
    };
    let too_large = ImportError::new("safari.too_large");
    let opened = std::fs::File::open(file).map_err(|error| refused(&error))?;
    let size = opened.metadata().map_err(|error| refused(&error))?.len();
    if size > MAX_FILE {
        return Err(too_large);
    }
    // And no more than that, if it grows as it is read.
    let mut bytes = Vec::new();
    opened
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| refused(&error))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FILE {
        return Err(too_large);
    }
    Ok(bytes)
}

/// What an item of Safari's is, as far as the importer reads it.
enum Item {
    Folder {
        title: Option<String>,
        children: Option<Ref>,
        /// Safari keeps it out of sight.
        hidden: bool,
    },
    Bookmark {
        title: String,
        address: Option<String>,
    },
    /// One of Safari's own entries, which is nobody's bookmark.
    SafarisOwn,
    /// A kind this importer does not know.
    Unknown,
    /// Not in a form this importer understands.
    Broken,
}

/// Safari's tree as the portable file's rows: the favourites bar's, then, in
/// the file's order, a Group for the Bookmarks Menu, the Reading List and
/// each other folder at the top, then a Group of the bookmarks at the top
/// that are in no folder. A Group with nothing kept is none.
fn places(plist: &Plist<'_>, names: &Names<'_>, notes: &mut Notes) -> Result<Vec<Node>, Malformed> {
    let Object::Dict(root) = plist.object(plist.top())? else {
        return Err(Malformed::Kind);
    };
    let Some(children) = plist.get(&root, "Children")? else {
        return Ok(Vec::new());
    };
    let Object::Array(items) = plist.object(children)? else {
        return Err(Malformed::Kind);
    };
    let mut walk = Walk {
        plist,
        notes,
        seen: HashSet::new(),
    };
    let mut bar = Vec::new();
    let mut groups = Vec::new();
    let mut loose = Vec::new();
    for at in plist.refs(items) {
        let Some(item) = walk.first(at?)? else {
            continue;
        };
        match item {
            Item::Folder {
                title,
                children,
                hidden,
            } => {
                let name = match title.as_deref() {
                    Some(BAR) => {
                        bar.extend(walk.inside(children, 0)?);
                        continue;
                    }
                    Some(MENU) => names.menu.to_owned(),
                    Some(READING_LIST) => names.reading_list.to_owned(),
                    _ if hidden => continue,
                    _ => title.unwrap_or_default(),
                };
                let rows = walk.inside(children, 0)?;
                if !rows.is_empty() {
                    groups.push(Node::Group {
                        name,
                        children: rows,
                    });
                }
            }
            Item::Bookmark { title, address } => loose.extend(walk.bookmark(title, address)),
            other => walk.count(&other),
        }
    }
    let mut sites = bar;
    sites.extend(groups);
    if !loose.is_empty() {
        sites.push(Node::Group {
            name: names.other.to_owned(),
            children: loose,
        });
    }
    Ok(sites)
}

/// The walk down Safari's tree: what it counts, and the items it has read,
/// so that an item listed twice, or a folder that holds itself, is read once.
struct Walk<'p, 'b, 'n> {
    plist: &'p Plist<'b>,
    notes: &'n mut Notes,
    seen: HashSet<Ref>,
}

impl Walk<'_, '_, '_> {
    /// An item, the first time it is met; counted, and nothing, after.
    fn first(&mut self, at: Ref) -> Result<Option<Item>, Malformed> {
        if !self.seen.insert(at) {
            self.notes.add("safari.item_repeated");
            return Ok(None);
        }
        item(self.plist, at).map(Some)
    }

    /// A folder's items as the portable file's rows: a bookmark of the web
    /// a Site, a folder a Group of its own rows.
    fn inside(&mut self, children: Option<Ref>, depth: usize) -> Result<Vec<Node>, Malformed> {
        if depth >= MAX_DEPTH {
            self.notes.add("safari.too_deep");
            return Ok(Vec::new());
        }
        let Some(children) = children else {
            return Ok(Vec::new());
        };
        let plist = self.plist;
        let Object::Array(items) = plist.object(children)? else {
            self.notes.add("safari.item_malformed");
            return Ok(Vec::new());
        };
        let mut nodes = Vec::new();
        for at in plist.refs(items) {
            let Some(item) = self.first(at?)? else {
                continue;
            };
            match item {
                Item::Folder {
                    title, children, ..
                } => {
                    let rows = self.inside(children, depth + 1)?;
                    nodes.push(Node::Group {
                        name: title.unwrap_or_default(),
                        children: rows,
                    });
                }
                Item::Bookmark { title, address } => nodes.extend(self.bookmark(title, address)),
                other => self.count(&other),
            }
        }
        Ok(nodes)
    }

    /// A bookmark as a Site, where its address is of the web; counted where
    /// it is not, or where it has none.
    fn bookmark(&mut self, title: String, address: Option<String>) -> Option<Node> {
        let Some(address) = address else {
            self.notes.add("safari.item_malformed");
            return None;
        };
        let Some(address) = json::web_address(Some(&address)) else {
            self.notes.add("safari.address_not_web");
            return None;
        };
        Some(Node::Site {
            title,
            address,
            added_at: None,
        })
    }

    /// An item that is neither a folder nor a bookmark: Safari's own entries
    /// are skipped, as nobody's; anything else is counted.
    fn count(&mut self, item: &Item) {
        match item {
            Item::Unknown => self.notes.add("safari.item_unknown"),
            Item::Broken => self.notes.add("safari.item_malformed"),
            Item::Folder { .. } | Item::Bookmark { .. } | Item::SafarisOwn => {}
        }
    }
}

/// An item of Safari's, as far as the importer reads it: what it is, by its
/// `WebBookmarkType`, and of a folder its title, its items and whether Safari
/// keeps it out of sight; of a bookmark its title and its address.
fn item(plist: &Plist<'_>, at: Ref) -> Result<Item, Malformed> {
    let Object::Dict(item) = plist.object(at)? else {
        return Ok(Item::Broken);
    };
    let kind = plist.get(&item, "WebBookmarkType")?;
    let is = |what: &str| match kind {
        Some(kind) => plist.is_text(kind, what),
        None => Ok(false),
    };
    if is(FOLDER)? {
        let hidden = match plist.get(&item, "ShouldOmitFromUI")? {
            Some(value) => plist.object(value)? == Object::Bool(true),
            None => false,
        };
        return Ok(Item::Folder {
            title: text(plist, &item, "Title")?,
            children: plist.get(&item, "Children")?,
            hidden,
        });
    }
    if is(BOOKMARK)? {
        let title = match plist.get(&item, "URIDictionary")? {
            Some(uri) => match plist.object(uri)? {
                Object::Dict(uri) => text(plist, &uri, "title")?,
                _ => None,
            },
            None => None,
        };
        return Ok(Item::Bookmark {
            title: title.unwrap_or_default(),
            address: text(plist, &item, "URLString")?,
        });
    }
    Ok(if is(SAFARIS_OWN)? {
        Item::SafarisOwn
    } else {
        Item::Unknown
    })
}

/// A dictionary's string for a key: nothing where it has none, or where it
/// is no string.
fn text<'a>(plist: &Plist<'a>, dict: &Dict<'a>, key: &str) -> Result<Option<String>, Malformed> {
    match plist.get(dict, key)? {
        Some(value) => plist.string(value),
        None => Ok(None),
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
    use std::collections::BTreeMap;

    use super::*;
    use crate::plist::write::Writer;

    const NAMES: Names<'static> = Names {
        space: "Safari",
        menu: "Bookmarks Menu",
        reading_list: "Reading List",
        other: "Other Bookmarks",
    };

    /// A made-up file in Safari's shape, holding no person's bookmarks, as
    /// Apple's own tool wrote it on macOS 27.2 (`plutil -convert binary1`)
    /// from `full.xml` beside its folder.
    const BOOKMARKS: &[u8] =
        include_bytes!("../../../../Fixtures/import/safari/full/Bookmarks.plist");

    fn site(title: &str, address: &str) -> Node {
        Node::Site {
            title: title.to_owned(),
            address: address.to_owned(),
            added_at: None,
        }
    }

    fn group(name: &str, children: Vec<Node>) -> Node {
        Node::Group {
            name: name.to_owned(),
            children,
        }
    }

    /// A file in Safari's shape written by the test, its items at the top
    /// those `top` writes.
    fn file(top: impl FnOnce(&mut Writer) -> Vec<usize>) -> Vec<u8> {
        let mut writer = Writer::default();
        let items = top(&mut writer);
        let children = writer.array(&items);
        let version = writer.int(1);
        let root = writer.dict(&[("Children", children), ("WebBookmarkFileVersion", version)]);
        writer.finish(root)
    }

    fn bookmark(writer: &mut Writer, title: &str, address: &str) -> usize {
        let title = writer.string(title);
        let uri = writer.dict(&[("title", title)]);
        let address = writer.string(address);
        let kind = writer.string(BOOKMARK);
        writer.dict(&[
            ("URIDictionary", uri),
            ("URLString", address),
            ("WebBookmarkType", kind),
        ])
    }

    fn folder(writer: &mut Writer, title: &str, children: &[usize]) -> usize {
        let list = writer.array(children);
        let title = writer.string(title);
        let kind = writer.string(FOLDER);
        writer.dict(&[
            ("Children", list),
            ("Title", title),
            ("WebBookmarkType", kind),
        ])
    }

    /// Reads bytes as the file in a folder of the test's own: never Safari's.
    fn import_bytes(bytes: &[u8]) -> Result<Portable, ImportError> {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join(FILE), bytes).unwrap();
        import(folder.path(), &NAMES)
    }

    fn sites(file: &Portable) -> &[Node] {
        assert_eq!(file.spaces.len(), 1);
        &file.spaces[0].sites
    }

    fn notes(file: &Portable) -> BTreeMap<String, u64> {
        file.notes
            .iter()
            .map(|note| (note.code.clone(), note.count))
            .collect()
    }

    fn noted(pairs: &[(&str, u64)]) -> BTreeMap<String, u64> {
        pairs
            .iter()
            .map(|&(code, count)| (code.to_owned(), count))
            .collect()
    }

    #[test]
    fn safaris_file_is_one_space_the_favourites_bar_its_sites_and_the_rest_a_group_each() {
        let file = import_bytes(BOOKMARKS).unwrap();
        assert_eq!(file.source.app, "safari");
        assert_eq!(file.spaces[0].name, "Safari");
        assert_eq!(file.login_sets.len(), 1);
        assert_eq!(file.login_sets[0].name, "Safari");
        assert_eq!(file.spaces[0].login_set, file.login_sets[0].key);
        assert!(file.spaces[0].favourites.is_empty());
        assert!(file.spaces[0].tabs.is_empty());
        assert_eq!(
            sites(&file),
            [
                site("News", "https://news.example.com/"),
                group(
                    "Tools",
                    vec![site("Café ☕ shop", "https://shop.example.com/cart")]
                ),
                group(
                    "Bookmarks Menu",
                    vec![site("Docs", "https://docs.example.com/guide")]
                ),
                group("Travel", vec![site("Maps", "https://maps.example.com/")]),
                group(
                    "Reading List",
                    vec![site("A long read", "https://read.example.com/story")]
                ),
                group(
                    "Other Bookmarks",
                    vec![site("Weather", "https://weather.example.com/")]
                ),
            ]
        );
        // The bookmarklet is counted; Safari's own History is not.
        assert_eq!(notes(&file), noted(&[("safari.address_not_web", 1)]));
    }

    #[test]
    fn the_file_is_named_or_found_in_the_folder_given_and_left_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(FILE);
        std::fs::write(&path, BOOKMARKS).unwrap();
        let by_file = import(&path, &NAMES).unwrap();
        let by_folder = import(folder.path(), &NAMES).unwrap();
        assert_eq!(by_file, by_folder);
        assert_eq!(std::fs::read(&path).unwrap(), BOOKMARKS);
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn places_at_the_top_are_found_by_safaris_titles_and_named_as_the_importer_is_told() {
        let bytes = file(|w| {
            // Places Safari names are read even where it keeps them out of
            // sight, as other importers read them.
            let in_list = bookmark(w, "Later", "https://later.example.com/");
            let items = w.array(&[in_list]);
            let title = w.string(READING_LIST);
            let kind = w.string(FOLDER);
            let yes = w.bool(true);
            let list = w.dict(&[
                ("Children", items),
                ("ShouldOmitFromUI", yes),
                ("Title", title),
                ("WebBookmarkType", kind),
            ]);
            let in_menu = bookmark(w, "Menu", "https://menu.example.com/");
            let menu = folder(w, MENU, &[in_menu]);
            let in_bar = bookmark(w, "Bar", "https://bar.example.com/");
            let bar = folder(w, BAR, &[in_bar]);
            let loose = bookmark(w, "Loose", "https://loose.example.com/");
            let in_other = bookmark(w, "Inner", "https://inner.example.com/");
            let other = folder(w, "Projects", &[in_other]);
            // The bar's rows come first wherever the bar is, and the rest in
            // the file's order, the bookmarks in no folder last.
            vec![list, loose, menu, bar, other]
        });
        let names = Names {
            space: "Space",
            menu: "Menu",
            reading_list: "Later",
            other: "Elsewhere",
        };
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join(FILE), bytes).unwrap();
        let file = import(folder.path(), &names).unwrap();
        assert_eq!(file.spaces[0].name, "Space");
        assert_eq!(file.login_sets[0].name, "Space");
        assert_eq!(
            sites(&file),
            [
                site("Bar", "https://bar.example.com/"),
                group("Later", vec![site("Later", "https://later.example.com/")]),
                group("Menu", vec![site("Menu", "https://menu.example.com/")]),
                group(
                    "Projects",
                    vec![site("Inner", "https://inner.example.com/")]
                ),
                group(
                    "Elsewhere",
                    vec![site("Loose", "https://loose.example.com/")]
                ),
            ]
        );
    }

    #[test]
    fn what_is_not_kept_is_counted_and_safaris_own_entries_and_what_it_hides_are_skipped() {
        let bytes = file(|w| {
            let web = bookmark(w, "Web", "https://web.example.com/");
            let script = bookmark(w, "Script", "javascript:alert(1)");
            let local = bookmark(w, "Local", "file:///Users/someone/page.html");
            // A bookmark with no address.
            let title = w.string("No address");
            let uri = w.dict(&[("title", title)]);
            let kind = w.string(BOOKMARK);
            let no_address = w.dict(&[("URIDictionary", uri), ("WebBookmarkType", kind)]);
            // A bookmark with no title is kept, with none.
            let address = w.string("https://untitled.example.com/");
            let kind = w.string(BOOKMARK);
            let untitled = w.dict(&[("URLString", address), ("WebBookmarkType", kind)]);
            // A kind Safari may add one day, an item that is no dictionary,
            // and a folder whose items are no list.
            let kind = w.string("WebBookmarkTypeSomethingNew");
            let unknown = w.dict(&[("WebBookmarkType", kind)]);
            let not_a_dict = w.string("an item");
            let title = w.string("Odd");
            let kind = w.string(FOLDER);
            let not_a_list = w.string("children");
            let odd = w.dict(&[
                ("Children", not_a_list),
                ("Title", title),
                ("WebBookmarkType", kind),
            ]);
            let bar = folder(
                w,
                BAR,
                &[
                    web, script, local, no_address, untitled, unknown, not_a_dict, odd,
                ],
            );
            // Safari's own History, and a folder it keeps out of sight.
            let title = w.string("History");
            let kind = w.string(SAFARIS_OWN);
            let history = w.dict(&[("Title", title), ("WebBookmarkType", kind)]);
            let hidden_site = bookmark(w, "Hidden", "https://hidden.example.com/");
            let list = w.array(&[hidden_site]);
            let title = w.string("Internal");
            let kind = w.string(FOLDER);
            let yes = w.bool(true);
            let hidden = w.dict(&[
                ("Children", list),
                ("ShouldOmitFromUI", yes),
                ("Title", title),
                ("WebBookmarkType", kind),
            ]);
            // One it says is not kept out of sight is read.
            let shown_site = bookmark(w, "Shown", "https://shown.example.com/");
            let list = w.array(&[shown_site]);
            let title = w.string("Shown");
            let kind = w.string(FOLDER);
            let no = w.bool(false);
            let shown = w.dict(&[
                ("Children", list),
                ("ShouldOmitFromUI", no),
                ("Title", title),
                ("WebBookmarkType", kind),
            ]);
            // A folder at the top with nothing kept is no Group.
            let empty_script = bookmark(w, "Script", "javascript:void(0)");
            let empty = folder(w, "Empty", &[empty_script]);
            vec![history, bar, hidden, shown, empty]
        });
        let file = import_bytes(&bytes).unwrap();
        assert_eq!(
            sites(&file),
            [
                site("Web", "https://web.example.com/"),
                site("", "https://untitled.example.com/"),
                group("Odd", vec![]),
                group("Shown", vec![site("Shown", "https://shown.example.com/")]),
            ]
        );
        assert_eq!(
            notes(&file),
            noted(&[
                ("safari.address_not_web", 3),
                ("safari.item_malformed", 3),
                ("safari.item_unknown", 1),
            ])
        );
    }

    #[test]
    fn folders_are_read_32_deep_and_no_deeper() {
        let deep = |levels: usize| {
            file(|w| {
                let mut inner = bookmark(w, "Deep", "https://deep.example.com/");
                for _ in 0..levels {
                    inner = folder(w, "Level", &[inner]);
                }
                vec![folder(w, BAR, &[inner])]
            })
        };
        let depth = |mut nodes: &[Node]| {
            let mut levels = 0;
            loop {
                match nodes {
                    [Node::Group { children, .. }] => {
                        levels += 1;
                        nodes = children.as_slice();
                    }
                    [Node::Site { .. }] => return Some(levels),
                    _ => return None,
                }
            }
        };
        // In the bar: 31 folders, one in another, and the bookmark in the
        // last.
        let file = import_bytes(&deep(MAX_DEPTH - 1)).unwrap();
        assert_eq!(depth(sites(&file)), Some(MAX_DEPTH - 1));
        assert!(file.notes.is_empty());
        let file = import_bytes(&deep(MAX_DEPTH)).unwrap();
        assert_eq!(depth(sites(&file)), None);
        assert_eq!(notes(&file), noted(&[("safari.too_deep", 1)]));
    }

    #[test]
    fn an_item_listed_twice_or_a_folder_that_holds_itself_is_read_once() {
        let bytes = file(|w| {
            let once = bookmark(w, "Once", "https://once.example.com/");
            let children_key = w.string("Children");
            let title_key = w.string("Title");
            let kind_key = w.string("WebBookmarkType");
            let title = w.string("Loop");
            let kind = w.string(FOLDER);
            // The folder is written after its list of items, which holds it
            // thirty times, and the bookmark thirty: read item by item,
            // without a memory of what was read, it would never end.
            let looped = w.next() + 1;
            let mut items = vec![once; 30];
            items.extend(vec![looped; 30]);
            let list = w.array(&items);
            let folder_at =
                w.dict_of(&[(children_key, list), (title_key, title), (kind_key, kind)]);
            assert_eq!(folder_at, looped);
            vec![folder(w, BAR, &[looped, once])]
        });
        let file = import_bytes(&bytes).unwrap();
        assert_eq!(
            sites(&file),
            [group(
                "Loop",
                vec![site("Once", "https://once.example.com/")]
            )]
        );
        // Twenty-nine more of the bookmark, thirty of the folder, and the
        // bar's own second listing of the bookmark.
        assert_eq!(notes(&file), noted(&[("safari.item_repeated", 60)]));
    }

    #[test]
    fn a_short_file_that_would_make_a_long_read_is_refused() {
        // A thousand bookmarks that share one long title: Apple's writer
        // shares a string so, and a file meddled with can make one long.
        let shared = |count: usize| {
            file(|w| {
                let title = w.string(&"t".repeat(2_000));
                let uri = w.dict(&[("title", title)]);
                let address = w.string("https://shared.example.com/");
                let kind = w.string(BOOKMARK);
                let uri_key = w.string("URIDictionary");
                let address_key = w.string("URLString");
                let kind_key = w.string("WebBookmarkType");
                let items: Vec<usize> = (0..count)
                    .map(|_| w.dict_of(&[(uri_key, uri), (address_key, address), (kind_key, kind)]))
                    .collect();
                vec![folder(w, BAR, &items)]
            })
        };
        let file = import_bytes(&shared(100)).unwrap();
        assert_eq!(sites(&file).len(), 100);
        let bytes = shared(1_000);
        assert!(bytes.len() < 30_000);
        assert_eq!(
            import_bytes(&bytes).err().map(ImportError::code),
            Some("safari.unreadable")
        );
    }

    #[test]
    fn a_file_that_is_none_of_safaris_or_has_no_bookmarks_is_refused_with_its_code() {
        let code = |bytes: &[u8]| import_bytes(bytes).err().map(ImportError::code);
        // The other form of property list, an export's page of links, and a
        // file cut short.
        assert_eq!(
            code(b"<?xml version=\"1.0\"?><plist version=\"1.0\"><dict/></plist>"),
            Some("safari.unreadable")
        );
        let exported: &[u8] = b"<!DOCTYPE NETSCAPE-Bookmark-file-1>\
            <DL><DT><A HREF=\"https://a.example.com/\">A</A></DL>";
        assert_eq!(code(exported), Some("safari.unreadable"));
        assert_eq!(
            code(&BOOKMARKS[..BOOKMARKS.len() - 1]),
            Some("safari.unreadable")
        );
        // A top object that is no dictionary, and items at the top that are
        // no list.
        let mut writer = Writer::default();
        let top = writer.string("Children");
        assert_eq!(code(&writer.finish(top)), Some("safari.unreadable"));
        let mut writer = Writer::default();
        let children = writer.string("none");
        let root = writer.dict(&[("Children", children)]);
        assert_eq!(code(&writer.finish(root)), Some("safari.unreadable"));
        // Nothing of the web in it, or nothing at all.
        let only_scripts = file(|w| {
            let script = bookmark(w, "Script", "javascript:alert(1)");
            vec![folder(w, BAR, &[script])]
        });
        assert_eq!(code(&only_scripts), Some("safari.no_bookmarks"));
        assert_eq!(code(&file(|_| vec![])), Some("safari.no_bookmarks"));
        let mut writer = Writer::default();
        let root = writer.dict(&[]);
        assert_eq!(code(&writer.finish(root)), Some("safari.no_bookmarks"));
    }

    #[test]
    fn a_file_too_large_missing_or_not_to_be_read_is_said_by_its_code() {
        let folder = tempfile::tempdir().unwrap();
        let code = |path: &Path| import(path, &NAMES).err().map(ImportError::code);
        assert_eq!(
            code(&folder.path().join("nothing.plist")),
            Some("safari.file_missing")
        );
        // A folder without Safari's file in it.
        assert_eq!(code(folder.path()), Some("safari.file_missing"));
        // Larger than any of Safari's, and refused before it is read.
        let large = folder.path().join("large.plist");
        std::fs::File::create(&large)
            .unwrap()
            .set_len(MAX_FILE + 1)
            .unwrap();
        assert_eq!(code(&large), Some("safari.too_large"));
        // One that says no size, and never ends: read no further than the
        // limit.
        #[cfg(unix)]
        assert_eq!(code(Path::new("/dev/zero")), Some("safari.too_large"));
        // A file the system will not let it read, as macOS will not let a
        // program without Full Disk Access read Safari's.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let guarded = folder.path().join("guarded.plist");
            std::fs::write(&guarded, BOOKMARKS).unwrap();
            std::fs::set_permissions(&guarded, std::fs::Permissions::from_mode(0o000)).unwrap();
            // Whoever may read anything (root) reads it all the same.
            if std::fs::File::open(&guarded).is_err() {
                assert_eq!(code(&guarded), Some("safari.not_permitted"));
            }
            std::fs::set_permissions(&guarded, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
    }
}
