//! Link rules (087): what each looks for in an address that comes from
//! another app, how, and the Space such an address opens in.
//!
//! What a rule may look for, how many there may be and which of them an
//! address is sent by are the core's; the store keeps what it is given, in
//! the order it was given it.

use rusqlite::params;
use wt_core::SpaceId;

use crate::{Store, StoreError};

/// A rule, as the store keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptLinkRule {
    /// Its number. Never used twice: a rule added later has a larger one,
    /// and is tried later.
    pub id: i64,
    /// What it looks for.
    pub pattern: String,
    /// How: true when the address is to be the text, false when it is to
    /// have it in it.
    pub is: bool,
    pub space: SpaceId,
}

fn key(space: SpaceId) -> Result<i64, StoreError> {
    i64::try_from(space.get()).map_err(|_| StoreError::Query)
}

/// How a rule looks, as the table says it.
fn how(is: bool) -> i64 {
    if is { 2 } else { 1 }
}

impl Store {
    /// The rules, in the order they were added, which is the order they are
    /// tried in.
    ///
    /// # Errors
    /// `Query` when the database refuses, `Corrupt` when a row is not what
    /// the schema says.
    pub fn link_rules(&self) -> Result<Vec<KeptLinkRule>, StoreError> {
        let rows: Vec<(i64, String, i64, i64)> = self
            .connection
            .prepare_cached("SELECT id, pattern, how, space_id FROM link_rule ORDER BY id")
            .and_then(|mut statement| {
                statement
                    .query_map([], |row| {
                        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                    })?
                    .collect()
            })
            .map_err(|_| StoreError::Query)?;
        rows.into_iter()
            .map(|(id, pattern, how, space)| {
                Ok(KeptLinkRule {
                    id,
                    pattern,
                    is: how == 2,
                    space: SpaceId(u64::try_from(space).map_err(|_| StoreError::Corrupt)?),
                })
            })
            .collect()
    }

    /// Adds a rule, after the ones there are: its number. `None` when the
    /// same rule is there already: the same text, looked for the same way,
    /// for the same Space.
    ///
    /// # Errors
    /// `Query` when the database refuses: no text, or a Space there is not.
    /// Nothing is then added.
    pub fn add_link_rule(
        &mut self,
        pattern: &str,
        is: bool,
        space: SpaceId,
    ) -> Result<Option<i64>, StoreError> {
        let added = self
            .connection
            .execute(
                "INSERT INTO link_rule (pattern, how, space_id) VALUES (?1, ?2, ?3) \
                 ON CONFLICT (pattern, how, space_id) DO NOTHING",
                params![pattern, how(is), key(space)?],
            )
            .map_err(|_| StoreError::Query)?;
        Ok((added > 0).then(|| self.connection.last_insert_rowid()))
    }

