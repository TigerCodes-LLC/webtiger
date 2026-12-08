//! `webtiger import safari`, run as a person runs it, against a made-up file
//! in Safari's shape: never a real one. Each run is given a home of the
//! test's own, so that the file it looks for by itself is never a person's.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test's helpers fail the test the way its assertions do"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A folder with the made-up `Bookmarks.plist` in it, as Safari's has.
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Fixtures/import/safari/full")
}

/// Runs the command in `directory`, with `home` as its home.
fn webtiger(arguments: &[&str], directory: &Path, home: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_webtiger"))
        .args(arguments)
        .current_dir(directory)
        .env("HOME", home)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The fixture's file, copied into `folder`.
fn copy_into(folder: &Path) -> PathBuf {
    std::fs::create_dir_all(folder).unwrap();
    let file = folder.join("Bookmarks.plist");
    std::fs::copy(fixture().join("Bookmarks.plist"), &file).unwrap();
    file
}

#[test]
fn it_writes_the_portable_file_says_what_it_found_and_changes_nothing_of_safaris() {
    let scratch = tempfile::tempdir().unwrap();
    let from = scratch.path().join("Safari");
    let file = copy_into(&from);
    let before = std::fs::read(&file).unwrap();
    let output = webtiger(
        &["import", "safari", "--from", from.to_str().unwrap()],
        scratch.path(),
        scratch.path(),
    );
    assert!(output.status.success(), "{}", text(&output.stderr));

    let written =
        std::fs::read_to_string(scratch.path().join("webtiger-safari-import.json")).unwrap();
    let expected_path = fixture().join("../full.expected.json");
    if std::env::var_os("WEBTIGER_UPDATE_FIXTURES").is_some() {
        std::fs::write(&expected_path, &written).unwrap();
    }
    let expected = std::fs::read_to_string(&expected_path).unwrap_or_default();
    assert!(
        written == expected,
        "the import of Fixtures/import/safari/full changed; review it and re-run with \
         WEBTIGER_UPDATE_FIXTURES=1 to accept"
    );
    assert_eq!(
        std::fs::read(&file).unwrap(),
        before,
        "Safari's file is as it was"
    );
    assert_eq!(
        std::fs::read_dir(&from).unwrap().count(),
        1,
        "nothing written beside it"
    );

    let said = text(&output.stdout);
    assert!(
        said.contains(&format!("Read Safari's bookmarks in {}", from.display())),
        "{said}"
    );
    assert!(said.contains("1 Space, with logins of its own"), "{said}");
    assert!(said.contains("5 folders, 6 bookmarks"), "{said}");
    assert!(
        said.contains("1 × bookmark WebTiger cannot open (local files, scripts"),
        "{said}"
    );
    assert!(
        said.contains("Not read: history, passwords, cookies, Tab Groups"),
        "{said}"
    );
    // What a person visited and named is in the file, and nowhere else.
    for private in [
        "example",
        "News",
        "Tools",
        "Café",
        "Docs",
        "Travel",
        "Maps",
        "long read",
        "Weather",
        "bigger",
    ] {
        assert!(
            !said.contains(private),
            "the report names {private}:\n{said}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn without_a_file_it_reads_safaris_own_under_the_home_and_says_where_there_is_none() {
    let home = tempfile::tempdir().unwrap();
    let output = webtiger(&["import", "safari"], home.path(), home.path());
    assert!(!output.status.success());
    assert_eq!(
        text(&output.stderr),
        "error: Safari's bookmarks were not found on this machine; name the file with --from \
         (safari.file_missing)\n"
    );
    assert!(!home.path().join("webtiger-safari-import.json").exists());

    let own = copy_into(&home.path().join("Library").join("Safari"));
    let output = webtiger(&["import", "safari"], home.path(), home.path());
    assert!(output.status.success(), "{}", text(&output.stderr));
    let said = text(&output.stdout);
    assert!(
        said.contains(&format!("Read Safari's bookmarks in {}", own.display())),
        "{said}"
    );
    let written = std::fs::read_to_string(home.path().join("webtiger-safari-import.json")).unwrap();
    assert!(written.contains("\"app\": \"safari\""), "{written}");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn elsewhere_than_on_a_mac_it_looks_nowhere_by_itself() {
    let home = tempfile::tempdir().unwrap();
    copy_into(&home.path().join("Library").join("Safari"));
    let output = webtiger(&["import", "safari"], home.path(), home.path());
    assert!(!output.status.success());
    assert_eq!(
        text(&output.stderr),
        "error: Safari's bookmarks were not found on this machine; name the file with --from \
         (safari.file_missing)\n"
    );
}

#[test]
fn a_file_that_is_not_there_or_not_safaris_fails_with_words_and_a_code_and_writes_nothing() {
    let scratch = tempfile::tempdir().unwrap();
    let run = |from: &Path| {
        webtiger(
            &["import", "safari", "--from", from.to_str().unwrap()],
            scratch.path(),
            scratch.path(),
        )
    };
    let output = run(&scratch.path().join("nothing.plist"));
    assert!(!output.status.success());
    assert_eq!(
        text(&output.stderr),
        "error: there is no such file, nor a folder with Bookmarks.plist in it \
         (safari.file_missing)\n"
    );
    // The page of links Safari exports, which the import page opens.
    let exported = scratch.path().join("Safari Bookmarks.html");
    std::fs::write(
        &exported,
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
         <DL><DT><A HREF=\"https://a.example.com/\">A</A></DL>\n",
    )
    .unwrap();
    let output = run(&exported);
    assert!(!output.status.success());
    let said = text(&output.stderr);
    assert!(
        said.contains("is opened on WebTiger's import page"),
        "{said}"
    );
    assert!(said.ends_with("(safari.unreadable)\n"), "{said}");
    assert!(!scratch.path().join("webtiger-safari-import.json").exists());
}

#[cfg(unix)]
#[test]
fn a_file_it_may_not_read_is_said_with_the_two_ways_to_read_it() {
    use std::os::unix::fs::PermissionsExt as _;

    let scratch = tempfile::tempdir().unwrap();
    let file = copy_into(&scratch.path().join("Safari"));
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    // Whoever may read anything (root) reads it all the same.
    if std::fs::File::open(&file).is_err() {
        let output = webtiger(
            &["import", "safari", "--from", file.to_str().unwrap()],
            scratch.path(),
            scratch.path(),
        );
        assert!(!output.status.success());
        let said = text(&output.stderr);
        assert!(
            said.contains("Full Disk Access (System Settings, Privacy & Security)"),
            "{said}"
        );
        assert!(
            said.contains("export them from Safari (File, Export, Bookmarks…)"),
            "{said}"
        );
        assert!(said.ends_with("(safari.not_permitted)\n"), "{said}");
    }
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
}

#[test]
fn an_existing_file_is_kept_unless_forced() {
    let scratch = tempfile::tempdir().unwrap();
    let out = scratch.path().join("mine.json");
    std::fs::write(&out, "something of mine").unwrap();
    let from = fixture();
    let arguments = [
        "import",
        "safari",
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
            .contains("\"app\": \"safari\"")
    );
}
