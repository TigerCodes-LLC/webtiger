//! A file of bookmarks another browser exported (099): the "Netscape bookmark
//! file" that Chrome, Edge, Brave, Firefox and Safari write when told to
//! export their bookmarks, read as a file the import page is given (085).
//!
//! It is read as a browser reads it, forgivingly: tags and attributes in any
//! case, entities decoded, line breaks of no account. Of it only folders (a
//! heading and the list after it) and bookmarks (links) are kept; the rest is
//! skipped. It becomes one Space: the bookmarks of the folder the file marks
//! as the toolbar's its Sites, every other folder a Group, and the bookmarks
//! in no folder a Group named as the file's heading names it. Nothing here
//! makes a word of its own, and nothing here logs: a file's titles and
//! addresses are a person's.

use crate::{LoginSet, Node, Portable, Space};

/// The first line every such file has, in small letters.
const DOCTYPE: &str = "<!doctype netscape-bookmark-file-1>";

/// The most lists deep a folder is a folder of its own: real files are
/// shallow, and a file meddled with may not be.
const MAX_DEPTH: usize = 32;

/// The longest an entity's name is read: the longest by number, `#x10FFFF`,
/// is eight.
const MAX_ENTITY: usize = 10;

/// What a file of bookmarks says it came from, and the key of its Space's
/// logins.
pub const SOURCE: &str = "bookmarks";

/// Whether a file's text is a file of bookmarks: its first line, after a
/// byte-order mark and white space, says so, in any case.
#[must_use]
pub fn is_bookmarks_file(text: &str) -> bool {
    let text = text.trim_start_matches('\u{feff}').trim_start();
    text.get(..DOCTYPE.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(DOCTYPE))
}

/// Reads a file of bookmarks into a portable file of one Space, named as the
/// file's title names it, with logins of its own; or of none, where the file
/// has no bookmark.
#[must_use]
pub fn read(text: &str) -> Portable {
    let mut reader = Reader::default();
    reader.read(text);
    let Reader {
        title,
        heading,
        top,
        ..
    } = reader;

    // The first folder of the top level the file marks as the toolbar's is
    // opened out; every other folder is a Group, and what is in no folder is
    // one Group, last.
    let mut toolbar: Option<Folder> = None;
    let mut folders = Vec::new();
    let mut loose = Vec::new();
    for item in top {
        match item {
            Item::Folder(folder) if folder.toolbar && toolbar.is_none() => toolbar = Some(folder),
            Item::Folder(folder) => folders.push(node(Item::Folder(folder))),
            bookmark @ Item::Bookmark { .. } => loose.push(node(bookmark)),
        }
    }
    let mut sites: Vec<Node> = toolbar
        .map(|folder| folder.items.into_iter().map(node).collect())
        .unwrap_or_default();
    sites.extend(folders);
    match heading {
        Some(name) if !loose.is_empty() => sites.push(Node::Group {
            name,
            children: loose,
        }),
        _ => sites.extend(loose),
    }

    let mut file = Portable::new(SOURCE);
    if sites.iter().any(has_bookmark) {
        let name = title.unwrap_or_default();
        file.login_sets.push(LoginSet {
            key: SOURCE.to_owned(),
            name: name.clone(),
        });
        file.spaces.push(Space {
            name,
            icon: None,
            colour: None,
            login_set: SOURCE.to_owned(),
            favourites: Vec::new(),
            sites,
            tabs: Vec::new(),
        });
    }
    file
}

/// Whether a row is a bookmark, or a folder with one in it somewhere.
fn has_bookmark(node: &Node) -> bool {
    match node {
        Node::Site { .. } => true,
        Node::Group { children, .. } => children.iter().any(has_bookmark),
    }
}

/// A row of the file as the portable file's: a bookmark a Site, a folder a
/// Group. A Site keeps no time it was added (085).
fn node(item: Item) -> Node {
    match item {
        Item::Bookmark { title, address } => Node::Site {
            title,
            address,
            added_at: None,
        },
        Item::Folder(folder) => Node::Group {
            name: folder.name,
            children: folder.items.into_iter().map(node).collect(),
        },
    }
}

/// A bookmark or a folder, as the file has it.
enum Item {
    Bookmark { title: String, address: String },
    Folder(Folder),
}

