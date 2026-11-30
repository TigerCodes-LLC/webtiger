//! The lists of rules a person added to Guard (081): each an address, which
//! the shell fetches for the core, and whose text the store keeps.
//!
//! **A list is somebody else's words, taken on a person's say-so.** Its
//! rules stand with a person's own as one set (see `guard.rs`): whoever
//! holds the blocker is told the texts of the lists that are on, with the
//! person's rules, each time any of it changes.
//!
//! **The core does no networking.** It asks the shell to fetch
//! ([`wt_proto::v1::Fetch`]), and what comes of it arrives as requests
//! ([`wt_proto::v1::Fetched`]): parts of the body, then its end; or "not
//! changed"; or a code. Nothing is waited for: each is acted on as it
//! arrives.
//!
//! **A list's text is not held here.** It is megabytes, and is wanted only
//! when the blocker is made: it is read from the store then.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Duration;

use wt_core::{Address, Timestamp};
use wt_proto::v1::{
    Ack, AddGuardList, Fetch, Fetched, GuardList, GuardListAdded, GuardLists, RefreshGuardLists,
    RemoveGuardList, SetGuardListOn, fetched, host_request, response,
};
use wt_store::{Arrived, KeptList, Store};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;

/// The most lists there may be (081 D5).
pub(crate) const MOST_LISTS: usize = 20;

/// The longest a list may be, in bytes of text (081 D5): the largest public
/// lists are a few megabytes, and a wrong address is not kept.
pub(crate) const MOST_LIST_BYTES: usize = 16 * 1024 * 1024;

/// A list is asked for again when so long has gone by since it was last
/// asked for, in milliseconds: a day (081 D4).
pub(crate) const FETCH_EVERY_MILLIS: i64 = 24 * 60 * 60 * 1000;

/// A fetch that has not ended after so long, in milliseconds, is given up.
pub(crate) const FETCH_GIVEN_UP_MILLIS: i64 = 5 * 60 * 1000;

/// How long after the app has been asked its first thing the lists are
/// first looked at for one to fetch: not while it is starting.
pub const LISTS_FIRST_LOOK: Duration = Duration::from_secs(10);

/// How often they are looked at after that, while some list is on.
pub const LISTS_LOOK_EVERY: Duration = Duration::from_secs(10 * 60);

/// How many of a list's first lines are read for what it calls itself.
const TITLE_WITHIN_LINES: usize = 60;

/// The longest name a list may give itself, in letters: more is cut off.
const LONGEST_TITLE: usize = 120;

/// A list, as the app holds it: what the store keeps of it but its text.
pub(crate) struct List {
    kept: KeptList,
    /// How many of its lines are rules in force, and how many cannot be
    /// used, on this shell's engine: counted when somebody asks, and kept
    /// until its text changes.
    counted: Cell<Option<(u32, u32)>>,
}

/// A fetch that is going.
struct Fetching {
    list: i64,
    begun: Timestamp,
    /// What has come of the body so far.
    body: Vec<u8>,
    /// More came than a list may be: the rest is not kept, and what comes
    /// of the fetch is that it was too long.
    too_long: bool,
}

/// The lists, and the fetches that are going.
#[derive(Default)]
pub(crate) struct Lists {
    lists: Vec<List>,
    fetching: BTreeMap<u64, Fetching>,
    last_fetch: u64,
}

impl Lists {
    /// The lists the store has kept; none when it cannot say.
    pub(crate) fn kept(store: &Store) -> Lists {
        Lists {
            lists: store
                .guard_lists()
                .unwrap_or_default()
                .into_iter()
                .map(|kept| List {
                    kept,
                    counted: Cell::new(None),
                })
                .collect(),
            ..Lists::default()
        }
    }

    fn find(&mut self, id: i64) -> Option<&mut List> {
        self.lists.iter_mut().find(|list| list.kept.id == id)
    }

    fn is_fetching(&self, id: i64) -> bool {
        self.fetching.values().any(|fetching| fetching.list == id)
    }
}

/// What a list calls itself: what follows "! Title:" among its first lines.
/// Nothing, when it says nothing.
fn title_of(text: &str) -> String {
    text.lines()
        .take(TITLE_WITHIN_LINES)
        .find_map(|line| line.trim().strip_prefix('!')?.trim().strip_prefix("Title:"))
        .map(|title| title.trim().chars().take(LONGEST_TITLE).collect())
        .unwrap_or_default()
}

/// Whether an address is this device's own (`localhost`, a loopback
/// address), in the clear or not.
fn is_this_devices(address: &Address) -> bool {
    address
        .host()
        .and_then(|host| Address::parse(&format!("http://{host}/")).ok())
        .is_some_and(|plain| plain.is_trustworthy())
}

