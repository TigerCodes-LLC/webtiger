//! A plugin's folder, as a shell hands it to the core, checked (114 §3.1).
//!
//! The manifest is read by QuickJS's own `JSON.parse`, in a runtime of its
//! own with a small ceiling: the app's crates have no other reader of JSON.
//! Everything in it is checked, and anything the core does not know is
//! refused rather than passed over (114 D5): a manifest written for a later
//! WebTiger is not taken in part.

use rquickjs::{Context, Object, Runtime, Value};

use crate::code;

/// The permissions a plugin may ask for (114 §3.4).
pub const PERMISSIONS: &[&str] = &["tabs"];

/// The most commands a manifest names.
pub const MOST_COMMANDS: usize = 20;

const MANIFEST_FILE: &str = "manifest.json";
const MOST_FILES: usize = 32;
const MOST_FILE_BYTES: usize = 1 << 20;
const MOST_BYTES: usize = 2 << 20;
const MOST_MANIFEST_BYTES: usize = 64 << 10;
/// The manifest's runtime: a manifest of 64 KB needs far less.
const MANIFEST_MEMORY: usize = 1 << 20;
const MANIFEST_STACK: usize = 256 << 10;

const KEYS: &[&str] = &[
    "id",
    "name",
    "version",
    "description",
    "main",
    "permissions",
    "commands",
];
const COMMAND_KEYS: &[&str] = &["id", "title"];

const MOST_ID_BYTES: usize = 100;
const MOST_NAME_CHARACTERS: usize = 40;
const MOST_DESCRIPTION_CHARACTERS: usize = 200;
const MOST_SCRIPT_NAME_BYTES: usize = 255;
const MOST_COMMAND_ID_BYTES: usize = 40;
const MOST_TITLE_CHARACTERS: usize = 60;

/// A command a plugin offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub id: String,
    /// The author's words, in the author's language.
    pub title: String,
}

/// A plugin read from its folder: what its manifest says, checked, and the
/// script it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub version: String,
    /// Empty where the manifest has none.
    pub description: String,
    pub main: String,
    /// As the manifest names them, each once.
    pub permissions: Vec<String>,
    pub commands: Vec<Command>,
    /// The manifest, as it was handed over.
    pub manifest: String,
    /// What `main` names.
    pub script: String,
}

/// Reads a plugin from its folder's files, by name: `manifest.json` and the
/// script it names; any other file is passed over.
///
/// # Errors
/// A `plugin.*` code ([`code`]): what is wrong first, of the files' sizes,
/// then the manifest, field by field, then the script.
pub fn read_plugin(files: &[(&str, &[u8])]) -> Result<Plugin, &'static str> {
    if files.len() > MOST_FILES {
        return Err(code::TOO_BIG);
    }
    let mut total: usize = 0;
    for (_, content) in files {
        if content.len() > MOST_FILE_BYTES {
            return Err(code::TOO_BIG);
        }
        total = total.saturating_add(content.len());
    }
    if total > MOST_BYTES {
        return Err(code::TOO_BIG);
    }
    let manifest = file(files, MANIFEST_FILE).ok_or(code::MANIFEST)?;
    if manifest.len() > MOST_MANIFEST_BYTES {
        return Err(code::TOO_BIG);
    }
    let manifest = std::str::from_utf8(manifest).map_err(|_| code::MANIFEST)?;
    // A byte-order mark, as some editors write, is not JSON's.
    let read = read_manifest(manifest.strip_prefix('\u{feff}').unwrap_or(manifest))?;
    let script = file(files, &read.main).ok_or(code::MAIN)?;
    let script = std::str::from_utf8(script).map_err(|_| code::MAIN)?;
    Ok(Plugin {
        id: read.id,
        name: read.name,
        version: read.version,
        description: read.description,
        main: read.main,
        permissions: read.permissions,
        commands: read.commands,
        manifest: manifest.to_owned(),
        script: script.to_owned(),
    })
}

fn file<'a>(files: &[(&str, &'a [u8])], name: &str) -> Option<&'a [u8]> {
    files
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, content)| *content)
}

/// What a manifest says, checked.
struct Read {
    id: String,
    name: String,
    version: String,
    description: String,
    main: String,
    permissions: Vec<String>,
    commands: Vec<Command>,
}

