//! An imported file becomes Spaces (085), through the contract, against the
//! scripted engine. The scripted shell stands where the reader of the file's
//! own format stands: what is tested here is what the core does with what a
//! file says. A file is read in parts and says what it holds, as counts; it
//! is made into Spaces only when the core is told; each Space has its
//! Favourites, its Groups and their Sites and its tabs, asleep, and opens on
//! an empty tab; what is not of the web, or past what a row or the app may
//! have, is left out and counted; and nothing that was there is changed.
//! The tabs a file says were put away are in the Archives of the Spaces they
//! came from (086).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::Path;

use wt_app::{
    ImportArchived, ImportFile, ImportIcon, ImportNode, ImportRule, ImportSpace, ImportTab,
};
use wt_core::{MOST_SPACES, SPACE_COLOURS, next_space_colour};
use wt_proto::v1::{
    AddLinkRule, ApplyImport, CreateSpace, ForgetImport, ImportRead, LinkRuleHow, OpenAddress,
    QueryLinkRules, QuerySpaces, ReadImport, SpaceSummary, SwitchSpace, host_request, request,
    response,
};
use wt_store::Store;
use wt_testkit::{FakeShell, run};

const MAIL: &str = "https://mail.example.com/";
const DOCS: &str = "https://docs.example.com/";
const NEWS: &str = "https://news.example.com/";
/// A briefcase: one of the icons a Space can have.
const BRIEFCASE: &str = "\u{1F4BC}";

fn site(title: &str, address: &str) -> ImportNode {
    ImportNode::Site {
        title: title.to_owned(),
        address: address.to_owned(),
    }
}

fn group(name: &str, children: Vec<ImportNode>) -> ImportNode {
    ImportNode::Group {
        name: name.to_owned(),
        children,
    }
}

fn tab(title: &str, address: &str) -> ImportTab {
    ImportTab {
        title: title.to_owned(),
        address: address.to_owned(),
        last_active_at: None,
    }
}

/// A tab a file says was put away: when, where it says, and from which of
/// its Spaces, where it says.
fn put_away(title: &str, address: &str, at: Option<i64>, space: Option<usize>) -> ImportArchived {
    ImportArchived {
        title: title.to_owned(),
        address: address.to_owned(),
        archived_at: at,
        space,
    }
}

/// A link rule of a file: what it looks for, whether the address is to be
/// it, and the Space of the file it names, where it names one.
fn link_rule(pattern: &str, is: bool, space: Option<usize>) -> ImportRule {
    ImportRule {
        pattern: pattern.to_owned(),
        is,
        space,
    }
}

/// A Space of a file, with logins of its own unless another says the same.
fn space(name: &str, logins: &str) -> ImportSpace {
    ImportSpace {
        name: name.to_owned(),
        logins: logins.to_owned(),
        ..ImportSpace::default()
    }
}

/// A file as Arc's importer writes one, of two Spaces: Work, blue, with a
/// briefcase, a Favourite, a Site in no Group, a Group of two Sites with a
/// Group of one inside it, and a tab; and Play, with no colour, an icon of
/// Arc's own, and nothing in it. With a rule for the first Space, and one
/// for another app's small window; a Tweak, which is not read; three tabs
/// that were put away, one from each Space and one that says no Space; and
/// what the file says it left out.
fn arc() -> ImportFile {
    ImportFile {
        source: "arc".to_owned(),
        spaces: vec![
            ImportSpace {
                colour: Some("#0A84FF".to_owned()),
                icon: ImportIcon::Emoji(BRIEFCASE.to_owned()),
                favourites: vec![site("Mail", MAIL)],
                sites: vec![
                    site("Docs", DOCS),
                    group(
                        "Clients",
                        vec![
                            site("Acme", "https://acme.example.com/"),
                            group("Old", vec![site("Zeta", "https://zeta.example.com/")]),
                            site("Bolt", "https://bolt.example.com/"),
                        ],
                    ),
                ],
                tabs: vec![tab("News", NEWS)],
                ..space("Work", "a")
            },
            ImportSpace {
                icon: ImportIcon::Other,
                ..space("Play", "b")
            },
        ],
        link_rules: vec![
            link_rule("jira.example.com", false, Some(0)),
            link_rule("meet", false, None),
        ],
        tweaks: 1,
        archive: vec![
            put_away("Old", "https://old.example.com/", Some(1_000), Some(0)),
            put_away("Lost", "https://lost.example.com/", None, None),
            put_away("Fun", "https://fun.example.com/", Some(2_000), Some(1)),
        ],
        notes: vec![
            ("arc.boosts".to_owned(), 4),
            ("Not A Code".to_owned(), 9),
            ("arc.nothing".to_owned(), 0),
        ],
    }
}

/// A shell whose core reads the bytes `FILE` as `file`, the bytes `NONE` as
/// that file with no Space in it, and any other bytes as no portable file.
fn reading(mut shell: FakeShell, file: ImportFile) -> FakeShell {
    shell.reads_files(move |bytes| match bytes {
        b"FILE" => Ok(file.clone()),
        // The same file with no Space in it.
        b"NONE" => Ok(ImportFile {
            spaces: Vec::new(),
            ..file.clone()
        }),
        _ => Err("portable.malformed"),
    });
    shell.engine.page(MAIL, "Mail");
    shell.engine.page(DOCS, "Docs");
    shell.engine.page(NEWS, "News");
    shell
}

fn fake(file: ImportFile) -> FakeShell {
    reading(FakeShell::fake(), file)
}

fn error_code(answer: response::Kind) -> String {
    match answer {
        response::Kind::Error(error) => error.code,
        other => panic!("expected an error, got {other:?}"),
    }
}

async fn part(shell: &mut FakeShell, bytes: &[u8], last: bool) -> response::Kind {
    shell
        .request(request::Kind::ReadImport(ReadImport {
            part: bytes.to_vec(),
            last,
        }))
        .await
}

/// Hands the file over whole, and has what the core says of it.
async fn read(shell: &mut FakeShell) -> ImportRead {
    match part(shell, b"FILE", true).await {
        response::Kind::ImportRead(said) => said,
        other => panic!("a file that is read is answered with ImportRead, not {other:?}"),
    }
}