#[derive(Default)]
struct Folder {
    name: String,
    /// The file marks it as the toolbar's (`PERSONAL_TOOLBAR_FOLDER="true"`).
    toolbar: bool,
    items: Vec<Item>,
}

/// What text is being gathered for, until its tag is closed.
enum Gathering {
    Title,
    Heading,
    Folder { toolbar: bool },
    Link { address: String },
}

#[derive(Default)]
struct Reader {
    title: Option<String>,
    heading: Option<String>,
    /// The rows of the file's top level.
    top: Vec<Item>,
    /// The folders whose lists are open, the innermost last; each with how
    /// many lists that are no folder of their own (too deep, or with no
    /// heading before them) are open within it, their rows its own. Such a
    /// list at the top level, the file's own among them, is nothing to keep:
    /// its rows are the top level's.
    open: Vec<(Folder, usize)>,
    /// A folder whose heading was read, and whose list has not begun.
    waiting: Option<Folder>,
    gathering: Option<(Gathering, String)>,
}

impl Reader {
    fn read(&mut self, text: &str) {
        for token in (Tokens { rest: text }) {
            match token {
                Token::Text(text) => {
                    if let Some((_, gathered)) = &mut self.gathering {
                        gathered.push_str(text);
                    }
                }
                Token::Open(name, attributes) => self.opened(&name, &attributes),
                Token::Close(name) => match name.as_str() {
                    "title" | "h1" | "h3" | "a" => self.finish(),
                    "dl" => {
                        self.finish();
                        self.settle();
                        self.close_list();
                    }
                    _ => {}
                },
            }
        }
        self.finish();
        self.settle();
        while let Some((folder, _)) = self.open.pop() {
            self.current().push(Item::Folder(folder));
        }
    }

    /// A tag is opened.
    fn opened(&mut self, name: &str, attributes: &[(String, &str)]) {
        // A tag that begins a part of the file ends whatever was being
        // gathered: a title or a link that was never closed.
        if matches!(
            name,
            "title" | "h1" | "h3" | "a" | "dl" | "dt" | "dd" | "hr"
        ) {
            self.finish();
        }
        match name {
            "title" => self.gathering = Some((Gathering::Title, String::new())),
            "h1" => self.gathering = Some((Gathering::Heading, String::new())),
            "h3" => {
                self.settle();
                let toolbar = attribute(attributes, "personal_toolbar_folder")
                    .is_some_and(|value| value.eq_ignore_ascii_case("true"));
                self.gathering = Some((Gathering::Folder { toolbar }, String::new()));
            }
            "a" => {
                self.settle();
                // A link with no address is no bookmark.
                if let Some(address) = attribute(attributes, "href") {
                    let address = decode(address).trim().to_owned();
                    self.gathering = Some((Gathering::Link { address }, String::new()));
                }
            }
            "dl" => self.settle_into_list(),
            _ => {}
        }
    }

    /// Ends what was being gathered, and keeps it.
    fn finish(&mut self) {
        let Some((gathering, gathered)) = self.gathering.take() else {
            return;
        };
        let text = tidy(&decode(&gathered));
        match gathering {
            Gathering::Title => {
                if self.title.is_none() && !text.is_empty() {
                    self.title = Some(text);
                }
            }
            Gathering::Heading => {
                if self.heading.is_none() && !text.is_empty() {
                    self.heading = Some(text);
                }
            }
            Gathering::Folder { toolbar } => {
                self.waiting = Some(Folder {
                    name: text,
                    toolbar,
                    items: Vec::new(),
                });
            }
            Gathering::Link { address } => self.current().push(Item::Bookmark {
                title: text,
                address,
            }),
        }
    }

    /// A folder whose heading came with no list: kept, empty, where it was.
    fn settle(&mut self) {
        if let Some(folder) = self.waiting.take() {
            self.current().push(Item::Folder(folder));
        }
    }

    /// A list begins: the waiting folder's, where it is not too deep; else
    /// one that is no folder of its own, whose rows are the folder's that
    /// holds it.
    fn settle_into_list(&mut self) {
        if let Some(folder) = self.waiting.take()
            && self.open.len() < MAX_DEPTH
        {
            self.open.push((folder, 0));
            return;
        }
        if let Some((_, through)) = self.open.last_mut() {
            *through += 1;
        }
    }