    /// Takes a rule away: whether there was one.
    ///
    /// # Errors
    /// `Query` when the database refuses.
    pub fn remove_link_rule(&mut self, id: i64) -> Result<bool, StoreError> {
        self.connection
            .execute("DELETE FROM link_rule WHERE id = ?1", params![id])
            .map(|removed| removed > 0)
            .map_err(|_| StoreError::Query)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a test fails the way its assertions do")]
mod tests {
    use rusqlite::Connection;
    use wt_core::{Timestamp, Uuid};

    use super::*;
    use crate::Logins;

    const MINE: Uuid = Uuid::from_bytes([7; 16]);

    fn said(rules: &[KeptLinkRule]) -> Vec<String> {
        rules
            .iter()
            .map(|rule| {
                format!(
                    "{} {} {} -> {}",
                    rule.id,
                    if rule.is { "is" } else { "contains" },
                    rule.pattern,
                    rule.space.get()
                )
            })
            .collect()
    }

    #[test]
    fn rules_are_kept_in_the_order_they_were_added_and_one_is_never_there_twice() {
        let mut store = Store::open_in_memory().unwrap();
        let home = store.default_space(MINE, Timestamp(1)).unwrap();
        let work = store
            .create_space(
                "Work",
                Logins::Own(Uuid::from_bytes([8; 16])),
                "",
                "",
                Timestamp(2),
            )
            .unwrap()
            .unwrap();
        assert_eq!(store.link_rules().unwrap(), []);
        let first = store
            .add_link_rule("tracker.example.com", false, work.id)
            .unwrap()
            .unwrap();
        let second = store
            .add_link_rule("example.com/board", true, work.id)
            .unwrap()
            .unwrap();
        let third = store
            .add_link_rule("meet", false, home.id)
            .unwrap()
            .unwrap();
        assert!(first < second && second < third);
        // The same rule again is not added; one that differs in any of the
        // three things is.
        assert_eq!(store.add_link_rule("meet", false, home.id).unwrap(), None);
        let fourth = store.add_link_rule("meet", true, home.id).unwrap().unwrap();
        let fifth = store
            .add_link_rule("meet", false, work.id)
            .unwrap()
            .unwrap();
        let sixth = store
            .add_link_rule("Meet", false, home.id)
            .unwrap()
            .unwrap();
        assert_eq!(
            said(&store.link_rules().unwrap()),
            [
                format!("{first} contains tracker.example.com -> {}", work.id.get()),
                format!("{second} is example.com/board -> {}", work.id.get()),
                format!("{third} contains meet -> {}", home.id.get()),
                format!("{fourth} is meet -> {}", home.id.get()),
                format!("{fifth} contains meet -> {}", work.id.get()),
                format!("{sixth} contains Meet -> {}", home.id.get()),
            ]
        );
        // One is taken away: the others are as they were, in their order;
        // and one added afterwards is the last, with a number never used.
        assert!(store.remove_link_rule(second).unwrap());
        assert!(!store.remove_link_rule(second).unwrap());
        assert!(!store.remove_link_rule(9_999).unwrap());
        let seventh = store
            .add_link_rule("example.com/board", true, work.id)
            .unwrap()
            .unwrap();
        assert!(seventh > sixth);
        assert_eq!(
            store
                .link_rules()
                .unwrap()
                .iter()
                .map(|rule| rule.id)
                .collect::<Vec<_>>(),
            [first, third, fourth, fifth, sixth, seventh]
        );
        // The last is taken away, and another added: the number of the one
        // that went is not used again.
        assert!(store.remove_link_rule(seventh).unwrap());
        let eighth = store
            .add_link_rule("example.com/other", true, work.id)
            .unwrap()
            .unwrap();
        assert!(eighth > seventh);
    }

    #[test]
    fn a_rule_with_no_text_or_for_a_space_there_is_not_is_refused_and_nothing_is_added() {
        let mut store = Store::open_in_memory().unwrap();
        let home = store.default_space(MINE, Timestamp(1)).unwrap();
        assert_eq!(
            store.add_link_rule("", false, home.id),
            Err(StoreError::Query)
        );
        assert_eq!(
            store.add_link_rule("meet", false, SpaceId(home.id.get() + 40)),
            Err(StoreError::Query)
        );
        assert_eq!(store.link_rules().unwrap(), []);
    }

    #[test]
    fn rules_are_there_after_the_store_is_opened_again_and_an_older_store_gains_the_table() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("webtiger.sqlite");
        let mut store = Store::open(&path).unwrap();
        let home = store.default_space(MINE, Timestamp(1)).unwrap();
        let id = store
            .add_link_rule("tracker.example.com", true, home.id)
            .unwrap()
            .unwrap();
        drop(store);
        let store = Store::open(&path).unwrap();
        assert_eq!(
            store.link_rules().unwrap(),
            [KeptLinkRule {
                id,
                pattern: "tracker.example.com".to_owned(),
                is: true,
                space: home.id,
            }]
        );
        drop(store);

        // A store from before there were rules: opened, it has the table,
        // and none.
        let old = Connection::open(&path).unwrap();
        crate::schema::undo_24(&old);
        old.execute_batch(
            "ALTER TABLE tab DROP COLUMN split_share; DROP TABLE login_set_gone; DROP TABLE link_rule; PRAGMA user_version = 20;",
        )
        .unwrap();
        drop(old);
        let mut store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), crate::SCHEMA_VERSION);
        assert_eq!(store.link_rules().unwrap(), []);
        assert!(
            store
                .add_link_rule("meet", false, home.id)
                .unwrap()
                .is_some()
        );
    }
}
