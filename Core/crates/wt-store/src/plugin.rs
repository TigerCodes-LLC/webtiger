//! The plugins a person has loaded (114 §3.6): each as it was loaded, by its
//! manifest's id, with what was read from its manifest, the permissions it
//! was granted, whether it is on, and what went wrong last.
//!
//! What a plugin may be, and what is read from its manifest, are the core's:
//! the store keeps what it is given. A plugin's script and manifest are read
//! only when they are wanted: a script is up to a megabyte.

use rusqlite::{OptionalExtension, params};

use crate::{Store, StoreError};

/// A plugin, as the store keeps it, but for its manifest and its script.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptPlugin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// The permissions granted, as the core names them.
    pub granted: Vec<String>,
    /// Its commands, each its id and its title, in the manifest's order.
    pub commands: Vec<(String, String)>,
    pub on: bool,
    /// When it was loaded, by the core's clock.
    pub loaded_at: i64,
    /// What went wrong last, as a code; empty for nothing.
    pub went_wrong: String,
}

impl Store {
    /// The plugins loaded, by their ids.
    ///
    /// # Errors
    /// `Query` when the database refuses, `Corrupt` when a row is not what
    /// the schema says.
    pub fn plugins(&self) -> Result<Vec<KeptPlugin>, StoreError> {
        let mut plugins: Vec<KeptPlugin> = self
            .connection
            .prepare_cached(
                "SELECT id, name, version, description, granted, switched_on, loaded_at, went_wrong \
                 FROM plugin ORDER BY id",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| {
                        let granted: String = row.get(4)?;
                        Ok(KeptPlugin {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            version: row.get(2)?,
                            description: row.get(3)?,
                            granted: granted.split_whitespace().map(str::to_owned).collect(),
                            commands: Vec::new(),
                            on: row.get::<_, i64>(5)? == 1,
                            loaded_at: row.get(6)?,
                            went_wrong: row.get(7)?,
                        })
                    })?
                    .collect()
            })
            .map_err(|_| StoreError::Query)?;
        let commands: Vec<(String, String, String)> = self
            .connection
            .prepare_cached(
                "SELECT plugin_id, id, title FROM plugin_command ORDER BY plugin_id, position",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                    .collect()
            })
            .map_err(|_| StoreError::Query)?;
        for (plugin, id, title) in commands {
            let Some(kept) = plugins.iter_mut().find(|kept| kept.id == plugin) else {
                return Err(StoreError::Corrupt);
            };
            kept.commands.push((id, title));
        }
        Ok(plugins)
    }

    /// A plugin's script; `None` where no plugin has the id.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn plugin_script(&self, id: &str) -> Result<Option<String>, StoreError> {
        self.connection
            .query_row(
                "SELECT script FROM plugin WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| StoreError::Query)
    }

    /// Keeps a plugin, with its manifest and script as they were loaded, in
    /// the place of one with its id: all of it, or, when the database
    /// refuses, nothing.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn keep_plugin(
        &mut self,
        plugin: &KeptPlugin,
        manifest: &str,
        script: &str,
    ) -> Result<(), StoreError> {
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| StoreError::Query)?;
        transaction
            .execute("DELETE FROM plugin WHERE id = ?1", params![plugin.id])
            .map_err(|_| StoreError::Query)?;
        transaction
            .execute(
                "INSERT INTO plugin (id, name, version, description, manifest, script, granted, \
                 switched_on, loaded_at, went_wrong) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    plugin.id,
                    plugin.name,
                    plugin.version,
                    plugin.description,
                    manifest,
                    script,
                    plugin.granted.join(" "),
                    i64::from(plugin.on),
                    plugin.loaded_at,
                    plugin.went_wrong,
                ],
            )
            .map_err(|_| StoreError::Query)?;
        for (position, (id, title)) in plugin.commands.iter().enumerate() {
            let position = i64::try_from(position).map_err(|_| StoreError::Query)?;
            transaction
                .execute(
                    "INSERT INTO plugin_command (plugin_id, position, id, title) VALUES (?1, ?2, ?3, ?4)",
                    params![plugin.id, position, id, title],
                )
                .map_err(|_| StoreError::Query)?;
        }
        transaction.commit().map_err(|_| StoreError::Query)
    }

    /// Takes a plugin away, with its commands: whether there was one.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn remove_plugin(&mut self, id: &str) -> Result<bool, StoreError> {
        self.connection
            .execute("DELETE FROM plugin WHERE id = ?1", params![id])
            .map(|removed| removed > 0)
            .map_err(|_| StoreError::Query)
    }

    /// Switches a plugin on or off: whether there was one.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn set_plugin_on(&mut self, id: &str, on: bool) -> Result<bool, StoreError> {
        self.connection
            .execute(
                "UPDATE plugin SET switched_on = ?2 WHERE id = ?1",
                params![id, i64::from(on)],
            )
            .map(|changed| changed > 0)
            .map_err(|_| StoreError::Query)
    }

    /// Says what went wrong last with a plugin, as a code, or that nothing
    /// did (empty): whether there was one.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn set_plugin_went_wrong(&mut self, id: &str, code: &str) -> Result<bool, StoreError> {
        self.connection
            .execute(
                "UPDATE plugin SET went_wrong = ?2 WHERE id = ?1",
                params![id, code],
            )
            .map(|changed| changed > 0)
            .map_err(|_| StoreError::Query)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a test fails the way its assertions do")]
