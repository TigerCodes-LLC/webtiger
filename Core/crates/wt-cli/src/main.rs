//! `webtiger`: the command line.
//!
//! Its commands import another browser's data: `webtiger import arc` (002),
//! `webtiger import chrome`, `edge` and `brave` (098), `webtiger import
//! firefox` (102) and `webtiger import safari` (104). A command line is a shell like any other: the core's
//! crates give it codes and counts, and the words are here. It prints counts
//! and the paths it was given, and never an address or a title from the data
//! it reads.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use wt_import::arc::{Options, default_folder, import};
use wt_import::chromium::{self, Browser};
use wt_import::{Portable, Summary, firefox, safari};

/// The file `import arc` writes when `--out` is not given.
const DEFAULT_OUT: &str = "webtiger-arc-import.json";

/// The names given the Groups that Firefox keeps no names for: Firefox's own
/// words for them, in English, as everything here is said (102 D3).
const FIREFOX_NAMES: firefox::Names<'static> = firefox::Names {
    menu: "Bookmarks Menu",
    unfiled: "Other Bookmarks",
    mobile: "Mobile Bookmarks",
};

/// The names given the places Safari keeps no names for, and its Space: its
/// own words for them, in English, and for the bookmarks in no folder
/// Firefox's (104 D3).
const SAFARI_NAMES: safari::Names<'static> = safari::Names {
    space: "Safari",
    menu: "Bookmarks Menu",
    reading_list: "Reading List",
    other: "Other Bookmarks",
};

/// What a Space is of a browser that has profiles, for one and for more.
const PROFILES: (&str, &str) = (
    "profile, a Space with logins of its own",
    "profiles, each a Space with logins of its own",
);

#[derive(Parser)]
#[command(name = "webtiger", version, about = "WebTiger's command line")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Read another browser's data into a file WebTiger can open
    Import {
        #[command(subcommand)]
        source: Source,
    },
}

#[derive(Subcommand)]
enum Source {
    /// Arc: Spaces, folders, pinned tabs, Favorites, link rules, legacy Boosts
    Arc(ArcArgs),
    /// Chrome: each profile's bookmarks
    Chrome(BrowserArgs),
    /// Edge: each profile's bookmarks
    Edge(BrowserArgs),
    /// Brave: each profile's bookmarks
    Brave(BrowserArgs),
    /// Firefox: each profile's bookmarks
    Firefox(BrowserArgs),
    /// Safari: its bookmarks and its Reading List
    Safari(SafariArgs),
}

#[derive(Args)]
struct BrowserArgs {
    /// The browser's data folder, or a copy of it [default: where it keeps it on this machine]
    #[arg(long, value_name = "FOLDER")]
    from: Option<PathBuf>,
    /// The file to write [default: webtiger-<browser>-import.json]
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Replace the output file if it exists
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct SafariArgs {
    /// Safari's Bookmarks.plist, or its folder [default: where Safari keeps it on this machine]
    #[arg(long, value_name = "FILE")]
    from: Option<PathBuf>,
    /// The file to write [default: webtiger-safari-import.json]
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Replace the output file if it exists
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct ArcArgs {
    /// Arc's data folder, or a copy of it [default: where Arc keeps it on this machine]
    #[arg(long, value_name = "FOLDER")]
    from: Option<PathBuf>,
    /// The file to write [default: webtiger-arc-import.json]
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Replace the output file if it exists
    #[arg(long)]
    force: bool,
    /// Leave out the unpinned tabs under "Today"
    #[arg(long)]
    no_today: bool,
    /// Leave out archived tabs
    #[arg(long)]
    no_archive: bool,
    /// Leave out legacy Boosts
    #[arg(long)]
    no_boosts: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let outcome = match cli.command {
        Command::Import {
            source: Source::Arc(args),
        } => import_arc(&args),
        Command::Import {
            source: Source::Chrome(args),
        } => import_chromium(Browser::Chrome, &args),
        Command::Import {
            source: Source::Edge(args),
        } => import_chromium(Browser::Edge, &args),
        Command::Import {
            source: Source::Brave(args),
        } => import_chromium(Browser::Brave, &args),
        Command::Import {
            source: Source::Firefox(args),
        } => import_firefox(&args),
        Command::Import {
            source: Source::Safari(args),
        } => import_safari(&args),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            // Not eprintln!: it panics when stderr is a closed pipe.
            let _ = writeln!(
                std::io::stderr(),
                "error: {} ({})",
                failure.words,
                failure.code
            );
            ExitCode::FAILURE
        }
    }
}

/// Why a command failed: words for a person and the code behind them.
struct Failure {
    words: String,
    code: &'static str,
}

fn import_arc(args: &ArcArgs) -> Result<(), Failure> {
    let folder = match &args.from {
        Some(folder) => folder.clone(),
        None => default_folder().ok_or_else(|| Failure {
            words: "Arc's data folder was not found on this machine; name it with --from"
                .to_owned(),
            code: "arc.folder_missing",
        })?,
    };
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from(DEFAULT_OUT));
    // Checked before reading, so a long import is not made only to be refused.
    if out.exists() && !args.force {
        return Err(Failure {
            words: format!("{} exists; pass --force to replace it", out.display()),
            code: "import.output_exists",
        });
    }
    let options = Options {
        today: !args.no_today,
        archive: !args.no_archive,
        boosts: !args.no_boosts,
    };
    let file = import(&folder, options).map_err(|error| Failure {
        words: arc_error_words(error.code()).to_owned(),
        code: error.code(),
    })?;
    write_private(&out, &file, args.force).map_err(|()| Failure {
        words: format!("{} could not be written", out.display()),
        code: "import.output_unwritable",
    })?;
    report(&folder, &out, &file.summary());
    Ok(())
}