    /// A list ends: one that is no folder of its own is nothing, and a
    /// folder's is kept in the folder that holds it. One closed that was
    /// never opened is nothing.
    fn close_list(&mut self) {
        match self.open.last_mut() {
            Some((_, through)) if *through > 0 => *through -= 1,
            Some(_) => {
                if let Some((folder, _)) = self.open.pop() {
                    self.current().push(Item::Folder(folder));
                }
            }
            None => {}
        }
    }

    /// The rows of the innermost folder open, or of the top level.
    fn current(&mut self) -> &mut Vec<Item> {
        match self.open.last_mut() {
            Some((folder, _)) => &mut folder.items,
            None => &mut self.top,
        }
    }
}

/// The value of a tag's attribute, by its name in small letters.
fn attribute<'a>(attributes: &[(String, &'a str)], name: &str) -> Option<&'a str> {
    attributes
        .iter()
        .find(|(each, _)| each == name)
        .map(|(_, value)| *value)
}

/// A name or a title as it is shown: its white space one space, and none at
/// either end.
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Text with its entities made the characters they stand for: five by name,
/// and any by its number. One not known is kept as it is written.
fn decode(text: &str) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        decoded.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        // Looked for no further than the longest name, so that a text of many
        // `&` and no `;` is read in a time that grows with its length.
        let entity = after
            .char_indices()
            .take(MAX_ENTITY + 1)
            .find(|(_, character)| *character == ';')
            .and_then(|(end, _)| entity(&after[..end]).map(|character| (character, end)));
        match entity {
            Some((character, end)) => {
                decoded.push(character);
                rest = &after[end + 1..];
            }
            None => {
                decoded.push('&');
                rest = after;
            }
        }
    }
    decoded.push_str(rest);
    decoded
}

/// The character an entity stands for, by its name or its number.
fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = name.strip_prefix('#')?;
            let value = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(value).filter(|character| *character != '\0')
        }
    }
}

/// A part of the file's text.
enum Token<'a> {
    /// A tag opened: its name in small letters, and its attributes, each name
    /// in small letters with its value as written.
    Open(String, Vec<(String, &'a str)>),
    /// A tag closed: its name in small letters.
    Close(String),
    /// Text between tags, as written.
    Text(&'a str),
}

/// The file's text as tags and the text between them. A comment, the
/// file's first line and what is like it are skipped; a `<` that begins no
/// tag is text.
struct Tokens<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        loop {
            if self.rest.is_empty() {
                return None;
            }
            let Some(at) = self.rest.find('<') else {
                let text = self.rest;
                self.rest = "";
                return Some(Token::Text(text));
            };
            if at > 0 {
                let (text, rest) = self.rest.split_at(at);
                self.rest = rest;
                return Some(Token::Text(text));
            }
            if let Some(after) = self.rest.strip_prefix("<!--") {
                self.rest = after.find("-->").map_or("", |end| &after[end + 3..]);
                continue;
            }
            if self.rest.starts_with("<!") || self.rest.starts_with("<?") {
                self.rest = self.rest.find('>').map_or("", |end| &self.rest[end + 1..]);
                continue;
            }
            let (closing, after) = match self.rest.strip_prefix("</") {
                Some(after) => (true, after),
                None => (false, &self.rest[1..]),
            };
            if !after.starts_with(|character: char| character.is_ascii_alphabetic()) {
                let (text, rest) = self.rest.split_at(1);
                self.rest = rest;
                return Some(Token::Text(text));
            }
            let length = after
                .find(|character: char| !character.is_ascii_alphanumeric())
                .unwrap_or(after.len());
            let name = after[..length].to_ascii_lowercase();
            let (attributes, rest) = attributes(&after[length..]);
            self.rest = rest;
            return Some(if closing {
                Token::Close(name)
            } else {
                Token::Open(name, attributes)
            });
        }
    }
}