async fn apply(shell: &mut FakeShell) -> response::Kind {
    shell
        .request(request::Kind::ApplyImport(ApplyImport {}))
        .await
}

/// Makes the Spaces of the file that was read: their ids.
async fn made(shell: &mut FakeShell) -> Vec<u64> {
    match apply(shell).await {
        response::Kind::ImportApplied(applied) => applied.space_ids,
        other => panic!("ApplyImport answers ImportApplied, not {other:?}"),
    }
}

async fn spaces(shell: &mut FakeShell) -> Vec<SpaceSummary> {
    match shell
        .request(request::Kind::QuerySpaces(QuerySpaces {}))
        .await
    {
        response::Kind::SpacesPage(page) => page.spaces,
        other => panic!("QuerySpaces answers SpacesPage, not {other:?}"),
    }
}

async fn show(shell: &mut FakeShell, window: u64, space: u64) {
    let answer = shell
        .request(request::Kind::SwitchSpace(SwitchSpace {
            window_id: window,
            space_id: space,
        }))
        .await;
    assert!(matches!(answer, response::Kind::Ack(_)), "{answer:?}");
}

/// What was left out, as the core says it: `code=count`, in its order.
fn left_out(said: &ImportRead) -> Vec<String> {
    said.left_out
        .iter()
        .map(|note| format!("{}={}", note.code, note.count))
        .collect()
}

/// The link rules as the core says them, in its order: `how text -> space`.
async fn rules(shell: &mut FakeShell) -> Vec<String> {
    match shell
        .request(request::Kind::QueryLinkRules(QueryLinkRules {}))
        .await
    {
        response::Kind::LinkRules(said) => said
            .rules
            .into_iter()
            .map(|rule| {
                let how = if rule.how == i32::from(LinkRuleHow::Is) {
                    "is"
                } else {
                    "contains"
                };
                format!("{how} {} -> {}", rule.pattern, rule.space_id)
            })
            .collect(),
        other => panic!("QueryLinkRules answers LinkRules, not {other:?}"),
    }
}

/// Adds a link rule that looks in an address, for a Space there is.
async fn add_rule(shell: &mut FakeShell, pattern: &str, space: u64) {
    let answer = shell
        .request(request::Kind::AddLinkRule(AddLinkRule {
            pattern: pattern.to_owned(),
            how: LinkRuleHow::Contains.into(),
            space_id: space,
        }))
        .await;
    assert!(
        matches!(answer, response::Kind::LinkRuleAdded(_)),
        "{answer:?}"
    );
}

/// The names the Archive of the Space a window shows lists, the newest first.
async fn archive(shell: &mut FakeShell, window: u64) -> Vec<String> {
    shell
        .archive(window, 0, 0)
        .await
        .0
        .into_iter()
        .map(|entry| entry.title)
        .collect()
}

/// The tabs a window is told to draw, in order: `*` a Favourite, `+` a Site,
/// its name, `z` asleep, and in brackets the Group it is in.
fn row(shell: &FakeShell, subscription: u64) -> Vec<String> {
    let window = shell.window(subscription);
    window
        .tabs
        .iter()
        .map(|tab| {
            let mark = if tab.favourite {
                "*"
            } else if tab.kept {
                "+"
            } else {
                ""
            };
            let name = if tab.title.is_empty() {
                tab.host.clone()
            } else {
                tab.title.clone()
            };
            let of = window
                .groups
                .iter()
                .find(|one| one.group_id == tab.group_id)
                .map(|one| format!(" [{}]", one.name))
                .unwrap_or_default();
            format!("{mark}{name}{}{of}", if tab.asleep { " z" } else { "" })
        })
        .collect()
}

/// The Groups a window is told of: each by its name, how many Sites it has,
/// and whether it is shut.
fn groups(shell: &FakeShell, subscription: u64) -> Vec<String> {
    shell
        .window(subscription)
        .groups
        .iter()
        .map(|one| {
            format!(
                "{} {}{}",
                one.name,
                one.sites,
                if one.shut { " shut" } else { "" }
            )
        })
        .collect()
}

