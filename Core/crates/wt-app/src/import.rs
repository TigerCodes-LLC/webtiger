//! An imported file becomes Spaces (085): a portable file (002 §6), handed
//! over by a shell in parts, is read; what it holds and what would be left
//! out of it are said as counts; and, when the shell says so, its Spaces
//! are made, each with its Favourites, its Groups and their Sites, and its
//! tabs, all asleep; and with the tabs the file says were put away, in its
//! Archive (086). The file's link rules that name one of its Spaces are
//! kept with them (087 §3.7).
//!
//! A file is another program's writing: nothing in it is trusted. An address
//! is kept only when it is one of the web's; a name is tidied as a typed one
//! is; how many of anything there may be is this module's to say. Nothing
//! of a file is logged, and what is said of it is counts, codes, and the
//! names its Spaces would have.
//!
//! The file's own format is not read here: whoever has its reader hands the
//! app what a file says ([`ImportFile`]), as the blocker's readings are
//! handed to Guard.

use std::collections::BTreeMap;

use wt_core::{
    Address, MOST_LINK_RULES, MOST_SPACES, Timestamp, link_rule_pattern, nearest_space_colour,
    next_space_colour, space_icon, space_name,
};
use wt_proto::v1::{Ack, ImportApplied, ImportNote, ImportRead, ReadImport, response};
use wt_store::{
    ImportedArchived, ImportedLogins, ImportedRule, ImportedSpace, MAX_ARCHIVED, SavedGroup,
    SavedTab, Space,
};

use crate::app::App;
use crate::error::AppError;
use crate::model::{MOST_FAVOURITES, MOST_GROUPS};

/// The most of a file that is gathered (085 §3.3).
pub(crate) const MOST_BYTES: usize = 32 * 1024 * 1024;

/// The most rows a Space of a file is given (085 D7): the row the plan's
/// budget is measured at.
pub(crate) const MOST_ROWS: usize = 5_000;

/// The longest title kept, in characters; and the longest address, in bytes.
const LONGEST_TITLE: usize = 300;
const LONGEST_ADDRESS: usize = 8_192;

/// What a file to be made into Spaces says (002 §6), as its reader hands it
/// over: nothing of it tidied, checked or counted yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportFile {
    /// The app the file says it came from.
    pub source: String,
    pub spaces: Vec<ImportSpace>,
    /// Its link rules (087 §3.7), in its order.
    pub link_rules: Vec<ImportRule>,
    /// How many Tweaks it has: which are not read yet.
    pub tweaks: usize,
    /// The tabs it says were put away (086).
    pub archive: Vec<ImportArchived>,
    /// What the file says was left out when it was written: codes and how
    /// many.
    pub notes: Vec<(String, u64)>,
}

/// A Space of a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportSpace {
    pub name: String,
    /// `#RRGGBB`, when it has a colour.
    pub colour: Option<String>,
    pub icon: ImportIcon,
    /// The file's name for its login set: Spaces that say the same one
    /// share logins.
    pub logins: String,
    pub favourites: Vec<ImportNode>,
    pub sites: Vec<ImportNode>,
    pub tabs: Vec<ImportTab>,
}

/// A Space's icon in a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ImportIcon {
    #[default]
    None,
    Emoji(String),
    /// A name out of another app's own set of icons, or of a system's.
    Other,
}

/// A row of a file's saved tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportNode {
    Group {
        name: String,
        children: Vec<ImportNode>,
    },
    Site {
        title: String,
        address: String,
    },
}

/// A tab of a file that is no Site.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportTab {
    pub title: String,
    pub address: String,
    /// When it was last used, in milliseconds since 1970, where the file
    /// says.
    pub last_active_at: Option<i64>,
}

/// A link rule of a file (087 §3.7).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportRule {
    /// What it looks for.
    pub pattern: String,
    /// How: true when the address is to be the text ("equals"), false when
    /// it is to have it in it ("contains").
    pub is: bool,
    /// The Space of the file it sends an address to, by that Space's place
    /// among the file's, from nought. `None` for a rule that names no Space:
    /// one for the Space last used, or for another app's small window.
    pub space: Option<usize>,
}