/// A tag's attributes, up to the `>` that ends it (one within quotes ends
/// nothing), and what follows the tag.
fn attributes(text: &str) -> (Vec<(String, &str)>, &str) {
    let mut found = Vec::new();
    let mut rest = text;
    loop {
        rest = rest
            .trim_start_matches(|character: char| character.is_whitespace() || character == '/');
        if rest.is_empty() {
            return (found, rest);
        }
        if let Some(after) = rest.strip_prefix('>') {
            return (found, after);
        }
        let length = rest
            .find(|character: char| {
                character.is_whitespace() || matches!(character, '=' | '>' | '/')
            })
            .unwrap_or(rest.len());
        if length == 0 {
            // An `=` with no name before it.
            rest = &rest[1..];
            continue;
        }
        let name = rest[..length].to_ascii_lowercase();
        rest = rest[length..].trim_start();
        let mut value = "";
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            if let Some(quote) = after
                .chars()
                .next()
                .filter(|first| matches!(first, '"' | '\''))
            {
                let inside = &after[1..];
                let end = inside.find(quote).unwrap_or(inside.len());
                value = &inside[..end];
                rest = inside.get(end + 1..).unwrap_or("");
            } else {
                let end = after
                    .find(|character: char| character.is_whitespace() || character == '>')
                    .unwrap_or(after.len());
                value = &after[..end];
                rest = &after[end..];
            }
        }
        found.push((name, value));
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
    use super::*;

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

    /// The one Space a file makes, and its name.
    fn only(text: &str) -> (String, Vec<Node>) {
        let file = read(text);
        assert_eq!(file.source.app, "bookmarks");
        assert_eq!(file.spaces.len(), 1, "one Space");
        let space = file.spaces.into_iter().next().unwrap();
        assert_eq!(
            file.login_sets,
            [LoginSet {
                key: space.login_set.clone(),
                name: space.name.clone(),
            }],
            "logins of its own"
        );
        assert!(space.favourites.is_empty() && space.tabs.is_empty());
        (space.name, space.sites)
    }

    /// A file's first lines, as the browsers write them, then these rows.
    fn file(rows: &str) -> String {
        format!(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n{rows}\n</DL><p>\n"
        )
    }

    #[test]
    fn a_file_as_chrome_writes_it_is_one_space_its_bar_its_sites_and_the_rest_a_group() {
        // As Chromium writes it: lines that end in a carriage return, the bar
        // marked, the other and the mobile bookmarks in no folder, icons, and
        // in an address only a quotation mark made an entity.
        let text = "<!DOCTYPE NETSCAPE-Bookmark-file-1>\r\n\
            <!-- This is an automatically generated file.\r\n     It will be read and overwritten.\r\n     DO NOT EDIT! -->\r\n\
            <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\r\n\
            <TITLE>Bookmarks</TITLE>\r\n<H1>Bookmarks</H1>\r\n<DL><p>\r\n\
            \x20   <DT><H3 ADD_DATE=\"1655526400\" LAST_MODIFIED=\"1655526400\" PERSONAL_TOOLBAR_FOLDER=\"true\">Bookmarks bar</H3>\r\n\
            \x20   <DL><p>\r\n\
            \x20       <DT><A HREF=\"https://mail.example.com/\" ADD_DATE=\"1655526400\" ICON=\"data:image/png;base64,iVBORw0KGgo=\">Mail &amp; calendar</A>\r\n\
            \x20       <DT><H3 ADD_DATE=\"1655526400\" LAST_MODIFIED=\"0\">Work</H3>\r\n\
            \x20       <DL><p>\r\n\
            \x20           <DT><A HREF=\"https://board.example.com/?q=&quot;open&quot;&a=1>2\" ADD_DATE=\"1655526400\">Board</A>\r\n\
            \x20       </DL><p>\r\n\
            \x20   </DL><p>\r\n\
            \x20   <DT><A HREF=\"https://news.example.com/\" ADD_DATE=\"1655526400\">News</A>\r\n\
            \x20   <DT><A HREF=\"https://phone.example.com/\" ADD_DATE=\"1655526400\">Phone &lt;3</A>\r\n\
            </DL><p>\r\n";
        assert!(is_bookmarks_file(text));
        let (name, sites) = only(text);
        assert_eq!(name, "Bookmarks");
        assert_eq!(
            sites,
            [
                site("Mail & calendar", "https://mail.example.com/"),
                group(
                    "Work",
                    vec![site("Board", "https://board.example.com/?q=\"open\"&a=1>2")]
                ),
                group(
                    "Bookmarks",
                    vec![
                        site("News", "https://news.example.com/"),
                        site("Phone <3", "https://phone.example.com/"),
                    ]
                ),
            ]
        );
    }

    #[test]
    fn a_file_as_firefox_writes_it_has_its_toolbar_its_menu_and_its_other_bookmarks() {
        // As Firefox writes it: a second meta, its own heading for its menu,
        // whose bookmarks are in no folder, its toolbar and its other
        // bookmarks marked, a separator on the line of the next bookmark,
        // keywords and tags, and a quotation mark in an address written %22.
        let text = "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
            <!-- This is an automatically generated file.\n     It will be read and overwritten.\n     DO NOT EDIT! -->\n\
            <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
            <meta http-equiv=\"Content-Security-Policy\"\n      content=\"default-src 'self'; script-src 'none'; img-src data: *; object-src 'none'\"></meta>\n\
            <TITLE>Bookmarks</TITLE>\n<H1>Lesezeichen-Menü</H1>\n\n<DL><p>\n\
            \x20   <DT><H3 ADD_DATE=\"1655526400\" LAST_MODIFIED=\"1655526400\">Mozilla Firefox</H3>\n\
            \x20   <DL><p>\n\
            \x20       <DT><A HREF=\"https://help.example.org/\" ADD_DATE=\"1655526400\" LAST_MODIFIED=\"1655526400\" ICON_URI=\"https://help.example.org/favicon.ico\">Get Help</A>\n\
            \x20   </DL><p>\n\
            \x20   <HR>    <DT><A HREF=\"https://wiki.example.org/\" ADD_DATE=\"1655526400\" SHORTCUTURL=\"w\" TAGS=\"reading,reference\">Quiet wiki</A>\n\
            \x20   <DT><H3 ADD_DATE=\"1655526400\" LAST_MODIFIED=\"1655526400\" PERSONAL_TOOLBAR_FOLDER=\"true\">Lesezeichen-Symbolleiste</H3>\n\
            \x20   <DL><p>\n\
            \x20       <DT><A HREF=\"https://mail.example.com/%22quoted%22\" ADD_DATE=\"1655526400\">Ada&#39;s mail</A>\n\
            \x20   </DL><p>\n\
            \x20   <DT><H3 ADD_DATE=\"1655526400\" LAST_MODIFIED=\"1655526400\" UNFILED_BOOKMARKS_FOLDER=\"true\">Weitere Lesezeichen</H3>\n\
            \x20   <DL><p>\n\
            \x20       <DT><A HREF=\"https://handbook.example.net/\" ADD_DATE=\"1655526400\">Handbook</A>\n\
            \x20   </DL><p>\n\
            </DL>\n";
        let (name, sites) = only(text);
        assert_eq!(name, "Bookmarks");
        assert_eq!(
            sites,
            [
                site("Ada's mail", "https://mail.example.com/%22quoted%22"),
                group(
                    "Mozilla Firefox",
                    vec![site("Get Help", "https://help.example.org/")]
                ),
                group(
                    "Weitere Lesezeichen",
                    vec![site("Handbook", "https://handbook.example.net/")]
                ),
                group(
                    "Lesezeichen-Menü",
                    vec![site("Quiet wiki", "https://wiki.example.org/")]
                ),
            ]
        );
    }

    #[test]
    fn folders_within_folders_and_empty_ones_are_kept_as_the_file_has_them() {
        let (_, sites) = only(&file(
            "<DT><H3>Outer</H3>\n<DL><p>\n\
             <DT><H3>Middle</H3>\n<DL><p>\n\
             <DT><H3>Inner</H3>\n<DL><p>\n<DT><A HREF=\"https://deep.example.com/\">Deep</A>\n</DL><p>\n\
             </DL><p>\n\
             <DT><H3>Empty</H3>\n<DL><p>\n</DL><p>\n\
             <DT><H3>Bare</H3>\n\
             <DT><A HREF=\"https://after.example.com/\">After</A>\n\
             </DL><p>",
        ));
        assert_eq!(
            sites,
            [group(
                "Outer",
                vec![
                    group(
                        "Middle",
                        vec![group(
                            "Inner",
                            vec![site("Deep", "https://deep.example.com/")]
                        )]
                    ),
                    group("Empty", Vec::new()),
                    // A heading with no list after it: an empty folder, where
                    // it was.
                    group("Bare", Vec::new()),
                    site("After", "https://after.example.com/"),
                ]
            )]
        );

        // A list with no heading within a folder is no folder: its rows are
        // the folder's, and the folder is open after it.
        let (_, sites) = only(&file(
            "<DT><H3>Folder</H3>\n<DL><p>\n\
             <DL><p>\n<DT><A HREF=\"https://in.example.com/\">In a list with no heading</A>\n</DL><p>\n\
             <DT><A HREF=\"https://after.example.com/\">After it</A>\n\
             </DL><p>",
        ));
        assert_eq!(
            sites,
            [group(
                "Folder",
                vec![
                    site("In a list with no heading", "https://in.example.com/"),
                    site("After it", "https://after.example.com/"),
                ]
            )]
        );
    }

    #[test]
    fn with_no_heading_the_bookmarks_in_no_folder_are_sites_and_with_no_title_the_space_has_no_name()
     {
        let text = "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<DL><p>\n\
            <DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Bar</H3>\n<DL><p>\n<DT><A HREF=\"https://bar.example.com/\">Bar site</A>\n</DL><p>\n\
            <DT><A HREF=\"https://loose.example.com/\">Loose</A>\n\
            <DT><H3>Folder</H3>\n<DL><p>\n<DT><A HREF=\"https://inside.example.com/\">Inside</A>\n</DL><p>\n\
            </DL><p>\n";
        let (name, sites) = only(text);
        assert_eq!(name, "", "nameless, as 085 makes a Space with none");
        assert_eq!(
            sites,
            [
                site("Bar site", "https://bar.example.com/"),
                group(
                    "Folder",
                    vec![site("Inside", "https://inside.example.com/")]
                ),
                site("Loose", "https://loose.example.com/"),
            ]
        );

        // A heading that is only white space is none.
        let (_, sites) = only(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<TITLE>Bookmarks</TITLE><H1>  </H1>\n<DL><p>\n\
             <DT><A HREF=\"https://loose.example.com/\">Loose</A>\n</DL><p>\n",
        );
        assert_eq!(sites, [site("Loose", "https://loose.example.com/")]);
    }

    #[test]
    fn the_toolbar_is_the_first_folder_of_the_top_level_marked_as_it() {
        // One marked "false", before it, is no toolbar; the mark is read in
        // any case; and one marked within it, or after it, is a Group.
        let (_, sites) = only(&file(
            "<DT><H3 PERSONAL_TOOLBAR_FOLDER=\"false\">Not a bar</H3>\n<DL><p>\n<DT><A HREF=\"https://not.example.com/\">Not</A>\n</DL><p>\n\
             <DT><H3 PERSONAL_TOOLBAR_FOLDER=\"TRUE\">First bar</H3>\n<DL><p>\n\
             <DT><A HREF=\"https://first.example.com/\">First</A>\n\
             <DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Inner bar</H3>\n<DL><p>\n<DT><A HREF=\"https://inner.example.com/\">Inner</A>\n</DL><p>\n\
             </DL><p>\n\
             <DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Second bar</H3>\n<DL><p>\n<DT><A HREF=\"https://second.example.com/\">Second</A>\n</DL><p>",
        ));
        assert_eq!(
            sites,
            [
                site("First", "https://first.example.com/"),
                group(
                    "Inner bar",
                    vec![site("Inner", "https://inner.example.com/")]
                ),
                group("Not a bar", vec![site("Not", "https://not.example.com/")]),
                group(
                    "Second bar",
                    vec![site("Second", "https://second.example.com/")]
                ),
            ]
        );
    }

    #[test]
    fn entities_are_decoded_and_one_not_known_is_kept_as_it_is_written() {
        let (_, sites) = only(&file(
            "<DT><A HREF=\"https://a.example.com/?x=1&amp;y=2\">&amp; &lt; &gt; &quot; &apos; &#39; &#x263A; &#9731;</A>\n\
             <DT><A HREF=\"https://b.example.com/\">&copy; &#0; &#xD800; &#xZZ; & alone &amp no end &#123456789012;</A>",
        ));
        assert_eq!(
            sites,
            [group(
                "Bookmarks",
                vec![
                    site("& < > \" ' ' ☺ ☃", "https://a.example.com/?x=1&y=2"),
                    site(
                        "&copy; &#0; &#xD800; &#xZZ; & alone &amp no end &#123456789012;",
                        "https://b.example.com/"
                    ),
                ]
            )]
        );
    }

    #[test]
    fn white_space_within_a_name_or_a_title_is_one_space_and_tags_within_it_are_skipped() {
        let (_, sites) = only(&file(
            "<DT><H3>\n   Two\t\tfolder   words  </H3>\n<DL><p>\n\
             <DT><A HREF=\"  https://a.example.com/  \">  A\n   title <B>in bold</B>  </A>\n</DL><p>",
        ));
        assert_eq!(
            sites,
            [group(
                "Two folder words",
                vec![site("A title in bold", "https://a.example.com/")]
            )]
        );
    }

    #[test]
    fn tags_and_attributes_are_read_in_any_case_and_values_in_any_quotes_or_none() {
        let (_, sites) = only(
            "<!doctype netscape-bookmark-file-1>\n<title>Mine</title>\n<dl><p>\n\
             <dt><h3 personal_toolbar_folder=TRUE>Bar</h3>\n<dl><p>\n\
             <dt><a href='https://single.example.com/'>Single</a>\n\
             <Dt><A Href=https://bare.example.com/path Add_Date=1>Bare</A>\n\
             <DT><a HREF = \"https://spaced.example.com/\" >Spaced</a >\n\
             </dl><p>\n</dl>\n",
        );
        assert_eq!(
            sites,
            [
                site("Single", "https://single.example.com/"),
                site("Bare", "https://bare.example.com/path"),
                site("Spaced", "https://spaced.example.com/"),
            ]
        );
    }

    #[test]
    fn what_is_neither_a_bookmark_nor_a_folder_is_skipped() {
        let (_, sites) = only(&file(
            "<!-- <DT><A HREF=\"https://hidden.example.com/\">In a comment</A> -->\n\
             <DT><A NAME=\"anchor\">A link with no address</A>\n\
             <DD>A description, which is no title\n\
             <HR>\n<P>\n<SCRIPT>not run, and no bookmark</SCRIPT>\n\
             <DT><A HREF=\"\">An empty address</A>\n\
             <DT><A HREF=\"javascript:alert(1)\">A script</A>\n\
             a < b, and no tag",
        ));
        // What is a link is handed on, whatever its address: what of it can
        // be a Site is 085's to say, and to count.
        assert_eq!(
            sites,
            [group(
                "Bookmarks",
                vec![
                    site("An empty address", ""),
                    site("A script", "javascript:alert(1)"),
                ]
            )]
        );
    }

    #[test]
    fn a_file_is_known_by_its_first_line_and_no_other() {
        assert!(is_bookmarks_file(
            "\u{feff}\n  \t<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<DL>"
        ));
        assert!(is_bookmarks_file("<!doctype netscape-bookmark-file-1>"));
        assert!(!is_bookmarks_file(""));
        assert!(!is_bookmarks_file("<!DOCTYPE NETSCAPE"));
        assert!(!is_bookmarks_file(
            "<!DOCTYPE html>\n<DL><DT><A HREF=\"https://a.example.com/\">A</A>"
        ));
        assert!(!is_bookmarks_file(
            "<DL><p>\n<DT><A HREF=\"https://a.example.com/\">A</A>\n<!DOCTYPE NETSCAPE-Bookmark-file-1>"
        ));
        assert!(!is_bookmarks_file(
            "{\"format\":\"webtiger.portable\",\"version\":1}"
        ));
        // Not at a character's edge where the first line would end.
        assert!(!is_bookmarks_file("<!DOCTYPE NETSCAPE-Bookmark-file-€>"));
    }

    #[test]
    fn a_list_never_closed_ends_with_the_file_and_one_closed_never_opened_is_nothing() {
        let (_, sites) = only(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<H1>Bookmarks</H1>\n</DL><p>\n</DL>\n<DL><p>\n\
             <DT><H3>Open</H3>\n<DL><p>\n\
             <DT><H3>Still open</H3>\n<DL><p>\n<DT><A HREF=\"https://in.example.com/\">In",
        );
        assert_eq!(
            sites,
            [group(
                "Open",
                vec![group(
                    "Still open",
                    vec![site("In", "https://in.example.com/")]
                )]
            )]
        );

        // A link never closed ends where the next row begins.
        let (_, sites) = only(&file(
            "<DT><A HREF=\"https://one.example.com/\">One\n<DT><A HREF=\"https://two.example.com/\">Two</A>",
        ));
        assert_eq!(
            sites,
            [group(
                "Bookmarks",
                vec![
                    site("One", "https://one.example.com/"),
                    site("Two", "https://two.example.com/"),
                ]
            )]
        );
    }

    #[test]
    fn a_folder_more_than_32_lists_deep_is_no_folder_of_its_own() {
        let nested = |levels: usize| {
            let mut rows = String::new();
            for level in 0..levels {
                rows.push_str(&format!("<DT><H3>Level {level}</H3>\n<DL><p>\n"));
            }
            rows.push_str("<DT><A HREF=\"https://bottom.example.com/\">Bottom</A>\n");
            for _ in 0..levels {
                rows.push_str("</DL><p>\n");
            }
            let (_, sites) = only(&file(&rows));
            sites
        };
        // How many folders deep the bottom bookmark is, and in which.
        let depth = |sites: &[Node]| {
            let mut depth = 0;
            let mut rows = sites.to_vec();
            let mut last = String::new();
            while let [Node::Group { name, children }] = rows.as_slice() {
                depth += 1;
                last.clone_from(name);
                rows = children.clone();
            }
            assert_eq!(rows, [site("Bottom", "https://bottom.example.com/")]);
            (depth, last)
        };
        assert_eq!(
            depth(&nested(MAX_DEPTH)),
            (MAX_DEPTH, "Level 31".to_owned())
        );
        assert_eq!(
            depth(&nested(MAX_DEPTH + 3)),
            (MAX_DEPTH, "Level 31".to_owned()),
            "kept in the folder that holds them"
        );
    }

    #[test]
    fn a_file_meddled_with_is_read_in_a_time_that_grows_with_its_size() {
        // A title of a million `&` and no `;`; and in a folder, a hundred
        // thousand lists with no heading, each left open, each with a bookmark.
        let mut rows = format!(
            "<DT><A HREF=\"https://a.example.com/\">{}</A>\n<DT><H3>Folder</H3>\n<DL><p>\n",
            "&".repeat(1_000_000)
        );
        for _ in 0..100_000 {
            rows.push_str("<DL><p><DT><A HREF=\"https://b.example.com/\">B</A>\n");
        }
        let started = std::time::Instant::now();
        let (_, sites) = only(&file(&rows));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(10),
            "{:?}",
            started.elapsed()
        );
        let [
            Node::Group {
                name: folder,
                children: inside,
            },
            Node::Group {
                children: loose, ..
            },
        ] = sites.as_slice()
        else {
            panic!("two Groups: {}", sites.len());
        };
        assert_eq!(folder, "Folder");
        assert_eq!(inside.len(), 100_000, "each bookmark kept in the folder");
        assert!(matches!(loose.as_slice(), [Node::Site { title, .. }] if title.len() == 1_000_000));
    }

    #[test]
    fn a_file_with_no_bookmark_is_no_space() {
        for text in [
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>",
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n</DL><p>\n",
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n<DL><p>\n<DT><H3>Empty</H3>\n<DL><p>\n<DT><H3>Emptier</H3>\n</DL><p>\n</DL><p>\n",
        ] {
            let file = read(text);
            assert_eq!(file.source.app, "bookmarks");
            assert!(file.spaces.is_empty() && file.login_sets.is_empty());
        }
    }

    #[test]
    fn the_portable_file_it_makes_is_read_back_as_it_was() {
        let file = read(&file(
            "<DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Bar</H3>\n<DL><p>\n<DT><A HREF=\"https://a.example.com/\">A</A>\n</DL><p>\n\
             <DT><A HREF=\"https://b.example.com/\">B</A>",
        ));
        assert_eq!(Portable::from_json(&file.to_json()).unwrap(), file);
    }
}