fn import_chromium(browser: Browser, args: &BrowserArgs) -> Result<(), Failure> {
    let title = browser_title(browser);
    let folder = match &args.from {
        Some(folder) => folder.clone(),
        None => browser.default_folder().ok_or_else(|| Failure {
            words: format!(
                "{title}'s data folder was not found on this machine; name it with --from"
            ),
            code: "chromium.folder_missing",
        })?,
    };
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("webtiger-{}-import.json", browser.name())));
    // Checked before reading, so an import is not made only to be refused.
    if out.exists() && !args.force {
        return Err(Failure {
            words: format!("{} exists; pass --force to replace it", out.display()),
            code: "import.output_exists",
        });
    }
    let file = chromium::import(browser, &folder).map_err(|error| Failure {
        words: chromium_error_words(error.code()).to_owned(),
        code: error.code(),
    })?;
    write_private(&out, &file, args.force).map_err(|()| Failure {
        words: format!("{} could not be written", out.display()),
        code: "import.output_unwritable",
    })?;
    report_browser(
        &format!("Read {title}'s data in {}", folder.display()),
        PROFILES,
        &out,
        &file.summary(),
        "Not read: passwords, cookies, history and open tabs \
         (docs/features/098-importing-from-chromium-browsers.md).",
    );
    Ok(())
}

fn import_firefox(args: &BrowserArgs) -> Result<(), Failure> {
    let folder = match &args.from {
        Some(folder) => folder.clone(),
        None => firefox::default_folder().ok_or_else(|| Failure {
            words: "Firefox's data folder was not found on this machine; name it with --from"
                .to_owned(),
            code: "firefox.folder_missing",
        })?,
    };
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from("webtiger-firefox-import.json"));
    // Checked before reading, so an import is not made only to be refused.
    if out.exists() && !args.force {
        return Err(Failure {
            words: format!("{} exists; pass --force to replace it", out.display()),
            code: "import.output_exists",
        });
    }
    let file = firefox::import(&folder, &FIREFOX_NAMES).map_err(|error| Failure {
        words: firefox_error_words(error.code()).to_owned(),
        code: error.code(),
    })?;
    write_private(&out, &file, args.force).map_err(|()| Failure {
        words: format!("{} could not be written", out.display()),
        code: "import.output_unwritable",
    })?;
    report_browser(
        &format!("Read Firefox's data in {}", folder.display()),
        PROFILES,
        &out,
        &file.summary(),
        "Not read: passwords, cookies, history, open tabs, tags and keywords \
         (docs/features/102-importing-from-firefox.md).",
    );
    Ok(())
}

fn import_safari(args: &SafariArgs) -> Result<(), Failure> {
    // Where no file is named, Safari's own is read; where that is not there, these words.
    let not_found = || Failure {
        words: "Safari's bookmarks were not found on this machine; name the file with --from"
            .to_owned(),
        code: "safari.file_missing",
    };
    let path = match &args.from {
        Some(path) => path.clone(),
        None => safari::default_file().ok_or_else(not_found)?,
    };
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from("webtiger-safari-import.json"));
    // Checked before reading, so an import is not made only to be refused.
    if out.exists() && !args.force {
        return Err(Failure {
            words: format!("{} exists; pass --force to replace it", out.display()),
            code: "import.output_exists",
        });
    }
    let file = safari::import(&path, &SAFARI_NAMES).map_err(|error| {
        if args.from.is_none() && error.code() == "safari.file_missing" {
            return not_found();
        }
        Failure {
            words: safari_error_words(error.code()).to_owned(),
            code: error.code(),
        }
    })?;
    write_private(&out, &file, args.force).map_err(|()| Failure {
        words: format!("{} could not be written", out.display()),
        code: "import.output_unwritable",
    })?;
    report_browser(
        &format!("Read Safari's bookmarks in {}", path.display()),
        (
            "Space, with logins of its own",
            "Spaces, each with logins of its own",
        ),
        &out,
        &file.summary(),
        "Not read: history, passwords, cookies, Tab Groups and open tabs \
         (docs/features/104-importing-from-safari.md).",
    );
    Ok(())
}