/// A tab a file says was put away (086).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportArchived {
    pub title: String,
    pub address: String,
    /// When it was put away, in milliseconds since 1970, where the file
    /// says.
    pub archived_at: Option<i64>,
    /// The Space of the file it came from, by that Space's place among the
    /// file's, from nought; where the file says.
    pub space: Option<usize>,
}

/// Who reads a file: its bytes in, what it says out, or the code it is
/// refused with ("portable.malformed", "portable.wrong_format",
/// "portable.newer").
pub type ImportReader = std::rc::Rc<dyn Fn(&[u8]) -> Result<ImportFile, &'static str>>;

/// A file that is being gathered, or that has been read to its end.
#[derive(Default)]
pub(crate) struct Importing {
    /// What has come of a file whose end has not.
    gathered: Vec<u8>,
    /// The file that was read, until its Spaces are made or it is dropped.
    read: Option<ImportFile>,
}

/// What would be left out of a file, or changed: codes, and how many of each.
#[derive(Default)]
struct LeftOut(BTreeMap<&'static str, u64>);

impl LeftOut {
    fn count(&mut self, code: &'static str, many: usize) {
        if many > 0 {
            *self.0.entry(code).or_default() += u64::try_from(many).unwrap_or(u64::MAX);
        }
    }

    fn of(&self, code: &str) -> u64 {
        self.0.get(code).copied().unwrap_or(0)
    }
}

/// The codes of what the core leaves out or changes, in the order they are
/// said.
const CODES: [&str; 13] = [
    "import.spaces_over",
    "import.spaces_named_as_one_there_is",
    "import.addresses_refused",
    "import.rows_over",
    "import.favourites_over",
    "import.groups_flattened",
    "import.groups_unnamed",
    "import.groups_over",
    "import.icons_not_kept",
    "import.link_rules",
    "import.tweaks",
    "import.archived_over",
    "import.archived_without_space",
];

/// A Space of a file as it would be made.
struct Planned {
    name: String,
    /// The colour its own colour is nearest; none when it has none, and is
    /// to be given one as any new Space is.
    colour: Option<&'static str>,
    icon: &'static str,
    /// The file's name for its login set: Spaces that say the same one
    /// share logins.
    logins: String,
    groups: Vec<SavedGroup>,
    /// Its row as a session keeps one, in a row's order, an empty tab in
    /// front at its end.
    row: Vec<SavedTab>,
    favourites: usize,
    sites: usize,
    tabs: usize,
    /// What its Archive would list (086), the oldest first.
    archive: Vec<ImportedArchived>,
}

/// What a file would be made into, against the Spaces and the rules there
/// are.
struct Plan {
    spaces: Vec<Planned>,
    /// The file's link rules that would be kept (087 §3.7), in its order.
    rules: Vec<ImportedRule>,
    left_out: LeftOut,
}

/// An address of a file, when it is one of the web's and no longer than an
/// address may be: as the core writes it.
fn web(address: &str) -> Option<String> {
    if address.len() > LONGEST_ADDRESS {
        return None;
    }
    Address::parse(address)
        .ok()
        .filter(|address| matches!(address.scheme(), "http" | "https"))
        .map(|address| address.as_str().to_owned())
}

/// A title of a file as it is kept: one line, with nothing in it that is
/// not shown, and no longer than a title may be.
fn title(written: &str) -> String {
    let tidy = written
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let cut: String = tidy.chars().take(LONGEST_TITLE).collect();
    cut.trim_end().to_owned()
}

/// A Site of a file, asleep at its home: named by its title, or by its
/// address's host where it has none.
fn site(address: String, written: &str) -> SavedTab {
    let mut name = title(written);
    if name.is_empty() {
        name = Address::parse(&address)
            .ok()
            .and_then(|address| address.host().map(str::to_owned))
            .unwrap_or_default();
    }
    SavedTab {
        url: address.clone(),
        title: name.clone(),
        front: false,
        home: address,
        name,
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

/// The Sites of a row as a file's tree has them: those in no Group, and
/// each Group's, Group by Group.
#[derive(Default)]
struct Tree {
    groups: Vec<SavedGroup>,
    /// Each Site with the Group it is in, by that Group's place from one;
    /// nought for none. In the order the file has them.
    sites: Vec<(u32, String, String)>,
}

impl Tree {
    /// Takes in the rows of a file's tree that are in `group` (nought: in
    /// none). `inside`: they are a Group's own rows.
    fn take(&mut self, nodes: &[ImportNode], group: u32, inside: bool, left_out: &mut LeftOut) {
        for node in nodes {
            match node {
                ImportNode::Site { title, address } => match web(address) {
                    Some(address) => self.sites.push((group, address, title.clone())),
                    None => left_out.count("import.addresses_refused", 1),
                },
                ImportNode::Group { name, children } => {
                    if inside {
                        // WebTiger's Groups do not nest (D6): it is a Group
                        // of its own, after the one it was in.
                        left_out.count("import.groups_flattened", 1);
                    }
                    let own = match space_name(name) {
                        // A Group with no name is none: its Sites are where
                        // it was.
                        None => {
                            left_out.count("import.groups_unnamed", 1);
                            group
                        }
                        Some(_) if self.groups.len() >= MOST_GROUPS => {
                            left_out.count("import.groups_over", 1);
                            0
                        }
                        Some(name) => {
                            self.groups.push(SavedGroup {
                                name,
                                colour: String::new(),
                                // Shut (D5): a long row is read as its Groups'
                                // names.
                                shut: true,
                            });
                            u32::try_from(self.groups.len()).unwrap_or(0)
                        }
                    };
                    self.take(children, own, true, left_out);
                }
            }
        }
    }
}

/// The Sites a file has as a Space's Favourites, in order: every Site of
/// them, whatever Groups the file put them in (a row of tiles has none).
fn tiles(nodes: &[ImportNode], found: &mut Vec<(String, String)>, left_out: &mut LeftOut) {
    for node in nodes {
        match node {
            ImportNode::Site { title, address } => match web(address) {
                Some(address) => found.push((address, title.clone())),
                None => left_out.count("import.addresses_refused", 1),
            },
            ImportNode::Group { children, .. } => tiles(children, found, left_out),
        }
    }
}

/// A Space of a file as it would be made: its row in a row's order (the
/// Favourites; the Sites in no Group; each Group's Sites, Group by Group;
/// the tabs), no longer than a row may be, with an empty tab in front at
/// its end (D3).
fn planned(space: &ImportSpace, now: Timestamp, left_out: &mut LeftOut) -> Planned {
    let mut favourites = Vec::new();
    tiles(&space.favourites, &mut favourites, left_out);
    let mut tree = Tree::default();
    tree.take(&space.sites, 0, false, left_out);
    // Favourites past the most a row has are Sites in no Group, before the
    // tree's own: none is lost.
    let over = favourites.split_off(favourites.len().min(MOST_FAVOURITES));
    left_out.count("import.favourites_over", over.len());
    let mut row: Vec<SavedTab> = Vec::new();
    for (address, written) in favourites {
        let mut tile = site(address, &written);
        tile.favourite = true;
        row.push(tile);
    }
    for (address, written) in over {
        row.push(site(address, &written));
    }
    // A row's order: the Sites in no Group, then each Group's.
    let groups = u32::try_from(tree.groups.len()).unwrap_or(0);
    for group in 0..=groups {
        for (_, address, written) in tree.sites.iter().filter(|(of, _, _)| *of == group) {
            let mut one = site(address.clone(), written);
            one.group = group;
            row.push(one);
        }
    }
    for tab in &space.tabs {
        let Some(address) = web(&tab.address) else {
            left_out.count("import.addresses_refused", 1);
            continue;
        };
        row.push(SavedTab {
            url: address,
            title: title(&tab.title),
            front: false,
            home: String::new(),
            name: String::new(),
            group: 0,
            favourite: false,
            // When it was last used, where the file says and it is no time
            // to come; now, otherwise.
            shown_at: tab
                .last_active_at
                .filter(|at| (1..=now.0).contains(at))
                .unwrap_or(now.0),
            state: 0,
            split: 0,
            split_place: 0,
            split_share: 0,
            site_key: 0,
        });
    }
    // No longer than a row may be (D7): what is past it is left out, the
    // tabs before the Sites and the Sites before the Favourites.
    left_out.count("import.rows_over", row.len().saturating_sub(MOST_ROWS));
    row.truncate(MOST_ROWS);
    // What it has of each, counted of what is kept.
    let favourites = row.iter().filter(|one| one.favourite).count();
    let sites = row
        .iter()
        .filter(|one| !one.favourite && !one.home.is_empty())
        .count();
    let tabs = row.len() - favourites - sites;
    // It opens on an empty tab (D3): nothing of it loads until something is
    // chosen.
    row.push(SavedTab {
        url: String::new(),
        title: String::new(),
        front: true,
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
    });
    let icon = match &space.icon {
        ImportIcon::Emoji(emoji) => space_icon(emoji).unwrap_or(""),
        ImportIcon::None | ImportIcon::Other => "",
    };
    left_out.count(
        "import.icons_not_kept",
        usize::from(space.icon != ImportIcon::None && icon.is_empty()),
    );
    Planned {
        name: space_name(&space.name).unwrap_or_default(),
        colour: space.colour.as_deref().and_then(nearest_space_colour),
        icon,
        logins: space.logins.clone(),
        groups: tree.groups,
        row,
        favourites,
        sites,
        tabs,
        archive: Vec::new(),
    }
}

/// Puts the tabs a file says were put away (086 §3) in the Archives of the
/// Spaces that would be made: each in the Archive of the Space it came
/// from; one for which the file names no Space of its own, in the first's
/// (D1). An Archive has them oldest first, and of more than it keeps, the
/// newest (D2).
fn put_away(file: &ImportFile, spaces: &mut [Planned], now: Timestamp, left_out: &mut LeftOut) {
    for entry in &file.archive {
        let place = entry
            .space
            .filter(|place| *place < file.spaces.len())
            .unwrap_or(0);
        // A Space that is not made has no Archive, and no other Space is
        // given what was never in it (D5).
        let Some(space) = spaces.get_mut(place) else {
            left_out.count("import.archived_without_space", 1);
            continue;
        };
        let Some(url) = web(&entry.address) else {
            left_out.count("import.addresses_refused", 1);
            continue;
        };
        space.archive.push(ImportedArchived {
            url,
            title: title(&entry.title),
            // When the file says, where that is no time to come; now,
            // otherwise (D3).
            tidied_at: entry
                .archived_at
                .filter(|at| (1..=now.0).contains(at))
                .unwrap_or(now.0),
        });
    }
    for space in spaces {
        // The oldest first, and those of one time in the file's order: the
        // newest is the last an Archive is given, and the first it shows.
        space.archive.sort_by_key(|entry| entry.tidied_at);
        let over = space.archive.len().saturating_sub(MAX_ARCHIVED);
        left_out.count("import.archived_over", over);
        space.archive.drain(..over);
    }
}

/// The link rules of a file that would be kept (087 §3.7), in its order:
/// those for a Space of the file that would be made, with something to look
/// for that a rule may have, each once, as many as there is room for beside
/// the `kept` rules there are. The rest are counted.
fn rules(file: &ImportFile, made: usize, kept: usize, left_out: &mut LeftOut) -> Vec<ImportedRule> {
    let mut rules: Vec<ImportedRule> = Vec::new();
    for rule in &file.link_rules {
        let planned = rule
            .space
            // A Space of the file, and one that would be made.
            .filter(|place| *place < file.spaces.len() && *place < made)
            .and_then(|space| {
                let pattern = link_rule_pattern(&rule.pattern).ok()?;
                Some(ImportedRule {
                    pattern,
                    is: rule.is,
                    space,
                })
            })
            // One rule is never there twice; and no more than there may be.
            .filter(|planned| !rules.contains(planned))
            .filter(|_| kept + rules.len() < MOST_LINK_RULES);
        match planned {
            Some(planned) => rules.push(planned),
            None => left_out.count("import.link_rules", 1),
        }
    }
    rules
}

/// What a file would be made into, with the Spaces there are, and `kept`
/// link rules: the first of its Spaces that there is room for, in its
/// order.
fn plan(file: &ImportFile, there: &[Space], kept: usize, now: Timestamp) -> Plan {
    let mut left_out = LeftOut::default();
    let room = MOST_SPACES.saturating_sub(there.len());
    left_out.count("import.spaces_over", file.spaces.len().saturating_sub(room));
    let mut spaces: Vec<Planned> = file
        .spaces
        .iter()
        .take(room)
        .map(|space| planned(space, now, &mut left_out))
        .collect();
    left_out.count(
        "import.spaces_named_as_one_there_is",
        spaces
            .iter()
            .filter(|space| {
                !space.name.is_empty() && there.iter().any(|other| other.name == space.name)
            })
            .count(),
    );
    let rules = rules(file, spaces.len(), kept, &mut left_out);
    left_out.count("import.tweaks", file.tweaks);
    put_away(file, &mut spaces, now, &mut left_out);
    Plan {
        spaces,
        rules,
        left_out,
    }
}

/// A word a file says of itself (the app it came from, a note's code), when
/// it is a plain one: lower-case letters, digits, dots, dashes and
/// underscores, and no longer than `longest`.
fn plain(word: &str, longest: usize) -> Option<&str> {
    let plain = !word.is_empty()
        && word.len() <= longest
        && word.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
        });
    plain.then_some(word)
}

impl App {
    /// Has `reader` read the files that are handed over to be made into
    /// Spaces (085). With no reader, none is read.
    pub(crate) fn on_import_read(&self, reader: ImportReader) {
        *self.import_reader.borrow_mut() = Some(reader);
    }

    /// Takes in some of a file (085 §4). With its last part the file is
    /// read, and what it holds is said. Nothing is made.
    pub(crate) fn read_import(&self, read: &ReadImport) -> Result<response::Kind, AppError> {
        let reader = self
            .import_reader
            .borrow()
            .clone()
            .ok_or_else(|| AppError::new("import.unavailable"))?;
        let mut importing = self.importing.borrow_mut();
        // The first part after a last one begins another file.
        if importing.read.is_some() {
            *importing = Importing::default();
        }
        if importing.gathered.len().saturating_add(read.part.len()) > MOST_BYTES {
            *importing = Importing::default();
            return Err(AppError::new("import.too_large"));
        }
        importing.gathered.extend_from_slice(&read.part);
        if !read.last {
            return Ok(response::Kind::Ack(Ack {}));
        }
        let bytes = std::mem::take(&mut importing.gathered);
        let file = reader(&bytes).map_err(AppError::new)?;
        let kept = self.store.borrow().link_rules()?.len();
        let plan = plan(&file, self.state.borrow().spaces(), kept, self.clock.now());
        let count = |many: usize| u32::try_from(many).unwrap_or(u32::MAX);
        let mut said: Vec<ImportNote> = CODES
            .iter()
            .map(|code| (*code, plan.left_out.of(code)))
            .filter(|(_, count)| *count > 0)
            .map(|(code, count)| ImportNote {
                code: code.to_owned(),
                count,
            })
            .collect();
        // And what the file says was left out when it was written, as it
        // says it: a plain code, and how many.
        said.extend(
            file.notes
                .iter()
                .filter(|(_, count)| *count > 0)
                .filter_map(|(code, count)| {
                    plain(code, 64).map(|code| ImportNote {
                        code: format!("file.{code}"),
                        count: *count,
                    })
                }),
        );
        let answer = ImportRead {
            source: plain(&file.source, 32).unwrap_or_default().to_owned(),
            space_names: plan.spaces.iter().map(|space| space.name.clone()).collect(),
            groups: count(plan.spaces.iter().map(|space| space.groups.len()).sum()),
            sites: count(plan.spaces.iter().map(|space| space.sites).sum()),
            favourites: count(plan.spaces.iter().map(|space| space.favourites).sum()),
            tabs: count(plan.spaces.iter().map(|space| space.tabs).sum()),
            archived: count(plan.spaces.iter().map(|space| space.archive.len()).sum()),
            link_rules: count(plan.rules.len()),
            left_out: said,
        };
        importing.read = Some(file);
        Ok(response::Kind::ImportRead(answer))
    }

    /// Makes the Spaces of the file that was read (085 §4), all of them or
    /// none, and forgets the file.
    pub(crate) fn apply_import(&self) -> Result<response::Kind, AppError> {
        let file = self
            .importing
            .borrow_mut()
            .read
            .take()
            .ok_or_else(|| AppError::new("import.nothing_read"))?;
        let now = self.clock.now();
        // Against the Spaces and the rules there are now, which may be more
        // than when the file was read.
        let kept = self.store.borrow().link_rules()?.len();
        let (plan, mut colours) = {
            let state = self.state.borrow();
            let there = state.spaces();
            if !file.spaces.is_empty() && there.len() >= MOST_SPACES {
                return Err(AppError::new("import.no_room"));
            }
            let colours: Vec<&str> = there
                .iter()
                .filter_map(|space| wt_core::space_colour(&space.colour))
                .collect();
            (plan(&file, there, kept, now), colours)
        };
        // Spaces that name one login set share it (§3.1): the first of them
        // has a new one, which nobody has had.
        let mut shared: BTreeMap<&str, usize> = BTreeMap::new();
        let mut spaces = Vec::with_capacity(plan.spaces.len());
        let mut rows = Vec::with_capacity(plan.spaces.len());
        for (place, space) in plan.spaces.iter().enumerate() {
            let logins = match shared.get(space.logins.as_str()) {
                Some(first) => ImportedLogins::SameAs(*first),
                None => {
                    shared.insert(space.logins.as_str(), place);
                    ImportedLogins::Own(
                        (self.new_login_set)().ok_or_else(|| AppError::new("space.random"))?,
                    )
                }
            };
            // Its own colour's nearest; or, with none, the first that no
            // Space has, those of this file among them.
            let colour = space
                .colour
                .unwrap_or_else(|| next_space_colour(colours.iter().copied()));
            colours.push(colour);
            // Its Sites are given their keys (113), as a tab kept is.
            let mut row = space.row.clone();
            self.state.borrow_mut().give_site_keys(&mut row);
            spaces.push(ImportedSpace {
                name: space.name.clone(),
                colour: colour.to_owned(),
                icon: space.icon.to_owned(),
                logins,
                groups: space.groups.clone(),
                tabs: row.clone(),
                archive: space.archive.clone(),
            });
            rows.push((row, space.groups.clone()));
        }
        let made = self
            .store
            .borrow_mut()
            .import_spaces(&spaces, &plan.rules, now)?;
        let space_ids = made.iter().map(|space| space.id.get()).collect();
        self.state
            .borrow_mut()
            .spaces_imported(made.into_iter().zip(rows).collect());
        Ok(response::Kind::ImportApplied(ImportApplied { space_ids }))
    }

    /// Drops the file that was read, or is being gathered (085 §4).
    pub(crate) fn forget_import(&self) -> response::Kind {
        *self.importing.borrow_mut() = Importing::default();
        response::Kind::Ack(Ack {})
    }
}