/// The code a list is said to have failed by, for what a shell said of its
/// fetch.
fn code_of(failed: &str) -> &'static str {
    match failed {
        "fetch.unreachable" => "guard.list_unreachable",
        "fetch.status" => "guard.list_not_found",
        "fetch.too_long" => "guard.list_too_long",
        "fetch.not_secure" => "guard.list_not_secure",
        _ => "guard.list_failed",
    }
}

/// A list's number as the contract has it. (None is ever negative.)
fn number(id: i64) -> u64 {
    u64::try_from(id).unwrap_or_default()
}

/// A list's number as the store has it; one the store has none of, for a
/// number that is no list's.
fn kept_number(id: u64) -> i64 {
    i64::try_from(id).unwrap_or(-1)
}

impl App {
    /// The texts of the lists that are on, in the order they were added:
    /// read from the store, where they are kept. (A list that has not
    /// arrived has none.)
    pub(crate) fn list_texts_in_force(&self) -> Vec<String> {
        let on: Vec<i64> = self
            .lists
            .borrow()
            .lists
            .iter()
            .filter(|list| list.kept.on && list.kept.fetched_at > 0)
            .map(|list| list.kept.id)
            .collect();
        let store = self.store.borrow();
        on.into_iter()
            .filter_map(|id| store.guard_list_text(id).ok().flatten())
            .filter(|text| !text.is_empty())
            .collect()
    }

    /// The lists a person added, with what is known of each.
    pub(crate) fn query_guard_lists(&self) -> response::Kind {
        // (Nothing is borrowed while the counter's code runs.)
        let counter = self.rules_counter.borrow().clone();
        let uncounted: Vec<i64> = self
            .lists
            .borrow()
            .lists
            .iter()
            .filter(|list| list.counted.get().is_none() && list.kept.fetched_at > 0)
            .map(|list| list.kept.id)
            .collect();
        if let Some(count) = counter {
            for id in uncounted {
                let text = self.store.borrow().guard_list_text(id).ok().flatten();
                let counted = count(text.as_deref().unwrap_or_default(), self.rule_lists, true);
                if let Some(list) = self.lists.borrow_mut().find(id) {
                    list.counted.set(Some(counted));
                }
            }
        }
        let lists = self.lists.borrow();
        response::Kind::GuardLists(GuardLists {
            lists: lists
                .lists
                .iter()
                .map(|list| {
                    let (in_force, unused) = list.counted.get().unwrap_or_default();
                    let name = if list.kept.title.is_empty() {
                        Address::parse(&list.kept.address)
                            .ok()
                            .and_then(|address| address.host().map(str::to_owned))
                            .unwrap_or_default()
                    } else {
                        list.kept.title.clone()
                    };
                    GuardList {
                        id: number(list.kept.id),
                        address: list.kept.address.clone(),
                        name,
                        on: list.kept.on,
                        in_force,
                        unused,
                        fetched_at: list.kept.fetched_at,
                        error: list.kept.error.clone(),
                        fetching: lists.is_fetching(list.kept.id),
                    }
                })
                .collect(),
        })
    }

    /// Adds a list by its address: kept, on, and asked for at once.
    pub(crate) fn add_guard_list(&self, add: &AddGuardList) -> AppFuture {
        let field = |code: &'static str| refuse(AppError::new(code).field("address"));
        let Some(address) = Address::web(&add.address).filter(|a| a.host().is_some()) else {
            return field("guard.list_address");
        };
        if self.lists_of_this_device_only {
            if !is_this_devices(&address) {
                return field("guard.list_not_this_device");
            }
        } else if !address.is_trustworthy() {
            // In the clear, a list can be changed on its way (081 D2).
            return field("guard.list_not_secure");
        }
        let there = |lists: &Lists| {
            lists
                .lists
                .iter()
                .any(|list| list.kept.address == address.as_str())
        };
        if there(&self.lists.borrow()) {
            return field("guard.list_exists");
        }
        if self.lists.borrow().lists.len() >= MOST_LISTS {
            return refuse(AppError::new("guard.lists_full"));
        }
        let now = self.clock.now();
        let added = self
            .store
            .borrow_mut()
            .add_guard_list(address.as_str(), now.unix_millis());
        let Ok(Some(id)) = added else {
            return refuse(AppError::new("guard.list_not_kept"));
        };
        self.lists.borrow_mut().lists.push(List {
            kept: KeptList {
                id,
                address: address.as_str().to_owned(),
                title: String::new(),
                on: true,
                etag: String::new(),
                last_modified: String::new(),
                fetched_at: 0,
                tried_at: 0,
                error: String::new(),
            },
            counted: Cell::new(None),
        });
        self.fetch(id);
        Box::pin(std::future::ready(Ok(response::Kind::GuardListAdded(
            GuardListAdded { id: number(id) },
        ))))
    }