/// Writes the portable file. It holds a person's addresses and titles, so on
/// Unix it is readable by its owner alone.
fn write_private(path: &Path, file: &Portable, replace: bool) -> Result<(), ()> {
    let mut open = std::fs::OpenOptions::new();
    open.write(true);
    if replace {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        open.mode(0o600);
    }
    let mut output = open.open(path).map_err(|_| ())?;
    output
        .write_all(file.to_json().as_bytes())
        .map_err(|_| ())?;
    output.sync_all().map_err(|_| ())
}

fn report(folder: &Path, out: &Path, summary: &Summary) {
    let mut lines = vec![
        format!("Read Arc's data in {}", folder.display()),
        format!(
            "  {}, with {}",
            counted(summary.spaces, "Space", "Spaces"),
            counted(summary.login_sets, "set of logins", "sets of logins")
        ),
        format!(
            "  {}, {}, {}, {}",
            counted(summary.groups, "folder", "folders"),
            counted(summary.sites, "pinned tab", "pinned tabs"),
            counted(summary.favourites, "Favorite", "Favorites"),
            counted(summary.tabs, "tab from Today", "tabs from Today")
        ),
        format!(
            "  {}, {}, {}",
            counted(summary.link_rules, "link rule", "link rules"),
            counted(summary.tweaks, "legacy Boost", "legacy Boosts"),
            counted(summary.archived, "archived tab", "archived tabs")
        ),
    ];
    if !summary.notes.is_empty() {
        lines.push("Left out or changed:".to_owned());
        for (code, count) in &summary.notes {
            lines.push(format!("  {count} × {}", note_words(code)));
        }
    }
    lines.push(
        "Not read: Boosts made in Arc's visual editor, and the contents of Easels and Notes \
         (docs/features/002-arc-import.md)."
            .to_owned(),
    );
    lines.push(format!(
        "Wrote {}. It holds your addresses and titles: keep it somewhere private.",
        out.display()
    ));
    let mut stdout = std::io::stdout().lock();
    for line in lines {
        // Not println!: it panics when stdout is a closed pipe.
        let _ = writeln!(stdout, "{line}");
    }
}

/// What an import of a browser's bookmarks found, and what it did not read:
/// `read` says what was read where, and `spaces` what a Space is, for one
/// and for more.
fn report_browser(read: &str, spaces: (&str, &str), out: &Path, summary: &Summary, not_read: &str) {
    let mut lines = vec![
        read.to_owned(),
        format!("  {}", counted(summary.spaces, spaces.0, spaces.1)),
        format!(
            "  {}, {}",
            counted(summary.groups, "folder", "folders"),
            counted(summary.sites, "bookmark", "bookmarks")
        ),
    ];
    if !summary.notes.is_empty() {
        lines.push("Left out or changed:".to_owned());
        for (code, count) in &summary.notes {
            lines.push(format!("  {count} × {}", note_words(code)));
        }
    }
    lines.push(not_read.to_owned());
    lines.push(format!(
        "Wrote {}. It holds your addresses and titles: keep it somewhere private.",
        out.display()
    ));
    let mut stdout = std::io::stdout().lock();
    for line in lines {
        // Not println!: it panics when stdout is a closed pipe.
        let _ = writeln!(stdout, "{line}");
    }
}

fn browser_title(browser: Browser) -> &'static str {
    match browser {
        Browser::Chrome => "Chrome",
        Browser::Edge => "Edge",
        Browser::Brave => "Brave",
    }
}

fn chromium_error_words(code: &str) -> &'static str {
    match code {
        "chromium.folder_missing" => "there is no such folder",
        "chromium.no_bookmarks" => "no profile in the folder has bookmarks that can be read",
        "chromium.bookmarks_encrypted" => {
            "the browser keeps its bookmarks encrypted, with a key the system keeps for you, and \
             this importer does not read them"
        }
        _ => "the import failed",
    }
}

fn firefox_error_words(code: &str) -> &'static str {
    match code {
        "firefox.folder_missing" => "there is no such folder",
        "firefox.no_bookmarks" => "no profile in the folder has bookmarks that can be read",
        _ => "the import failed",
    }
}