mod tests {
    use rusqlite::Connection;

    use super::*;

    fn hello() -> KeptPlugin {
        KeptPlugin {
            id: "com.example.hello".to_owned(),
            name: "Hello".to_owned(),
            version: "1.0.0".to_owned(),
            description: "Says hello.".to_owned(),
            granted: vec!["tabs".to_owned()],
            commands: vec![
                ("hello".to_owned(), "Say Hello".to_owned()),
                ("wave".to_owned(), "Wave".to_owned()),
            ],
            on: true,
            loaded_at: 1_700_000_000_000,
            went_wrong: String::new(),
        }
    }

    #[test]
    fn a_plugin_is_kept_with_its_commands_and_its_script() {
        let mut store = Store::open_in_memory().unwrap();
        assert!(store.plugins().unwrap().is_empty());
        store
            .keep_plugin(&hello(), "{\"id\": \"com.example.hello\"}", "main();")
            .unwrap();
        let other = KeptPlugin {
            id: "com.example.another".to_owned(),
            name: "Another".to_owned(),
            granted: Vec::new(),
            commands: Vec::new(),
            on: false,
            ..hello()
        };
        store.keep_plugin(&other, "{}", "other();").unwrap();
        assert_eq!(store.plugins().unwrap(), [other.clone(), hello()]);
        assert_eq!(
            store.plugin_script("com.example.hello").unwrap().as_deref(),
            Some("main();")
        );
        assert_eq!(store.plugin_script("com.example.none").unwrap(), None);
    }

    #[test]
    fn a_plugin_kept_again_takes_its_own_place() {
        let mut store = Store::open_in_memory().unwrap();
        store
            .keep_plugin(
                &KeptPlugin {
                    went_wrong: "plugin.script".to_owned(),
                    ..hello()
                },
                "{}",
                "old();",
            )
            .unwrap();
        let again = KeptPlugin {
            version: "2.0".to_owned(),
            granted: Vec::new(),
            commands: vec![("wave".to_owned(), "Wave Again".to_owned())],
            ..hello()
        };
        store.keep_plugin(&again, "{}", "new();").unwrap();
        assert_eq!(store.plugins().unwrap(), [again]);
        assert_eq!(
            store.plugin_script("com.example.hello").unwrap().as_deref(),
            Some("new();")
        );
    }

    #[test]
    fn a_plugin_is_switched_told_what_went_wrong_and_removed() {
        let mut store = Store::open_in_memory().unwrap();
        store.keep_plugin(&hello(), "{}", "main();").unwrap();
        assert!(store.set_plugin_on("com.example.hello", false).unwrap());
        assert!(
            store
                .set_plugin_went_wrong("com.example.hello", "plugin.memory")
                .unwrap()
        );
        assert_eq!(
            store.plugins().unwrap(),
            [KeptPlugin {
                on: false,
                went_wrong: "plugin.memory".to_owned(),
                ..hello()
            }]
        );
        assert!(!store.set_plugin_on("com.example.none", true).unwrap());
        assert!(!store.set_plugin_went_wrong("com.example.none", "").unwrap());
        assert!(store.remove_plugin("com.example.hello").unwrap());
        assert!(!store.remove_plugin("com.example.hello").unwrap());
        assert!(store.plugins().unwrap().is_empty());
        let commands: i64 = store
            .connection
            .query_row("SELECT COUNT(*) FROM plugin_command", [], |row| row.get(0))
            .unwrap();
        assert_eq!(commands, 0, "its commands went with it");
    }

    #[test]
    fn a_store_from_before_plugins_has_none_and_takes_them() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("store.sqlite");
        drop(Store::open(&path).unwrap());
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch("PRAGMA user_version = 23;").unwrap();
        let tables: i64 = old
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name IN ('plugin', 'plugin_command')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(tables, 0, "as version 23 had it");
        drop(old);

        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        assert!(store.plugins().unwrap().is_empty());
        store.keep_plugin(&hello(), "{}", "main();").unwrap();
        assert_eq!(store.plugins().unwrap(), [hello()]);
    }
}