    /// Takes a list away, with its rules.
    pub(crate) fn remove_guard_list(&self, remove: &RemoveGuardList) -> AppFuture {
        let id = kept_number(remove.id);
        let had_rules = {
            let mut lists = self.lists.borrow_mut();
            let Some(at) = lists.lists.iter().position(|list| list.kept.id == id) else {
                return refuse(AppError::new("guard.list_unknown").field("id"));
            };
            let gone = lists.lists.remove(at);
            // What is still on its way is nobody's.
            lists.fetching.retain(|_, fetching| fetching.list != id);
            gone.kept.on && gone.kept.fetched_at > 0
        };
        let _ = self.store.borrow_mut().remove_guard_list(id);
        self.guard_rules_are(had_rules)
    }

    /// Turns a list off, or on.
    pub(crate) fn set_guard_list_on(&self, set: &SetGuardListOn) -> AppFuture {
        let id = kept_number(set.id);
        let (changed, has_rules) = {
            let mut lists = self.lists.borrow_mut();
            let Some(list) = lists.find(id) else {
                return refuse(AppError::new("guard.list_unknown").field("id"));
            };
            let changed = list.kept.on != set.on;
            list.kept.on = set.on;
            (changed, list.kept.fetched_at > 0)
        };
        if changed {
            let _ = self.store.borrow_mut().set_guard_list_on(id, set.on);
            if set.on {
                // One that was off was not asked for while it was.
                self.fetch_if_due(id, self.clock.now());
            }
        }
        self.guard_rules_are(changed && has_rules)
    }

    /// Asks for a list again now; with no id, for every list that is on.
    pub(crate) fn refresh_guard_lists(&self, refresh: &RefreshGuardLists) -> AppFuture {
        let asked: Vec<i64> = if refresh.id == 0 {
            let lists = self.lists.borrow();
            lists
                .lists
                .iter()
                .filter(|list| list.kept.on)
                .map(|list| list.kept.id)
                .collect()
        } else {
            let id = kept_number(refresh.id);
            if self.lists.borrow_mut().find(id).is_none() {
                return refuse(AppError::new("guard.list_unknown").field("id"));
            }
            vec![id]
        };
        for id in asked {
            self.fetch(id);
        }
        Box::pin(std::future::ready(Ok(response::Kind::Ack(Ack {}))))
    }