/// The addresses the shell was asked to load.
fn loads(shell: &FakeShell) -> Vec<String> {
    shell
        .host_requests
        .iter()
        .filter_map(|request| match request {
            host_request::Kind::WebViewLoad(load) => Some(load.url.clone()),
            host_request::Kind::WebViewRestore(restore) => Some(restore.url.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_file_is_read_in_parts_and_says_what_it_holds_and_nothing_is_made() {
    run(async {
        let mut shell = fake(arc());
        let (_window, _tab, _subscription) = shell.open_window().await;
        let before = spaces(&mut shell).await;
        // In parts, in order: each is taken, and nothing is said until the last.
        assert!(matches!(
            part(&mut shell, b"FI", false).await,
            response::Kind::Ack(_)
        ));
        let response::Kind::ImportRead(said) = part(&mut shell, b"LE", true).await else {
            panic!("the last part is answered with what the file holds");
        };
        // Where it came from, the names its Spaces would have, and counts: the
        // Groups (one of them was inside the other), the Sites that are no
        // Favourites, the Favourites, the tabs.
        assert_eq!(said.source, "arc");
        assert_eq!(said.space_names, ["Work", "Play"]);
        assert_eq!(
            (said.groups, said.sites, said.favourites, said.tabs),
            (2, 4, 1, 1)
        );
        // And the tabs that were put away, which their Archives would list;
        // and the rule that names one of its Spaces.
        assert_eq!(said.archived, 3);
        assert_eq!(said.link_rules, 1);
        // What would be left out or changed, in the core's order; and then what
        // the file says of itself, where that is a plain code and a count.
        assert_eq!(
            left_out(&said),
            [
                "import.groups_flattened=1",
                "import.icons_not_kept=1",
                "import.link_rules=1",
                "import.tweaks=1",
                "file.arc.boosts=4",
            ]
        );
        // Nothing was made, and nothing asked of the shell: no Space, no
        // rule, and nothing in the Archive of the Space there is.
        assert_eq!(rules(&mut shell).await, Vec::<String>::new());
        assert_eq!(spaces(&mut shell).await, before);
        assert_eq!(loads(&shell), Vec::<String>::new());
        assert_eq!(shell.archive(_window, 0, 0).await.0, []);
    });
}

#[test]
fn told_to_the_core_makes_the_spaces_each_with_its_row_asleep_and_an_empty_tab_in_front() {
    run(async {
        let mut shell = fake(arc());
        let (window, _tab, subscription) = shell.open_window().await;
        let before = spaces(&mut shell).await;
        let own_colour = before[0].colour.clone();
        read(&mut shell).await;
        let ids = made(&mut shell).await;
        assert_eq!(ids.len(), 2);

        // After the Space there was, which is as it was: each with its name,
        // the nearest colour to its own (and, with none, the first no Space
        // has), its icon where that is one a Space can have, and logins of
        // its own.
        let now = spaces(&mut shell).await;
        assert_eq!(&now[..1], &before[..]);
        assert_eq!(
            now.iter().map(|space| space.space_id).collect::<Vec<_>>(),
            [before[0].space_id, ids[0], ids[1]]
        );
        let (work, play) = (&now[1], &now[2]);
        assert_eq!((work.name.as_str(), play.name.as_str()), ("Work", "Play"));
        assert_eq!(work.colour, "blue");
        assert_eq!(
            play.colour,
            next_space_colour([own_colour.as_str(), "blue"])
        );
        assert_eq!((work.icon.as_str(), play.icon.as_str()), (BRIEFCASE, ""));
        assert_eq!(
            (before[0].logins, work.logins, play.logins),
            (1, 2, 3),
            "each has logins of its own"
        );
        // Making them loaded nothing, and the window shows what it showed.
        assert_eq!(loads(&shell), Vec::<String>::new());
        assert_eq!(shell.window(subscription).space_id, before[0].space_id);

        // Shown, the Space opens on an empty tab: its Favourite, its Site
        // and its tab are asleep, its Groups shut, and nothing is loaded.
        show(&mut shell, window, ids[0]).await;
        assert_eq!(
            row(&shell, subscription),
            ["*Mail z", "+Docs z", "News z", ""]
        );
        assert_eq!(
            groups(&shell, subscription),
            ["Clients 2 shut", "Old 1 shut"]
        );
        let shown = shell.window(subscription);
        let front = shown.tab.clone().unwrap();
        assert_eq!(
            (front.web_view_id, front.address.unwrap().url),
            (0, String::new())
        );
        assert_eq!(shown.tabs.last().unwrap().tab_id, front.tab_id);
        assert_eq!(
            shown.row_tabs, 7,
            "the Sites of the shut Groups are counted"
        );
        assert_eq!(loads(&shell), Vec::<String>::new());

        // A Group opened shows its Sites, in the file's order, asleep; the
        // Group that was inside it is after it, with its own.
        let (clients, old) = (shown.groups[0].group_id, shown.groups[1].group_id);
        shell.shut_group(clients, false).await;
        shell.shut_group(old, false).await;
        assert_eq!(
            row(&shell, subscription),
            [
                "*Mail z",
                "+Docs z",
                "+Acme z [Clients]",
                "+Bolt z [Clients]",
                "+Zeta z [Old]",
                "News z",
                "",
            ]
        );
        // A Site chosen is loaded, at the address the file gave it.
        let mail = shell.window(subscription).tabs[0].tab_id;
        shell.activate_tab(mail).await;
        assert_eq!(loads(&shell), [MAIL]);
        assert_eq!(row(&shell, subscription)[0], "*Mail");

        // The file is forgotten once it is made: there is nothing to make again.
        assert_eq!(error_code(apply(&mut shell).await), "import.nothing_read");
        assert_eq!(spaces(&mut shell).await.len(), 3);
        // The other Space of the file has nothing but its empty tab.
        show(&mut shell, window, ids[1]).await;
        assert_eq!(row(&shell, subscription), [""]);
        assert_eq!(groups(&shell, subscription), Vec::<String>::new());

        // The row is the first window's that shows the Space, and no other's:
        // a second window that shows it has a row of its own, as it has of
        // any Space, and the Sites are not there twice.
        let (second, _tab, other) = shell.open_window().await;
        show(&mut shell, second, ids[0]).await;
        assert_eq!(row(&shell, other), [""]);
        assert_eq!(groups(&shell, other), Vec::<String>::new());
        show(&mut shell, window, ids[0]).await;
        assert_eq!(
            row(&shell, subscription).len(),
            7,
            "the first window has it still"
        );
    });
}

#[test]
fn what_is_not_of_the_web_is_left_out_and_names_are_tidied() {
    run(async {
        let long = format!("https://example.com/{}", "a".repeat(8_192 - 19));
        let longest = format!("https://example.com/{}", "a".repeat(8_192 - 20));
        assert_eq!((long.len(), longest.len()), (8_193, 8_192));
        let mut file = arc();
        file.spaces = vec![ImportSpace {
            favourites: vec![
                site("Script", "javascript:alert(1)"),
                // A Favourite the file put in a Group is a Favourite: a row of
                // tiles has no Groups.
                group("Tiles", vec![site("  Mail \n  box\u{0} ", MAIL)]),
            ],
            sites: vec![
                site("A file", "file:///etc/passwd"),
                site("", DOCS),
                site("Another app", "arc://settings"),
                site("No address", ""),
                site("Words", "not an address"),
                site("Too long", &long),
                site("As long as may be", &longest),
                site(&"t".repeat(400), "http://plain.example.com/"),
            ],
            tabs: vec![
                tab("About", "about:blank"),
                tab("Data", "data:text/html,<p>hello"),
                tab("", NEWS),
            ],
            ..space("  The \t office\n", "a")
        }];
        let mut shell = fake(file);
        let (window, _tab, subscription) = shell.open_window().await;
        let said = read(&mut shell).await;
        assert_eq!(said.space_names, ["The office"]);
        assert_eq!(
            (said.groups, said.sites, said.favourites, said.tabs),
            (0, 3, 1, 1)
        );
        assert_eq!(
            left_out(&said)[0],
            "import.addresses_refused=8",
            "a script, a file, another app's, none, words, one a byte too long, about and data"
        );
        let ids = made(&mut shell).await;
        show(&mut shell, window, ids[0]).await;
        // A name is one line with nothing in it that is not shown; a Site with
        // none is named by its address's host; a title is no longer than one
        // may be; a tab with no title is known by its site.
        assert_eq!(
            row(&shell, subscription),
            [
                "*Mail box z".to_owned(),
                "+docs.example.com z".to_owned(),
                "+As long as may be z".to_owned(),
                format!("+{} z", "t".repeat(300)),
                "news.example.com z".to_owned(),
                String::new(),
            ]
        );
        assert_eq!(loads(&shell), Vec::<String>::new());
        // The Site with no title is called by its host, which is what it is
        // called wherever it wanders; the others by their titles.
        assert_eq!(
            shell
                .window(subscription)
                .tabs
                .iter()
                .map(|tab| tab.site_name.as_str())
                .collect::<Vec<_>>()[..3],
            ["Mail box", "docs.example.com", "As long as may be"]
        );
    });
}

#[test]
fn what_is_past_what_a_row_may_have_is_left_out_or_kept_another_way_and_counted() {
    run(async {
        let mut file = arc();
        let mut sites: Vec<ImportNode> = (0..70)
            .map(|number| {
                let mut children = vec![site(
                    &format!("Site {number}"),
                    &format!("https://s{number}.example.com/"),
                )];
                if number == 62 {
                    // The sixty-fourth Group has a Group inside it, which is
                    // one too many: its Site is in no Group, and not in the
                    // Group it was inside.
                    children.push(group(
                        "Deep",
                        vec![site("Deep", "https://deep.example.com/")],
                    ));
                }
                group(&format!("Group {number}"), children)
            })
            .collect();
        // A Group with no name is none: its Sites are where it was, in the
        // Group it was in, or in none.
        sites.push(group(
            " \n ",
            vec![site("Loose", "https://loose.example.com/")],
        ));
        sites.insert(
            0,
            group(
                "First",
                vec![group("", vec![site("Inner", "https://inner.example.com/")])],
            ),
        );
        file.spaces = vec![ImportSpace {
            favourites: (0..15)
                .map(|number| {
                    site(
                        &format!("Tile {number}"),
                        &format!("https://t{number}.example.com/"),
                    )
                })
                .collect(),
            sites,
            tabs: (0..5_000)
                .map(|number| tab("Tab", &format!("https://example.com/{number}")))
                .collect(),
            ..space("Much", "a")
        }];
        let mut shell = fake(file);
        let (window, _tab, subscription) = shell.open_window().await;
        let said = read(&mut shell).await;
        // Twelve Favourites, and the other three kept as Sites; sixty-four
        // Groups, and the Sites of the eight past them kept in none; of five
        // thousand and eighty-eight rows the first five thousand, the tabs
        // being the last of a row.
        assert_eq!(said.favourites, 12);
        assert_eq!(said.groups, 64);
        assert_eq!(said.sites, 3 + 73);
        assert_eq!(said.tabs, 5_000 - 12 - 76);
        assert_eq!(
            left_out(&said),
            [
                "import.rows_over=88",
                "import.favourites_over=3",
                "import.groups_flattened=2",
                "import.groups_unnamed=2",
                "import.groups_over=8",
                "import.link_rules=1",
                "import.tweaks=1",
                "file.arc.boosts=4",
            ]
        );
        let ids = made(&mut shell).await;
        show(&mut shell, window, ids[0]).await;
        let shown = shell.window(subscription);
        assert_eq!(shown.groups.len(), 64);
        assert_eq!(shown.row_tabs, 5_001, "five thousand, and the empty tab");
        let drawn = row(&shell, subscription);
        // The Favourites; then the Sites in no Group: the Favourites that were
        // past twelve, the Sites of the Groups past sixty-four (the one that
        // was inside the sixty-fourth first, as the file had it), and the
        // Site of the Group with no name that was in no Group.
        assert_eq!(drawn[0], "*Tile 0 z");
        assert_eq!(drawn[11], "*Tile 11 z");
        assert_eq!(
            &drawn[12..24],
            [
                "+Tile 12 z",
                "+Tile 13 z",
                "+Tile 14 z",
                "+Deep z",
                "+Site 63 z",
                "+Site 64 z",
                "+Site 65 z",
                "+Site 66 z",
                "+Site 67 z",
                "+Site 68 z",
                "+Site 69 z",
                "+Loose z",
            ]
        );
        assert_eq!(
            drawn[24], "Tab z",
            "the Sites of shut Groups are out of the way"
        );
        // The Site of the nameless Group inside "First" is First's own.
        assert_eq!(
            groups(&shell, subscription)[..2],
            ["First 1 shut", "Group 0 1 shut"]
        );
        assert_eq!(groups(&shell, subscription)[63], "Group 62 1 shut");
    });
}

#[test]
fn spaces_past_the_room_there_is_are_left_out_and_with_no_room_nothing_is_made() {
    run(async {
        let mut file = arc();
        file.spaces = vec![space("One", "a"), space("Work", "b"), space("Three", "c")];
        // Its archive: one of the first Space, one that says none, one of the
        // second, and now one of the third.
        file.archive.push(put_away(
            "Thirds",
            "https://third.example.com/",
            Some(3_000),
            Some(2),
        ));
        let mut shell = fake(file);
        let (window, _tab, _subscription) = shell.open_window().await;
        // The app's own Space, and Spaces made until there is room for two more:
        // one of them called what a Space of the file is called.
        for number in 0..MOST_SPACES - 3 {
            let name = if number == 0 {
                "Work".to_owned()
            } else {
                format!("Space {number}")
            };
            let answer = shell
                .request(request::Kind::CreateSpace(CreateSpace {
                    name,
                    share_logins_with: 0,
                    colour: String::new(),
                    icon: String::new(),
                }))
                .await;
            assert!(
                matches!(answer, response::Kind::SpaceCreated(_)),
                "{answer:?}"
            );
        }
        assert_eq!(spaces(&mut shell).await.len(), MOST_SPACES - 2);
        // Read: the first two would be made, the third is over; and one of the
        // two has the name of a Space there is, which is said and no more.
        let said = read(&mut shell).await;
        assert_eq!(said.space_names, ["One", "Work"]);
        assert_eq!(
            left_out(&said)[..2],
            [
                "import.spaces_over=1",
                "import.spaces_named_as_one_there_is=1"
            ]
        );
        // What was put away from a Space that is not made is not kept, and is
        // counted (086 D5): no other Space is given it.
        assert_eq!(said.archived, 3);
        // The rule for the first Space would be kept; the one for no Space not.
        assert_eq!(said.link_rules, 1);
        assert!(left_out(&said).contains(&"import.link_rules=1".to_owned()));
        assert!(left_out(&said).contains(&"import.archived_without_space=1".to_owned()));
        // A Space is made meanwhile: told to, the core makes what there is
        // room for now, which is one.
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Late".to_owned(),
                share_logins_with: 0,
                colour: String::new(),
                icon: String::new(),
            }))
            .await;
        assert!(matches!(answer, response::Kind::SpaceCreated(_)));
        let ids = made(&mut shell).await;
        assert_eq!(ids.len(), 1);
        let now = spaces(&mut shell).await;
        assert_eq!(now.len(), MOST_SPACES);
        assert_eq!(now.last().unwrap().name, "One");
        // The one Space made has what was put away from it, and what said no
        // Space; what was put away from the second, which was not made after
        // all, is in nobody's Archive.
        show(&mut shell, window, ids[0]).await;
        assert_eq!(archive(&mut shell, window).await, ["Lost", "Old"]);

        // With as many Spaces as there may be: read, every Space of the file is
        // over; told to make them, the core refuses, and the file is dropped.
        let said = read(&mut shell).await;
        assert_eq!(said.space_names, Vec::<String>::new());
        assert_eq!(left_out(&said)[0], "import.spaces_over=3");
        // With no Space made, nothing that was put away is kept: all of it
        // is counted, what said no Space with the rest. Nor is any rule: the
        // Space the first names is not made.
        assert_eq!(said.archived, 0);
        assert_eq!(said.link_rules, 0);
        assert!(left_out(&said).contains(&"import.link_rules=2".to_owned()));
        assert!(left_out(&said).contains(&"import.archived_without_space=4".to_owned()));
        assert_eq!(error_code(apply(&mut shell).await), "import.no_room");
        assert_eq!(error_code(apply(&mut shell).await), "import.nothing_read");
        assert_eq!(spaces(&mut shell).await.len(), MOST_SPACES);
        // A file with no Space in it has nothing that wants room: it is read,
        // and made into nothing.
        let response::Kind::ImportRead(said) = part(&mut shell, b"NONE", true).await else {
            panic!("a file with no Space is read as any is");
        };
        assert_eq!(said.space_names, Vec::<String>::new());
        assert!(
            !left_out(&said)
                .iter()
                .any(|note| note.starts_with("import.spaces"))
        );
        assert_eq!(said.archived, 0);
        assert!(left_out(&said).contains(&"import.archived_without_space=4".to_owned()));
        assert_eq!(made(&mut shell).await, Vec::<u64>::new());
    });
}

#[test]
fn spaces_that_share_a_login_set_in_the_file_share_one_here_and_none_with_a_space_there_was() {
    run(async {
        let mut file = arc();
        // Four Spaces, none with a colour: the first and the third say one
        // login set, the second another, the fourth the name the app's own
        // might be thought to have.
        file.spaces = vec![
            space("One", "a"),
            space("Two", "b"),
            space("Three", "a"),
            ImportSpace {
                // An emoji, and none of those a Space can have.
                icon: ImportIcon::Emoji("\u{1F984}".to_owned()),
                ..space("", "")
            },
        ];
        file.link_rules.clear();
        file.tweaks = 0;
        file.archive.clear();
        file.notes.clear();
        let mut shell = fake(file);
        shell.open_window().await;
        // A Space there is already, which has a colour as any new Space has.
        let answer = shell
            .request(request::Kind::CreateSpace(CreateSpace {
                name: "Mine".to_owned(),
                share_logins_with: 0,
                colour: String::new(),
                icon: String::new(),
            }))
            .await;
        assert!(matches!(answer, response::Kind::SpaceCreated(_)));
        let before = spaces(&mut shell).await;
        assert!(SPACE_COLOURS.contains(&before[1].colour.as_str()));
        // Nothing of it is left out but the icon: a Space with no name is not
        // one "named as a Space there is", though the app's own has none.
        let said = read(&mut shell).await;
        assert_eq!(left_out(&said), ["import.icons_not_kept=1"]);
        made(&mut shell).await;
        let now = spaces(&mut shell).await;
        // (Each Space says whose logins it has by the place of the first Space
        // that has them.)
        assert_eq!(
            now.iter().map(|space| space.logins).collect::<Vec<_>>(),
            [1, 2, 3, 4, 3, 6],
            "the third shares the first's, and nobody shares those of a Space there was"
        );
        // A Space of a file with no name has none, and the emoji is not kept.
        // Colours are given in order to those that have none: each the first
        // no Space has yet, the Spaces there were among them.
        assert_eq!((now[5].name.as_str(), now[5].icon.as_str()), ("", ""));
        let mut taken: Vec<String> = before.iter().map(|space| space.colour.clone()).collect();
        for space in &now[2..] {
            assert_eq!(
                space.colour,
                next_space_colour(taken.iter().map(String::as_str))
            );
            assert!(SPACE_COLOURS.contains(&space.colour.as_str()));
            taken.push(space.colour.clone());
        }
    });
}

#[test]
fn a_file_that_is_none_is_refused_by_its_code_and_what_was_gathered_is_dropped() {
    run(async {
        // A core nobody gave a reader reads no file.
        let mut bare = FakeShell::fake();
        assert_eq!(
            error_code(part(&mut bare, b"FILE", true).await),
            "import.unavailable"
        );

        let mut shell = fake(arc());
        shell.open_window().await;
        // Told to make Spaces with no file read, and with one half handed over.
        assert_eq!(error_code(apply(&mut shell).await), "import.nothing_read");
        part(&mut shell, b"FI", false).await;
        assert_eq!(error_code(apply(&mut shell).await), "import.nothing_read");
        // What is no portable file is refused by the reader's code, and dropped:
        // the next part begins another file.
        assert_eq!(
            error_code(part(&mut shell, b"X", true).await),
            "portable.malformed"
        );
        assert_eq!(error_code(apply(&mut shell).await), "import.nothing_read");
        read(&mut shell).await;

        // A file that was read is dropped when another is begun, and when the
        // shell says it is done with it.
        part(&mut shell, b"FI", false).await;
        assert_eq!(
            error_code(apply(&mut shell).await),
            "import.nothing_read",
            "the file that was read went when another was begun"
        );
        let forgotten = shell
            .request(request::Kind::ForgetImport(ForgetImport {}))
            .await;
        assert!(matches!(forgotten, response::Kind::Ack(_)));
        // What was gathered went with it: the whole file is read from its start.
        read(&mut shell).await;
        let forgotten = shell
            .request(request::Kind::ForgetImport(ForgetImport {}))
            .await;
        assert!(matches!(forgotten, response::Kind::Ack(_)));
        assert_eq!(error_code(apply(&mut shell).await), "import.nothing_read");
        // With no file there is nothing to drop, and no failure.
        let forgotten = shell
            .request(request::Kind::ForgetImport(ForgetImport {}))
            .await;
        assert!(matches!(forgotten, response::Kind::Ack(_)));

        // More than may be gathered: refused as it goes over, and dropped.
        let megabyte = vec![b'x'; 1024 * 1024];
        for _ in 0..32 {
            assert!(matches!(
                part(&mut shell, &megabyte, false).await,
                response::Kind::Ack(_)
            ));
        }
        assert_eq!(
            error_code(part(&mut shell, b"x", false).await),
            "import.too_large"
        );
        // (Exactly as much as may be was taken, part by part.) The next file is
        // read from its start.
        read(&mut shell).await;
        assert_eq!(
            spaces(&mut shell).await.len(),
            1,
            "nothing was made by any of it"
        );
    });
}

#[test]
fn what_a_file_says_of_itself_is_passed_on_only_as_plain_words() {
    run(async {
        // The app it came from, and the codes of its own notes, are a file's
        // words: they are passed on when they are plain ones (lower-case
        // letters, digits, dots, dashes, underscores) of no more than a
        // length, and not otherwise.
        let mut file = arc();
        file.source = "arc-2.0_beta".to_owned();
        file.notes = vec![
            ("a-b_c.d2".to_owned(), 1),
            (String::new(), 2),
            ("Upper".to_owned(), 3),
            ("two words".to_owned(), 4),
            ("caf\u{e9}".to_owned(), 5),
            ("a".repeat(64), 6),
            ("a".repeat(65), 7),
        ];
        let mut shell = fake(file.clone());
        let said = read(&mut shell).await;
        assert_eq!(said.source, "arc-2.0_beta");
        assert_eq!(
            left_out(&said)[4..],
            [
                "file.a-b_c.d2=1".to_owned(),
                format!("file.{}=6", "a".repeat(64))
            ]
        );
        for (source, said_to_be) in [
            ("Arc", ""),
            ("an app", ""),
            ("", ""),
            ("a".repeat(33).as_str(), ""),
            ("a".repeat(32).as_str(), "a".repeat(32).as_str()),
        ] {
            let mut another = file.clone();
            source.clone_into(&mut another.source);
            let mut shell = fake(another);
            assert_eq!(read(&mut shell).await.source, said_to_be, "{source}");
        }
    });
}

/// The app, started over the store in a folder: dropping it and starting
/// another there is a quit, and a start.
#[test]
fn what_a_file_says_was_put_away_is_in_the_archive_of_the_space_it_came_from() {
    run(async {
        let mut file = arc();
        file.archive = vec![
            // Of the first Space, with times: the oldest, and a newer one.
            put_away("Old", "https://old.example.com/", Some(1_000), Some(0)),
            put_away("Newer", "https://newer.example.com/", Some(3_000), Some(0)),
            // With no time, and with one that is to come: the time of the
            // import, which is the newest there is.
            put_away("Timeless", "https://timeless.example.com/", None, Some(0)),
            put_away(
                "To come",
                "https://tocome.example.com/",
                Some(i64::MAX),
                Some(0),
            ),
            put_away(
                "Before all",
                "https://before.example.com/",
                Some(0),
                Some(0),
            ),
            // That says no Space, and one that says a Space the file has not:
            // the first Space's, each in its place by its time.
            put_away("Nowhere", "https://nowhere.example.com/", Some(2_000), None),
            put_away("Past", "https://past.example.com/", Some(2_500), Some(7)),
            // Of the second Space.
            put_away("Fun", "https://fun.example.com/", Some(500), Some(1)),
            // What is not of the web is left out, as a tab's is.
            put_away("Script", "javascript:alert(1)", Some(1_500), Some(0)),
            put_away("File", "file:///etc/passwd", Some(1_500), Some(1)),
            // A title is tidied as a tab's is; one with none has none.
            put_away(
                " A   long\ttitle\n",
                "https://long.example.com/",
                Some(1_200),
                Some(0),
            ),
            put_away("", "https://untitled.example.com/", Some(1_100), Some(0)),
            // Two of one time are in the file's order: the later is the newer.
            put_away(
                "Twin one",
                "https://twin.example.com/1",
                Some(2_200),
                Some(0),
            ),
            put_away(
                "Twin two",
                "https://twin.example.com/2",
                Some(2_200),
                Some(0),
            ),
        ];
        let mut shell = fake(file);
        let (window, _tab, _subscription) = shell.open_window().await;
        shell.settle().await;
        let loaded = loads(&shell);

        // Read: how many would be kept, and the two that would not, counted
        // with the Sites and tabs whose address is not of the web.
        let said = read(&mut shell).await;
        assert_eq!(said.archived, 12);
        assert!(left_out(&said).contains(&"import.addresses_refused=2".to_owned()));
        assert!(!left_out(&said).iter().any(|note| note.contains("archived")));
        assert_eq!(archive(&mut shell, window).await, Vec::<String>::new());

        // Made: nothing of an Archive is loaded, and the Space there was has
        // none of it.
        let ids = made(&mut shell).await;
        assert_eq!(loads(&shell), loaded);
        assert_eq!(archive(&mut shell, window).await, Vec::<String>::new());

        // The first Space's Archive, the newest first: those with the time of
        // the import, then each by the time the file gave it.
        show(&mut shell, window, ids[0]).await;
        let (listed, more) = shell.archive(window, 0, 0).await;
        assert!(!more);
        assert_eq!(
            listed
                .iter()
                .map(|entry| entry.title.as_str())
                .collect::<Vec<_>>(),
            [
                "Before all",
                "To come",
                "Timeless",
                "Newer",
                "Past",
                "Twin two",
                "Twin one",
                "Nowhere",
                "A long title",
                "",
                "Old",
            ]
        );
        let times: Vec<i64> = listed.iter().map(|entry| entry.tidied_at).collect();
        assert_eq!(
            times[3..],
            [3_000, 2_500, 2_200, 2_200, 2_000, 1_200, 1_100, 1_000]
        );
        // The time of the import: one time for the three, later than any the
        // file gave, and no time to come.
        assert!(times[0] > 3_000 && times[0] < i64::MAX);
        assert_eq!(times[..3], [times[0]; 3]);
        assert_eq!(listed[9].url, "https://untitled.example.com/");
        // The second Space's.
        show(&mut shell, window, ids[1]).await;
        assert_eq!(archive(&mut shell, window).await, ["Fun"]);

        // One is brought back as a tidied tab is: a tab of that Space, loading
        // its address, and listed no longer.
        show(&mut shell, window, ids[0]).await;
        let old = listed.last().unwrap().id;
        let answer = shell.restore_archived(window, old).await;
        assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
        shell.settle().await;
        assert_eq!(
            loads(&shell).last().map(String::as_str),
            Some("https://old.example.com/")
        );
        assert_eq!(archive(&mut shell, window).await.len(), 10);
    });
}

#[test]
fn a_files_link_rules_that_name_one_of_its_spaces_are_kept_with_them_in_its_order() {
    run(async {
        let mut file = arc();
        file.link_rules = vec![
            // For each Space of the file: looked for in an address, and an
            // address that is it.
            link_rule("jira.example.com", false, Some(0)),
            link_rule("example.org/board", true, Some(1)),
            // For no Space: the Space last used, or another app's small window.
            link_rule("meet", false, None),
            // Nothing to look for, and more than a rule may have.
            link_rule(" \n ", false, Some(0)),
            link_rule(&"x".repeat(2_049), false, Some(0)),
            // The same rule again; and one that differs by its capitals,
            // which is another rule.
            link_rule("jira.example.com", false, Some(0)),
            link_rule("JIRA.example.com", false, Some(0)),
            // For a Space the file has not.
            link_rule("docs", false, Some(7)),
            // A rule's text is kept as one line, with no space round it.
            link_rule(" tidy\n me ", true, Some(0)),
        ];
        let mut shell = fake(file);
        shell
            .engine
            .page("https://jira.example.com/browse/1", "A Ticket");
        let (window, _tab, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        // A rule there is already: a file's are after it.
        add_rule(&mut shell, "mine", home).await;

        // Read: how many would be kept, and how many would not, whatever
        // the reason. Nothing is made.
        let said = read(&mut shell).await;
        assert_eq!(said.link_rules, 4);
        assert!(left_out(&said).contains(&"import.link_rules=5".to_owned()));
        assert_eq!(
            rules(&mut shell).await,
            [format!("contains mine -> {home}")]
        );

        // Made: each for the Space made of the one it named, in the file's
        // order, after the rule there was.
        let ids = made(&mut shell).await;
        assert_eq!(
            rules(&mut shell).await,
            [
                format!("contains mine -> {home}"),
                format!("contains jira.example.com -> {}", ids[0]),
                format!("is example.org/board -> {}", ids[1]),
                format!("contains JIRA.example.com -> {}", ids[0]),
                format!("is tidy me -> {}", ids[0]),
            ]
        );
        // And an address that comes from another app is sent by one of them:
        // the window shows the Space the file's rule named.
        let answer = shell
            .request(request::Kind::OpenAddress(OpenAddress {
                window_id: window,
                url: "https://jira.example.com/browse/1".to_owned(),
                draws_quick_window: false,
            }))
            .await;
        assert!(matches!(answer, response::Kind::TabOpened(_)), "{answer:?}");
        assert_eq!(shell.window(subscription).space_id, ids[0]);
    });
}

#[test]
fn a_files_link_rules_are_kept_as_far_as_there_is_room_with_the_rules_there_are() {
    run(async {
        let mut file = arc();
        file.link_rules = (0..5)
            .map(|number| link_rule(&format!("file{number}.example"), false, Some(0)))
            .collect();
        let mut shell = fake(file);
        let (_window, _tab, subscription) = shell.open_window().await;
        let home = shell.window(subscription).space_id;
        // Two short of as many rules as there may be.
        for number in 0..198 {
            add_rule(&mut shell, &format!("mine{number}.example"), home).await;
        }
        // Read: the first two of the file's would be kept, and three not.
        let said = read(&mut shell).await;
        assert_eq!(said.link_rules, 2);
        assert!(left_out(&said).contains(&"import.link_rules=3".to_owned()));
        // A rule is made meanwhile: told to, the core keeps what there is
        // room for now, which is one.
        add_rule(&mut shell, "late.example", home).await;
        let ids = made(&mut shell).await;
        let now = rules(&mut shell).await;
        assert_eq!(now.len(), 200);
        assert_eq!(now[199], format!("contains file0.example -> {}", ids[0]));
        // With as many as there may be, a file's Spaces are made all the
        // same, and none of its rules is kept.
        let said = read(&mut shell).await;
        assert_eq!(said.link_rules, 0);
        assert!(left_out(&said).contains(&"import.link_rules=5".to_owned()));
        assert_eq!(made(&mut shell).await.len(), 2);
        assert_eq!(rules(&mut shell).await.len(), 200);
    });
}

#[test]
fn of_more_than_an_archive_keeps_the_newest_are_kept_and_the_rest_counted() {
    run(async {
        let mut file = arc();
        // A thousand and three of the first Space, in no order of time; and
        // one of the second, which has room for it.
        file.archive = (1..=1_003_i64)
            .map(|number| {
                let at = (number * 7) % 1_003 + 1;
                put_away(
                    &format!("At {at}"),
                    &format!("https://example.com/{at}"),
                    Some(at),
                    Some(0),
                )
            })
            .collect();
        file.archive.push(put_away(
            "Fun",
            "https://fun.example.com/",
            Some(5),
            Some(1),
        ));
        let mut shell = fake(file);
        let (window, _tab, _subscription) = shell.open_window().await;
        let said = read(&mut shell).await;
        assert_eq!(said.archived, 1_001);
        assert!(left_out(&said).contains(&"import.archived_over=3".to_owned()));
        let ids = made(&mut shell).await;
        show(&mut shell, window, ids[0]).await;
        // Page by page, the newest first: the thousand newest, by their times.
        let mut kept = Vec::new();
        let mut before = 0;
        loop {
            let (page, more) = shell.archive(window, before, 0).await;
            before = page.last().map_or(0, |entry| entry.id);
            kept.extend(page.into_iter().map(|entry| entry.tidied_at));
            if !more {
                break;
            }
        }
        assert_eq!(kept, (4..=1_003).rev().collect::<Vec<i64>>());
        show(&mut shell, window, ids[1]).await;
        assert_eq!(archive(&mut shell, window).await, ["Fun"]);
    });
}

fn live(folder: &Path, file: ImportFile) -> FakeShell {
    reading(FakeShell::live(folder), file)
}

#[test]
fn the_spaces_of_a_file_are_there_after_a_quit_shown_or_not() {
    let folder = tempfile::tempdir().unwrap();
    let mut file = arc();
    // A tab that says when it was last used, one that says a time to come,
    // and one that says none.
    file.spaces[0].tabs = vec![
        ImportTab {
            last_active_at: Some(1_000),
            ..tab("News", NEWS)
        },
        ImportTab {
            last_active_at: Some(i64::MAX),
            ..tab("Later", "https://later.example.com/")
        },
        tab("Now", "https://now.example.com/"),
    ];
    let ids = run(async {
        let mut shell = live(folder.path(), file.clone());
        let (window, _tab, subscription) = shell.open_window().await;
        read(&mut shell).await;
        let ids = made(&mut shell).await;
        // The first is shown before the quit; the second never is.
        show(&mut shell, window, ids[0]).await;
        assert_eq!(
            row(&shell, subscription),
            ["*Mail z", "+Docs z", "News z", "Later z", "Now z", ""]
        );
        ids
    });
    // The store has each Space's row as it was made: the Favourite, the Sites
    // in a row's order with the Group each is in, the tabs with when each
    // was last used (a time to come, and none, are the time it was made),
    // and the empty tab in front.
    {
        let store = Store::open(&folder.path().join("webtiger.sqlite")).unwrap();
        let kept = store.spaces().unwrap();
        assert_eq!(
            kept.iter()
                .map(|space| space.name.as_str())
                .collect::<Vec<_>>()[1..],
            ["Work", "Play"]
        );
        let row = store.saved_tabs(1, kept[1].id).unwrap();
        assert_eq!(
            row.iter()
                .map(|tab| (tab.name.as_str(), tab.group, tab.favourite, tab.front))
                .collect::<Vec<_>>(),
            [
                ("Mail", 0, true, false),
                ("Docs", 0, false, false),
                ("Acme", 1, false, false),
                ("Bolt", 1, false, false),
                ("Zeta", 2, false, false),
                ("", 0, false, false),
                ("", 0, false, false),
                ("", 0, false, false),
                ("", 0, false, true),
            ]
        );
        assert_eq!(row[0].home, MAIL);
        assert_eq!(row[0].url, MAIL);
        assert_eq!(row[0].title, "Mail");
        assert_eq!(row[5].shown_at, 1_000);
        assert!(row[6].shown_at > 1_000 && row[6].shown_at < i64::MAX);
        assert_eq!(row[6].shown_at, row[7].shown_at);
        assert_eq!(row[8].url, "");
        assert_eq!(
            store
                .saved_groups(1, kept[1].id)
                .unwrap()
                .iter()
                .map(|group| (group.name.as_str(), group.shut))
                .collect::<Vec<_>>(),
            [("Clients", true), ("Old", true)]
        );
        // And each Space's Archive has what the file says was put away from
        // it (086): the first Space's with what said no Space.
        let titles = |space: &wt_store::Space| -> Vec<String> {
            store
                .archived(space.id, 0, 10)
                .unwrap()
                .0
                .into_iter()
                .map(|entry| entry.title)
                .collect()
        };
        assert_eq!(titles(&kept[0]), Vec::<String>::new());
        assert_eq!(titles(&kept[1]), ["Lost", "Old"]);
        assert_eq!(titles(&kept[2]), ["Fun"]);
        // And the file's rule for its first Space is a rule for the Space
        // made of it (087).
        let rules = store.link_rules().unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(
            (rules[0].pattern.as_str(), rules[0].is, rules[0].space),
            ("jira.example.com", false, kept[1].id)
        );
        // The Space that was never shown has its row too: the empty tab.
        assert_eq!(store.saved_tabs(1, kept[2].id).unwrap().len(), 1);
    }
    run(async {
        // After a quit: the Spaces are there, the one that was shown is the
        // one the window shows, as it was, and nothing of it is loaded.
        let mut shell = live(folder.path(), file);
        let (window, _tab, subscription) = shell.open_window().await;
        let now = spaces(&mut shell).await;
        assert_eq!(
            now.iter().map(|space| space.space_id).collect::<Vec<_>>()[1..],
            ids[..]
        );
        assert_eq!(shell.window(subscription).space_id, ids[0]);
        assert_eq!(
            row(&shell, subscription),
            ["*Mail z", "+Docs z", "News z", "Later z", "Now z", ""]
        );
        assert_eq!(
            groups(&shell, subscription),
            ["Clients 2 shut", "Old 1 shut"]
        );
        assert_eq!(loads(&shell), Vec::<String>::new());
        // The one that was never shown has what it was made with.
        show(&mut shell, window, ids[1]).await;
        assert_eq!(row(&shell, subscription), [""]);
        // And back: the first is as it was left.
        show(&mut shell, window, ids[0]).await;
        assert_eq!(row(&shell, subscription).len(), 6);
    });
}