fn safari_error_words(code: &str) -> &'static str {
    match code {
        "safari.file_missing" => "there is no such file, nor a folder with Bookmarks.plist in it",
        "safari.not_permitted" => {
            "the system did not let this program read the file. On a Mac, Safari's bookmarks are \
             read only by an app with Full Disk Access (System Settings, Privacy & Security): \
             give it to the app you run this in, or export them from Safari (File, Export, \
             Bookmarks…) and open that file on WebTiger's import page"
        }
        "safari.too_large" => "the file is larger than any of Safari's bookmarks files should be",
        "safari.unreadable" => {
            "the file is not Safari's own bookmarks file, in a form this importer reads (a file \
             of bookmarks Safari exported is opened on WebTiger's import page)"
        }
        "safari.no_bookmarks" => "the file has no bookmarks that can be read",
        _ => "the import failed",
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

fn arc_error_words(code: &str) -> &'static str {
    match code {
        "arc.folder_missing" => "there is no such folder",
        "arc.sidebar_missing" => {
            "the folder has no StorableSidebar.json: it is not Arc's data folder"
        }
        "arc.sidebar_too_large" => "StorableSidebar.json is larger than any sidebar file should be",
        "arc.sidebar_unreadable" => "StorableSidebar.json could not be read",
        "arc.sidebar_malformed" => {
            "StorableSidebar.json is not in a form this importer understands"
        }
        _ => "the import failed",
    }
}

fn note_words(code: &str) -> &str {
    match code {
        "arc.address_skipped" => {
            "address WebTiger cannot open (Arc's own pages, local files, scripts)"
        }
        "arc.easel_skipped" => "Easel (its content is on Arc's servers)",
        "arc.note_skipped" => "Note (its content is not in the sidebar file)",
        "arc.unknown_item_skipped" => "sidebar row of a kind this importer does not know",
        "arc.split_flattened" => "split view kept as its tabs, side by side no longer",
        "arc.favourite_folder_flattened" => "Favorites row with a folder, opened out into its tabs",
        "arc.little_arc_skipped" => "Little Arc window",
        "arc.missing_item" => "row that names an item the file does not have",
        "arc.repeated_item_skipped" => "row listed more than once",
        "arc.too_deep" => "folder nested deeper than 32 levels",
        "arc.rule_unsupported" => "link rule with a condition WebTiger has no match for",
        "arc.rule_space_missing" => "link rule for a Space that no longer exists",
        "arc.link_rules_unreadable" => "link rules file that could not be read",
        "arc.archive_unreadable" => "archive file that could not be read",
        "arc.profiles_unreadable" => "profile list that could not be read",
        "arc.boost_unreadable" => "Boost that could not be read",
        "arc.boost_empty" => "Boost with nothing in it",
        "arc.boost_file_too_large" => "Boost file over 1 MB",
        "chromium.address_not_web" => {
            "bookmark WebTiger cannot open (the browser's own pages, local files, scripts)"
        }
        "chromium.row_unknown" => "bookmark row of a kind this importer does not know",
        "chromium.too_deep" => "folder nested deeper than 32 levels",
        "chromium.bookmarks_unreadable" => "profile whose bookmarks could not be read",
        "chromium.bookmarks_too_large" => {
            "profile whose bookmarks file is larger than any should be"
        }
        "chromium.local_state_unreadable" => "list of profiles that could not be read",
        "chromium.preferences_unreadable" => "profile whose name could not be read",
        "chromium.bookmarks_encrypted" => {
            "set of a profile's bookmarks the browser keeps encrypted, not read (its key is one \
             the system keeps for you)"
        }
        "chromium.plain_copy_older" => {
            "set of a profile's bookmarks read from a plain copy older than the encrypted one: \
             what came after it is not in it"
        }
        "chromium.profile_empty" => "profile with no bookmarks to read, which is no Space",
        "firefox.address_not_web" => {
            "bookmark WebTiger cannot open (Firefox's own pages and queries, local files, scripts)"
        }
        "firefox.separator" => "separator, which holds nothing to keep",
        "firefox.keyword" => {
            "keyword of a bookmark's, which WebTiger has no place for (the bookmark is kept)"
        }
        "firefox.row_unknown" => "bookmark row of a kind this importer does not know",
        "firefox.too_deep" => "folder nested deeper than 32 levels",
        "firefox.profiles_unreadable" => "list of profiles that could not be read",
        "firefox.profile_malformed" => "profile listed without its folder",
        "firefox.profile_outside" => "profile listed in a folder outside Firefox's, not read",
        "firefox.places_too_large" => "profile whose places.sqlite is larger than any should be",
        "firefox.places_unreadable" => {
            "profile whose places.sqlite could not be read (try again, or with Firefox quit)"
        }
        "firefox.profile_empty" => "profile with no bookmarks to read, which is no Space",
        "safari.address_not_web" => {
            "bookmark WebTiger cannot open (local files, scripts, and other addresses not of the \
             web)"
        }
        "safari.item_unknown" => "bookmark row of a kind this importer does not know",
        "safari.item_malformed" => "bookmark row not in a form this importer understands",
        "safari.item_repeated" => "bookmark row listed more than once, read once",
        "safari.too_deep" => "folder nested deeper than 32 levels",
        other => other,
    }
}
