//! `webtiger import chrome`, `edge` and `brave`, run as a person runs them,
//! against a made-up browser's folder: never a real one. Each run is given a
//! home of the test's own, so that no folder it looks for by itself is a
//! person's.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Fixtures/import/chromium/full")
}

/// Runs the command in `directory`, with `home` as its home.
fn webtiger(arguments: &[&str], directory: &Path, home: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_webtiger"))
        .args(arguments)
        .current_dir(directory)
        .env("HOME", home)
        .env("LOCALAPPDATA", home)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Copies a folder and everything in it.
fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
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
fn it_writes_the_portable_file_says_what_it_found_and_changes_nothing_of_the_browsers() {
    let scratch = tempfile::tempdir().unwrap();
    let from = scratch.path().join("Chrome");
    copy(&fixture(), &from);
    let before = contents(&from);
    let output = webtiger(
        &["import", "chrome", "--from", from.to_str().unwrap()],
        scratch.path(),
        scratch.path(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));

    let written =
        std::fs::read_to_string(scratch.path().join("webtiger-chrome-import.json")).unwrap();
    let expected_path = fixture().join("../full.expected.json");
    if std::env::var_os("WEBTIGER_UPDATE_FIXTURES").is_some() {
        std::fs::write(&expected_path, &written).unwrap();
    }
    let expected = std::fs::read_to_string(&expected_path).unwrap_or_default();
    assert!(
        written == expected,
        "the import of Fixtures/import/chromium/full changed; review it and re-run with \
         WEBTIGER_UPDATE_FIXTURES=1 to accept"
    );
    assert_eq!(contents(&from), before, "the browser's folder is as it was");

    let said = text(&output.stdout);
    assert!(said.contains("Read Chrome's data in"), "{said}");
    assert!(
        said.contains("2 profiles, each a Space with logins of its own"),
        "{said}"
    );
    assert!(said.contains("3 folders, 5 bookmarks"), "{said}");
    assert!(
        said.contains("1 × bookmark WebTiger cannot open (the browser's own pages"),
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
    ] {
        assert!(
            !said.contains(private),
            "the report names {private}:\n{said}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn without_a_folder_it_reads_the_browsers_own_under_the_home_and_says_where_there_is_none() {
    let browsers: [(&str, &str, &[&str]); 3] = [
        ("chrome", "Chrome", &["Google", "Chrome"]),
        ("edge", "Edge", &["Microsoft Edge"]),
        ("brave", "Brave", &["BraveSoftware", "Brave-Browser"]),
    ];
    for (browser, title, parts) in browsers {
        let home = tempfile::tempdir().unwrap();
        let output = webtiger(&["import", browser], home.path(), home.path());
        assert!(!output.status.success());
        assert_eq!(
            text(&output.stderr),
            format!(
                "error: {title}'s data folder was not found on this machine; name it with \
                 --from (chromium.folder_missing)\n"
            )
        );

        let own = parts.iter().fold(
            home.path().join("Library").join("Application Support"),
            |path, part| path.join(part),
        );
        copy(&fixture(), &own);
        let output = webtiger(&["import", browser], home.path(), home.path());
        assert!(output.status.success(), "{}", text(&output.stderr));
        let said = text(&output.stdout);
        assert!(
            said.contains(&format!("Read {title}'s data in {}", own.display())),
            "{said}"
        );
        let written =
            std::fs::read_to_string(home.path().join(format!("webtiger-{browser}-import.json")))
                .unwrap();
        assert!(
            written.contains(&format!("\"app\": \"{browser}\"")),
            "{written}"
        );
    }
}

#[cfg(unix)]
#[test]
fn the_file_is_its_owners_alone() {
    use std::os::unix::fs::PermissionsExt as _;

    let scratch = tempfile::tempdir().unwrap();
    let output = webtiger(
        &["import", "edge", "--from", fixture().to_str().unwrap()],
        scratch.path(),
        scratch.path(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
    let mode = std::fs::metadata(scratch.path().join("webtiger-edge-import.json"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn an_existing_file_is_kept_unless_forced() {
    let scratch = tempfile::tempdir().unwrap();
    let out = scratch.path().join("mine.json");
    std::fs::write(&out, "something of mine").unwrap();
    let from = fixture();
    let arguments = [
        "import",
        "brave",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ];
    let refused = webtiger(&arguments, scratch.path(), scratch.path());
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("(import.output_exists)"));
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "something of mine");

    let forced = webtiger(
        &[&arguments[..], &["--force"]].concat(),
        scratch.path(),
        scratch.path(),
    );
    assert!(forced.status.success(), "{}", text(&forced.stderr));
    assert!(
        std::fs::read_to_string(&out)
            .unwrap()
            .contains("\"app\": \"brave\"")
    );
}

#[test]
fn a_folder_with_no_bookmarks_to_read_fails_with_words_and_a_code_and_writes_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let run = || {
        webtiger(
            &[
                "import",
                "chrome",
                "--from",
                scratch.path().to_str().unwrap(),
            ],
            scratch.path(),
            scratch.path(),
        )
    };
    let output = run();
    assert!(!output.status.success());
    assert_eq!(
        text(&output.stderr),
        "error: no profile in the folder has bookmarks that can be read (chromium.no_bookmarks)\n"
    );

    // Kept encrypted, and nothing else: said why.
    let profile = scratch.path().join("Default");
    std::fs::create_dir_all(&profile).unwrap();
    std::fs::write(profile.join("EncryptedBookmarks2"), b"sealed").unwrap();
    let output = run();
    assert!(!output.status.success());
    assert!(
        text(&output.stderr).contains("keeps its bookmarks encrypted, with a key the system keeps"),
        "{}",
        text(&output.stderr)
    );
    assert!(text(&output.stderr).contains("(chromium.bookmarks_encrypted)"));
    assert!(!scratch.path().join("webtiger-chrome-import.json").exists());
}

#[test]
fn what_was_left_out_is_said_in_words() {
    let scratch = tempfile::tempdir().unwrap();
    let from = scratch.path().join("Chrome");
    copy(&fixture(), &from);
    // The second profile keeps its account's bookmarks encrypted alone.
    std::fs::write(
        from.join("Profile 1").join("EncryptedAccountBookmarks2"),
        b"sealed",
    )
    .unwrap();
    let output = webtiger(
        &["import", "chrome", "--from", from.to_str().unwrap()],
        scratch.path(),
        scratch.path(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
    let said = text(&output.stdout);
    assert!(said.contains("Left out or changed:"), "{said}");
    assert!(
        said.contains("1 × set of a profile's bookmarks the browser keeps encrypted, not read"),
        "{said}"
    );
    assert!(
        said.contains("Not read: passwords, cookies, history and open tabs"),
        "{said}"
    );
    assert!(
        said.contains("It holds your addresses and titles: keep it somewhere private."),
        "{said}"
    );

    // Its own bookmarks gone as well: one profile left, and the other said.
    std::fs::remove_file(from.join("Profile 1").join("Bookmarks")).unwrap();
    let output = webtiger(
        &[
            "import",
            "chrome",
            "--from",
            from.to_str().unwrap(),
            "--force",
        ],
        scratch.path(),
        scratch.path(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));
    let said = text(&output.stdout);
    assert!(
        said.contains("  1 profile, a Space with logins of its own\n"),
        "{said}"
    );
    assert!(said.contains("  2 folders, 3 bookmarks\n"), "{said}");
    assert!(
        said.contains("1 × profile with no bookmarks to read, which is no Space"),
        "{said}"
    );
    assert!(
        said.contains("1 × set of a profile's bookmarks the browser keeps encrypted, not read"),
        "{said}"
    );
}