    /// The answer to a request that changed which lists are in force
    /// (`changed`), or did not: when it did, whoever holds the blocker has
    /// been told before this returns, and what is returned waits for a shell
    /// whose engine reads a list to say it is in the old one's place (076),
    /// as when a person's rules are set.
    fn guard_rules_are(&self, changed: bool) -> AppFuture {
        let handing = if changed {
            self.tell_guard_rules();
            self.hand_over_rule_list(false)
        } else {
            None
        };
        Box::pin(async move {
            if let Some(handing) = handing {
                let _ = handing.await;
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// Some list is on: there is something to look for.
    #[must_use]
    pub fn fetches_lists(&self) -> bool {
        self.lists.borrow().lists.iter().any(|list| list.kept.on)
    }

    /// Looks for lists to ask for, now: each that is on and was last asked
    /// for a day ago or longer, or never. And gives up the fetches that have
    /// been going too long. While no list is on nothing is looked at, and
    /// the clock is not read.
    pub fn fetch_due_lists(&self) {
        if !self.fetches_lists() {
            return;
        }
        let now = self.clock.now();
        let given_up: Vec<u64> = self
            .lists
            .borrow()
            .fetching
            .iter()
            .filter(|(_, fetching)| {
                now.unix_millis()
                    .saturating_sub(fetching.begun.unix_millis())
                    >= FETCH_GIVEN_UP_MILLIS
            })
            .map(|(fetch, _)| *fetch)
            .collect();
        for fetch in given_up {
            self.fetch_failed(fetch, "guard.list_unreachable");
        }
        let on: Vec<i64> = self
            .lists
            .borrow()
            .lists
            .iter()
            .filter(|list| list.kept.on)
            .map(|list| list.kept.id)
            .collect();
        for id in on {
            self.fetch_if_due(id, now);
        }
    }

    fn fetch_if_due(&self, id: i64, now: Timestamp) {
        // (One that was never asked for was last asked for at no time at
        // all, which is long ago.)
        let due = self.lists.borrow_mut().find(id).is_some_and(|list| {
            now.unix_millis().saturating_sub(list.kept.tried_at) >= FETCH_EVERY_MILLIS
        });
        if due {
            self.fetch(id);
        }
    }

    /// Asks the shell for a list, unless it is being fetched already: with
    /// what its last answer said of itself (nothing, until one has arrived),
    /// so that a list that has not changed is not sent again.
    fn fetch(&self, id: i64) {
        let now = self.clock.now();
        let asking = {
            let mut lists = self.lists.borrow_mut();
            if lists.is_fetching(id) {
                return;
            }
            let Some(list) = lists.find(id) else {
                return;
            };
            let (url, etag, last_modified) = (
                list.kept.address.clone(),
                list.kept.etag.clone(),
                list.kept.last_modified.clone(),
            );
            lists.last_fetch = lists.last_fetch.saturating_add(1);
            let fetch_id = lists.last_fetch;
            lists.fetching.insert(
                fetch_id,
                Fetching {
                    list: id,
                    begun: now,
                    body: Vec::new(),
                    too_long: false,
                },
            );
            Fetch {
                fetch_id,
                url,
                etag,
                last_modified,
                most_bytes: u64::try_from(MOST_LIST_BYTES).unwrap_or(u64::MAX),
            }
        };
        let fetch_id = asking.fetch_id;
        let asked = self.host.request(host_request::Kind::Fetch(asking));
        // Asked already; this waits for the shell to say it has begun. One
        // that cannot begin, or never says, has failed.
        let app = self.clone();
        tokio::task::spawn_local(async move {
            if asked.await.is_err() {
                app.fetch_failed(fetch_id, "guard.list_unreachable");
            }
        });
    }

    /// What has come of a fetch: taken as it arrives.
    pub(crate) fn fetched(&self, arrived: Fetched) -> AppFuture {
        let fetch = arrived.fetch_id;
        let mut changed = false;
        match arrived.what {
            Some(fetched::What::Part(part)) => {
                if let Some(fetching) = self.lists.borrow_mut().fetching.get_mut(&fetch) {
                    if fetching.too_long
                        || fetching.body.len().saturating_add(part.len()) > MOST_LIST_BYTES
                    {
                        // Not kept: and what came before is let go at once.
                        fetching.too_long = true;
                        fetching.body = Vec::new();
                    } else {
                        fetching.body.extend_from_slice(&part);
                    }
                }
            }
            Some(fetched::What::End(end)) => {
                let ended = self.lists.borrow_mut().fetching.remove(&fetch);
                if let Some(ended) = ended {
                    if ended.too_long {
                        self.list_tried(ended.list, "guard.list_too_long");
                    } else {
                        match String::from_utf8(ended.body) {
                            Ok(text) => {
                                changed = self.list_arrived(
                                    ended.list,
                                    &text,
                                    &end.etag,
                                    &end.last_modified,
                                );
                            }
                            Err(_) => self.list_tried(ended.list, "guard.list_not_text"),
                        }
                    }
                }
            }
            Some(fetched::What::NotChanged(_)) => {
                let ended = self.lists.borrow_mut().fetching.remove(&fetch);
                if let Some(ended) = ended {
                    self.list_tried(ended.list, "");
                }
            }
            Some(fetched::What::Failed(code)) => self.fetch_failed(fetch, code_of(&code)),
            None => {}
        }
        self.guard_rules_are(changed)
    }

    /// A fetch has failed, by a code of the list's own: the list is as it
    /// was, and says why.
    fn fetch_failed(&self, fetch: u64, code: &str) {
        let ended = self.lists.borrow_mut().fetching.remove(&fetch);
        if let Some(ended) = ended {
            self.list_tried(ended.list, code);
        }
    }

    /// A list was asked for and nothing new came of it: unchanged (no
    /// `error`), or failed.
    fn list_tried(&self, id: i64, error: &str) {
        let now = self.clock.now().unix_millis();
        if let Some(list) = self.lists.borrow_mut().find(id) {
            list.kept.tried_at = now;
            error.clone_into(&mut list.kept.error);
        }
        let _ = self.store.borrow_mut().guard_list_tried(id, now, error);
    }

    /// A list's text has arrived: kept in place of what there was. Whether
    /// that changed the rules in force: it did, when the list is on.
    fn list_arrived(&self, id: i64, text: &str, etag: &str, last_modified: &str) -> bool {
        let now = self.clock.now().unix_millis();
        let title = title_of(text);
        let kept = self.store.borrow_mut().guard_list_arrived(
            id,
            Arrived {
                text,
                title: &title,
                etag,
                last_modified,
            },
            now,
        );
        if !matches!(kept, Ok(true)) {
            // A store that refuses keeps nothing: the list is as it was.
            self.list_tried(id, "guard.list_not_kept");
            return false;
        }
        let mut lists = self.lists.borrow_mut();
        let Some(list) = lists.find(id) else {
            return false;
        };
        list.kept.title = title;
        etag.clone_into(&mut list.kept.etag);
        last_modified.clone_into(&mut list.kept.last_modified);
        list.kept.fetched_at = now;
        list.kept.tried_at = now;
        list.kept.error.clear();
        list.counted.set(None);
        list.kept.on
    }
}