fn read_manifest(text: &str) -> Result<Read, &'static str> {
    let runtime = Runtime::new().map_err(|_| code::MANIFEST)?;
    runtime.set_memory_limit(MANIFEST_MEMORY);
    runtime.set_max_stack_size(MANIFEST_STACK);
    let context = Context::full(&runtime).map_err(|_| code::MANIFEST)?;
    context.with(|ctx| match ctx.json_parse(text) {
        Ok(value) => read_value(&value),
        Err(_) => {
            // What JSON.parse threw is of no use to anyone: the code says it.
            drop(ctx.catch());
            Err(code::MANIFEST)
        }
    })
}

fn read_value(value: &Value<'_>) -> Result<Read, &'static str> {
    let manifest = plain_object(value)?;
    known_keys(&manifest, KEYS)?;
    let id = text(&manifest, "id")?.ok_or(code::ID)?;
    if !is_plugin_id(&id) {
        return Err(code::ID);
    }
    let name = text(&manifest, "name")?.ok_or(code::NAME)?;
    if !is_words(&name, MOST_NAME_CHARACTERS) {
        return Err(code::NAME);
    }
    let version = text(&manifest, "version")?.ok_or(code::VERSION)?;
    if !is_version(&version) {
        return Err(code::VERSION);
    }
    let description = text(&manifest, "description")?.unwrap_or_default();
    if !description.is_empty() && !is_words(&description, MOST_DESCRIPTION_CHARACTERS) {
        return Err(code::DESCRIPTION);
    }
    let main = text(&manifest, "main")?.ok_or(code::MAIN)?;
    if !is_script_name(&main) {
        return Err(code::MAIN);
    }
    Ok(Read {
        id,
        name,
        version,
        description,
        main,
        permissions: permissions(&manifest)?,
        commands: commands(&manifest)?,
    })
}

fn permissions(manifest: &Object<'_>) -> Result<Vec<String>, &'static str> {
    let Some(items) = list(manifest, "permissions")? else {
        return Ok(Vec::new());
    };
    let mut permissions: Vec<String> = Vec::new();
    for item in items {
        let name = string(&item).ok_or(code::MANIFEST)?;
        let known = PERMISSIONS
            .iter()
            .find(|known| **known == name)
            .ok_or(code::PERMISSION_UNKNOWN)?;
        if !permissions.iter().any(|named| named == known) {
            permissions.push((*known).to_owned());
        }
    }
    Ok(permissions)
}

fn commands(manifest: &Object<'_>) -> Result<Vec<Command>, &'static str> {
    let Some(items) = list(manifest, "commands")? else {
        return Ok(Vec::new());
    };
    if items.len() > MOST_COMMANDS {
        return Err(code::COMMAND);
    }
    let mut commands: Vec<Command> = Vec::new();
    for item in &items {
        let command = plain_object(item)?;
        known_keys(&command, COMMAND_KEYS)?;
        let id = text(&command, "id")?.ok_or(code::COMMAND)?;
        let title = text(&command, "title")?.ok_or(code::COMMAND)?;
        if !is_command_id(&id)
            || !is_words(&title, MOST_TITLE_CHARACTERS)
            || commands.iter().any(|named| named.id == id)
        {
            return Err(code::COMMAND);
        }
        commands.push(Command { id, title });
    }
    Ok(commands)
}

/// An object of JSON's: not an array, not null.
fn plain_object<'js>(value: &Value<'js>) -> Result<Object<'js>, &'static str> {
    if value.is_array() {
        return Err(code::MANIFEST);
    }
    value.as_object().cloned().ok_or(code::MANIFEST)
}

fn known_keys(object: &Object<'_>, known: &[&str]) -> Result<(), &'static str> {
    for key in object.keys::<String>() {
        let key = key.map_err(|_| code::MANIFEST)?;
        if !known.contains(&key.as_str()) {
            return Err(code::MANIFEST_KEY);
        }
    }
    Ok(())
}

/// A field that is a string, or that is not there.
fn text(object: &Object<'_>, key: &str) -> Result<Option<String>, &'static str> {
    let value: Value<'_> = object.get(key).map_err(|_| code::MANIFEST)?;
    if value.is_undefined() {
        return Ok(None);
    }
    string(&value).map(Some).ok_or(code::MANIFEST)
}

/// A field that is an array, or that is not there.
fn list<'js>(object: &Object<'js>, key: &str) -> Result<Option<Vec<Value<'js>>>, &'static str> {
    let value: Value<'js> = object.get(key).map_err(|_| code::MANIFEST)?;
    if value.is_undefined() {
        return Ok(None);
    }
    let array = value.as_array().ok_or(code::MANIFEST)?;
    array
        .iter::<Value<'js>>()
        .map(|item| item.map_err(|_| code::MANIFEST))
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn string(value: &Value<'_>) -> Option<String> {
    value.as_string().and_then(|string| string.to_string().ok())
}

/// Two or more parts joined by dots, each of lower-case letters, digits and
/// hyphens.
fn is_plugin_id(id: &str) -> bool {
    id.len() <= MOST_ID_BYTES && id.split('.').count() >= 2 && id.split('.').all(is_part)
}

fn is_command_id(id: &str) -> bool {
    id.len() <= MOST_COMMAND_ID_BYTES && is_part(id)
}

fn is_part(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// One to three numbers joined by dots.
fn is_version(version: &str) -> bool {
    let parts = version.split('.').count();
    (1..=3).contains(&parts)
        && version.split('.').all(|number| {
            (1..=9).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// Words a person is shown: not blank, at most `most` characters, and none
/// that is a control character or turns the direction of the text, so that
/// a plugin's name cannot be made to read as another's.
fn is_words(words: &str, most: usize) -> bool {
    let count = words.chars().count();
    count >= 1
        && count <= most
        && !words.trim().is_empty()
        && !words
            .chars()
            .any(|character| character.is_control() || turns_direction(character))
}

fn turns_direction(character: char) -> bool {
    matches!(
        character,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

/// A file at the folder's top whose name ends in `.js`.
fn is_script_name(name: &str) -> bool {
    name.len() <= MOST_SCRIPT_NAME_BYTES
        && name.len() > ".js".len()
        && name.ends_with(".js")
        && !name.starts_with('.')
        && !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = "webtiger.commands.on('hello', () => {});";

    fn manifest(fields: &str) -> String {
        format!(
            r#"{{"id": "com.example.hello", "name": "Hello", "version": "1.0.0", "main": "main.js"{fields}}}"#
        )
    }

    fn read(manifest: &str) -> Result<Plugin, &'static str> {
        read_plugin(&[
            ("manifest.json", manifest.as_bytes()),
            ("main.js", SCRIPT.as_bytes()),
        ])
    }

    #[test]
    fn a_manifest_is_read_with_its_script() {
        let text = manifest(
            r#", "description": "Says hello.", "permissions": ["tabs", "tabs"],
               "commands": [{"id": "hello", "title": "Say Hello"}, {"id": "wave-2", "title": "Wave"}]"#,
        );
        let plugin = read_plugin(&[
            ("notes.txt", b"not read".as_slice()),
            ("manifest.json", text.as_bytes()),
            ("main.js", SCRIPT.as_bytes()),
            ("other.js", b"not kept".as_slice()),
        ])
        .unwrap();
        assert_eq!(plugin.id, "com.example.hello");
        assert_eq!(plugin.name, "Hello");
        assert_eq!(plugin.version, "1.0.0");
        assert_eq!(plugin.description, "Says hello.");
        assert_eq!(plugin.main, "main.js");
        assert_eq!(plugin.permissions, ["tabs"]);
        assert_eq!(
            plugin.commands,
            [
                Command {
                    id: "hello".into(),
                    title: "Say Hello".into()
                },
                Command {
                    id: "wave-2".into(),
                    title: "Wave".into()
                },
            ]
        );
        assert_eq!(plugin.manifest, text);
        assert_eq!(plugin.script, SCRIPT);
    }

    #[test]
    fn what_may_be_left_out_is_empty() {
        let plugin = read(&manifest("")).unwrap();
        assert_eq!(plugin.description, "");
        assert!(plugin.permissions.is_empty());
        assert!(plugin.commands.is_empty());
    }

    #[test]
    fn a_byte_order_mark_is_passed_over() {
        let text = format!("\u{feff}{}", manifest(""));
        assert_eq!(read(&text).unwrap().manifest, text);
    }

    #[test]
    fn what_is_not_a_manifest_is_refused() {
        for text in [
            "",
            "{not json",
            "[]",
            "null",
            "\"text\"",
            "42",
            r#"{"id": 1}"#,
        ] {
            assert_eq!(read(text), Err(code::MANIFEST), "{text}");
        }
        assert_eq!(
            read_plugin(&[("main.js", SCRIPT.as_bytes())]),
            Err(code::MANIFEST)
        );
        assert_eq!(
            read_plugin(&[
                ("manifest.json", [0xff, 0xfe].as_slice()),
                ("main.js", SCRIPT.as_bytes())
            ]),
            Err(code::MANIFEST)
        );
        // Nested past the manifest's stack: refused, not a crash.
        let deep = format!("{}{}", "[".repeat(30_000), "]".repeat(30_000));
        assert_eq!(read(&deep), Err(code::MANIFEST));
    }

    #[test]
    fn a_field_of_the_wrong_kind_is_refused() {
        for fields in [
            r#", "description": 7"#,
            r#", "permissions": "tabs""#,
            r#", "permissions": [7]"#,
            r#", "commands": {"id": "hello"}"#,
            r#", "commands": ["hello"]"#,
            r#", "commands": [{"id": "hello", "title": null}]"#,
        ] {
            assert_eq!(read(&manifest(fields)), Err(code::MANIFEST), "{fields}");
        }
        assert_eq!(
            read(
                r#"{"id": "com.example.hello", "name": ["Hello"], "version": "1", "main": "main.js"}"#
            ),
            Err(code::MANIFEST)
        );
    }

    #[test]
    fn a_key_the_core_does_not_know_is_refused() {
        assert_eq!(
            read(&manifest(r#", "homepage": "x""#)),
            Err(code::MANIFEST_KEY)
        );
        assert_eq!(
            read(&manifest(r#", "__proto__": {}"#)),
            Err(code::MANIFEST_KEY)
        );
        assert_eq!(
            read(&manifest(
                r#", "commands": [{"id": "hello", "title": "Hi", "key": "x"}]"#
            )),
            Err(code::MANIFEST_KEY)
        );
    }

    #[test]
    fn each_field_is_checked() {
        let with = |field: &str, value: &str| {
            let text = manifest("").replacen(
                &format!(r#""{field}": "{}""#, original(field)),
                &format!(r#""{field}": {value}"#),
                1,
            );
            read(&text)
        };
        for id in [
            r#""hello""#,
            r#""Com.example""#,
            r#""com..example""#,
            r#""com.ex ample""#,
            r#"".com""#,
        ] {
            assert_eq!(with("id", id), Err(code::ID), "{id}");
        }
        assert_eq!(
            with("id", &format!(r#""com.{}""#, "a".repeat(97))),
            Err(code::ID)
        );
        assert!(with("id", &format!(r#""com.{}""#, "a".repeat(96))).is_ok());
        assert!(with("id", r#""a.b-2.c3""#).is_ok());
        for name in [r#""""#, r#""   ""#, r#""Line\nbreak""#, "\"Hel\\u202elo\""] {
            assert_eq!(with("name", name), Err(code::NAME), "{name}");
        }
        assert_eq!(
            with("name", &format!(r#""{}""#, "é".repeat(41))),
            Err(code::NAME)
        );
        assert!(with("name", &format!(r#""{}""#, "é".repeat(40))).is_ok());
        for version in [
            r#""""#,
            r#""1.0.0.0""#,
            r#""v1""#,
            r#""1..0""#,
            r#""1234567890""#,
        ] {
            assert_eq!(with("version", version), Err(code::VERSION), "{version}");
        }
        assert!(with("version", r#""2""#).is_ok());
        for main in [
            r#""main""#,
            r#""lib/main.js""#,
            r#""..\\main.js""#,
            r#"".js""#,
            r#"".hidden.js""#,
            r#""other.js""#,
        ] {
            assert_eq!(with("main", main), Err(code::MAIN), "{main}");
        }
        assert_eq!(
            read(&manifest(&format!(
                r#", "description": "{}""#,
                "d".repeat(201)
            ))),
            Err(code::DESCRIPTION)
        );
        assert!(
            read(&manifest(&format!(
                r#", "description": "{}""#,
                "d".repeat(200)
            )))
            .is_ok()
        );
    }

    fn original(field: &str) -> &'static str {
        match field {
            "id" => "com.example.hello",
            "name" => "Hello",
            "version" => "1.0.0",
            _ => "main.js",
        }
    }

    #[test]
    fn what_must_be_there_is_named_when_it_is_not() {
        assert_eq!(
            read(r#"{"name": "Hello", "version": "1", "main": "main.js"}"#),
            Err(code::ID)
        );
        assert_eq!(
            read(r#"{"id": "a.b", "version": "1", "main": "main.js"}"#),
            Err(code::NAME)
        );
        assert_eq!(
            read(r#"{"id": "a.b", "name": "Hello", "main": "main.js"}"#),
            Err(code::VERSION)
        );
        assert_eq!(
            read(r#"{"id": "a.b", "name": "Hello", "version": "1"}"#),
            Err(code::MAIN)
        );
    }

    #[test]
    fn a_permission_the_core_does_not_know_is_refused() {
        assert_eq!(
            read(&manifest(r#", "permissions": ["tabs", "history"]"#)),
            Err(code::PERMISSION_UNKNOWN)
        );
    }

    #[test]
    fn commands_are_checked() {
        for commands in [
            r#"[{"title": "Hi"}]"#,
            r#"[{"id": "hello"}]"#,
            r#"[{"id": "Hello", "title": "Hi"}]"#,
            r#"[{"id": "", "title": "Hi"}]"#,
            r#"[{"id": "hello", "title": ""}]"#,
            r#"[{"id": "hello", "title": "Hi"}, {"id": "hello", "title": "Again"}]"#,
        ] {
            assert_eq!(
                read(&manifest(&format!(r#", "commands": {commands}"#))),
                Err(code::COMMAND),
                "{commands}"
            );
        }
        let many = |count: usize| {
            let items: Vec<String> = (0..count)
                .map(|n| format!(r#"{{"id": "c{n}", "title": "C {n}"}}"#))
                .collect();
            read(&manifest(&format!(
                r#", "commands": [{}]"#,
                items.join(",")
            )))
        };
        assert_eq!(many(MOST_COMMANDS).unwrap().commands.len(), MOST_COMMANDS);
        assert_eq!(many(MOST_COMMANDS + 1), Err(code::COMMAND));
        let long = format!(
            r#", "commands": [{{"id": "{}", "title": "Hi"}}]"#,
            "c".repeat(41)
        );
        assert_eq!(read(&manifest(&long)), Err(code::COMMAND));
        let title = format!(
            r#", "commands": [{{"id": "c", "title": "{}"}}]"#,
            "t".repeat(61)
        );
        assert_eq!(read(&manifest(&title)), Err(code::COMMAND));
    }

    #[test]
    fn the_script_must_be_there_and_text() {
        let text = manifest("");
        assert_eq!(
            read_plugin(&[("manifest.json", text.as_bytes())]),
            Err(code::MAIN)
        );
        assert_eq!(
            read_plugin(&[
                ("manifest.json", text.as_bytes()),
                ("main.js", [0xc3, 0x28].as_slice())
            ]),
            Err(code::MAIN)
        );
    }

    #[test]
    fn too_much_is_refused() {
        let text = manifest("");
        let script = SCRIPT.as_bytes();
        let names: Vec<String> = (0..=MOST_FILES).map(|n| format!("f{n}.js")).collect();
        let mut files: Vec<(&str, &[u8])> =
            vec![("manifest.json", text.as_bytes()), ("main.js", script)];
        files.extend(
            names
                .iter()
                .take(MOST_FILES - 2)
                .map(|name| (name.as_str(), script)),
        );
        assert!(read_plugin(&files).is_ok(), "{} files", files.len());
        files.push((names[MOST_FILES].as_str(), script));
        assert_eq!(read_plugin(&files), Err(code::TOO_BIG));

        let big = vec![b' '; MOST_FILE_BYTES + 1];
        assert_eq!(
            read_plugin(&[
                ("manifest.json", text.as_bytes()),
                ("main.js", big.as_slice())
            ]),
            Err(code::TOO_BIG)
        );
        let half = vec![b' '; MOST_FILE_BYTES];
        assert!(
            read_plugin(&[
                ("manifest.json", text.as_bytes()),
                ("main.js", half.as_slice())
            ])
            .is_ok()
        );
        assert_eq!(
            read_plugin(&[
                ("manifest.json", text.as_bytes()),
                ("main.js", half.as_slice()),
                ("other.js", half.as_slice()),
            ]),
            Err(code::TOO_BIG)
        );
        let padded = format!("{text}{}", " ".repeat(MOST_MANIFEST_BYTES));
        assert_eq!(
            read_plugin(&[("manifest.json", padded.as_bytes()), ("main.js", script)]),
            Err(code::TOO_BIG)
        );
    }
}
