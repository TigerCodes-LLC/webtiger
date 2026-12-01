//! A person's own rules for Guard (066): one text, as they wrote it, kept in
//! the store and in force from the moment it is set. The blocker itself is
//! not here: whoever holds it (the fast path's side of the core) is told the
//! text each time it changes, and makes a new blocker of it.
//!
//! A shell whose engine asks an app about no request (WebKit) is handed the
//! same rules as a list that engine reads (076), each time they change. The
//! list is not made here either: whoever has the blocker's reading of the
//! rules makes it, when asked, and nobody in the core holds it.

use std::rc::Rc;

use wt_core::{GuardSwitches, LoginSetId, SpaceId, TabId};
use wt_proto::v1::{
    Ack, GuardRefused, GuardRuleList, GuardRules, GuardSwitch, NavigationCommand,
    QueryGuardRefused, SetGuard, SetGuardRules, WebViewCommand, host_request, response, set_guard,
};
use wt_store::Store;

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;
use crate::host::HostFuture;

/// The setting a person's rules are kept in.
const SETTING: &str = "guard.rules";

/// The most a person's rules may be, in bytes of text (066 D5): they are a
/// person's rules, and not a list by another way.
pub(crate) const MOST_RULES: usize = 256 * 1024;

/// Who is told the rules that are in force: at once when it begins to
/// listen, and each time they change. The texts of the lists a person added
/// that are on (081), and the person's own rules.
pub(crate) type RulesSink = Rc<dyn Fn(&[String], &str)>;

/// Who makes of the rules (the lists' texts, and a person's own) the list an
/// engine reads (076), as the contract carries it: in parts (081), each a
/// list by itself, in the order they are handed over. One part with no name
/// and no text when the rules have nothing such a list can say.
pub(crate) type RuleListMaker = Rc<dyn Fn(&[String], &str) -> Vec<GuardRuleList>>;

/// The wait for a shell to answer about the list it was handed, every part
/// of it.
pub(crate) type Handing = std::pin::Pin<Box<dyn Future<Output = ()>>>;

/// Who counts, of a text of rules, the lines that are rules in force and the
/// lines that cannot be used (079): on an engine that asks about each
/// request, or, when asked so (the first `bool`), on one that reads the
/// rules as a list (076). The second `bool`: the text is a list a person
/// added (081), and not their own rules.
pub(crate) type RulesCounter = Rc<dyn Fn(&str, bool, bool) -> (u32, u32)>;

/// Who is told Guard's switches, and which web view is whose (067): at once
/// when it begins to listen, and each time either changes.
pub(crate) type SwitchesSink = Rc<dyn Fn(&GuardSwitches)>;

/// Who says how many requests Guard refused for the page a web view shows
/// (083): whoever answers the fast path, where they are counted.
pub(crate) type RefusedReader = Rc<dyn Fn(wt_core::WebViewId) -> u32>;

/// The setting everywhere's switch is kept in: "off", or nothing for on.
const EVERYWHERE: &str = "guard.everywhere";

/// The setting a Space's switch is kept in: "on", "off", or nothing said.
pub(crate) fn space_setting(space: SpaceId) -> String {
    format!("guard.space.{}", space.get())
}

/// Guard's switches as the store has kept them (067), for the Spaces there
/// are: everywhere's, each Space's, and each site's in each login set. A
/// store that cannot say has none, and Guard is then on everywhere.
pub(crate) fn kept_switches(store: &Store, spaces: impl Iterator<Item = SpaceId>) -> GuardSwitches {
    let said = |key: &str| store.setting(key).ok().flatten();
    let mut switches = GuardSwitches {
        off_everywhere: said(EVERYWHERE).as_deref() == Some("off"),
        ..GuardSwitches::default()
    };
    for space in spaces {
        match said(&space_setting(space)).as_deref() {
            Some("on") => switches.spaces.insert(space, true),
            Some("off") => switches.spaces.insert(space, false),
            _ => None,
        };
    }
    for (login_set, site, on) in store.site_guards().unwrap_or_default() {
        switches
            .sites
            .entry(login_set)
            .or_default()
            .insert(site, on);
    }
    switches
}

/// The rules the store has kept; none when it has none, or cannot say.
pub(crate) fn kept(store: &Store) -> Rc<str> {
    store
        .setting(SETTING)
        .ok()
        .flatten()
        .unwrap_or_default()
        .into()
}

impl App {
    /// A person's own rules, as they were set; and how many of their lines
    /// are rules in force on this shell's engine, and how many cannot be
    /// used (079), as whoever has the blocker's reading of them counts.
    /// With nobody to count, nothing is said of either.
    pub(crate) fn query_guard_rules(&self) -> response::Kind {
        let text = Rc::clone(&self.guard_rules.borrow());
        // (Nothing is borrowed while the counter's code runs.)
        let counter = self.rules_counter.borrow().clone();
        let (in_force, unused) =
            counter.map_or((0, 0), |count| count(&text, self.rule_lists, false));
        response::Kind::GuardRules(GuardRules {
            text: text.to_string(),
            in_force,
            unused,
        })
    }

    /// Has `counter` count a text of rules, each time the rules are asked
    /// for (079).
    pub(crate) fn on_guard_rules_counted(&self, counter: RulesCounter) {
        *self.rules_counter.borrow_mut() = Some(counter);
    }

    /// Has `reader` say how many requests were refused for a web view's
    /// page (083).
    pub(crate) fn on_guard_refused(&self, reader: RefusedReader) {
        *self.refused_reader.borrow_mut() = Some(reader);
    }

    /// What Guard refused for the page a tab shows (083): how many requests,
    /// where that is known. It is known for a tab that shows a page in a web
    /// view, while Guard is on for the page; and where there is somebody who
    /// counted. A tab there is none of has nothing known of it.
    ///
    /// What is counted is what the fast path was asked about and refused.
    /// An engine that asks about each request has every one counted. One
    /// that holds a list of the rules by itself (076) is told by nobody what
    /// it refused: its shell asks about the things it heard were not
    /// fetched, which are some kinds and not others, and the count there is
    /// of those (the owner's choice of 2026-11-30: the number is said as it
    /// is, on every system).
    pub(crate) fn query_guard_refused(&self, query: &QueryGuardRefused) -> response::Kind {
        let counted = self
            .state
            .borrow()
            .web_view_under_guard(TabId(query.tab_id));
        // (Nothing is borrowed while the reader's code runs.)
        let reader = self.refused_reader.borrow().clone();
        response::Kind::GuardRefused(match (counted, reader) {
            (Some(web_view), Some(read)) => GuardRefused {
                known: true,
                count: read(web_view),
            },
            _ => GuardRefused::default(),
        })
    }

    /// Sets a person's own rules: the whole text, in place of what there
    /// was. Kept for the next start, and in force when this returns: whoever
    /// holds the blocker has been told, and a shell whose engine reads the
    /// rules as a list has been sent it (076). Refused over the limit, with
    /// what there was unchanged. The wait is for that shell to say the list
    /// is in the old one's place.
    pub(crate) fn set_guard_rules(&self, set: &SetGuardRules) -> AppFuture {
        if set.text.len() > MOST_RULES {
            return refuse(AppError::new("guard.rules_too_long").field("text"));
        }
        // A store that refuses keeps nothing: the rules hold for this run
        // all the same, and the ones before come back at the next.
        let _ = self.store.borrow_mut().set_setting(SETTING, &set.text);
        *self.guard_rules.borrow_mut() = set.text.as_str().into();
        self.tell_guard_rules();
        let handing = self.hand_over_rule_list(false);
        Box::pin(async move {
            // The rules are set whatever the shell's engine makes of the
            // list: one it will not take is no list, and Guard off there.
            if let Some(handing) = handing {
                handing.await;
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// Has `maker` make the list of the rules that a shell's engine reads
    /// (076), each time one is to be handed over.
    pub(crate) fn on_guard_rule_list(&self, maker: RuleListMaker) {
        *self.rule_list_maker.borrow_mut() = Some(maker);
    }

    /// Hands a shell whose engine reads Guard's rules as a list (076) the
    /// list of the rules in force, every part of it (081), one after
    /// another: all sent before this returns, and what is returned is the
    /// wait for the shell's answers. `None` when the shell has no such
    /// engine, or nobody makes such a list; and at a start with no rule such
    /// a list can say, where there is nothing to hand over and nothing to
    /// take away.
    pub(crate) fn hand_over_rule_list(&self, at_start: bool) -> Option<Handing> {
        if !self.rule_lists {
            return None;
        }
        // (Neither is borrowed while the maker's code runs.)
        let maker = self.rule_list_maker.borrow().clone()?;
        let rules = Rc::clone(&self.guard_rules.borrow());
        let lists = self.list_texts_in_force();
        let parts = maker(&lists, &rules);
        if parts.is_empty() || (at_start && parts.iter().all(|part| part.rules.is_empty())) {
            return None;
        }
        let asked: Vec<HostFuture> = parts
            .into_iter()
            .map(|part| self.host.request(host_request::Kind::GuardRuleList(part)))
            .collect();
        Some(Box::pin(async move {
            // The list is set whatever the shell's engine makes of it: one
            // it will not take is no list, and Guard off there.
            for answer in asked {
                let _ = answer.await;
            }
        }))
    }

    /// Has `sink` told the rules that are in force: now, and each time they
    /// change, before the request that changed them is answered.
    pub(crate) fn on_guard_rules(&self, sink: RulesSink) {
        *self.guard_sink.borrow_mut() = Some(sink);
        self.tell_guard_rules();
    }

    /// Sets one of Guard's three switches (067). Kept; in force when this
    /// returns, whoever answers the fast path having been told; and, for a
    /// site's switch that changed what Guard is for the tab's page, the tab
    /// reloaded.
    pub(crate) fn set_guard(&self, set: &SetGuard) -> AppFuture {
        let says = match GuardSwitch::try_from(set.switch) {
            Ok(GuardSwitch::On) => Some(true),
            Ok(GuardSwitch::Off) => Some(false),
            Ok(GuardSwitch::Unspecified) => None,
            Err(_) => return refuse(AppError::new("guard.switch").field("switch")),
        };
        let mut reload = None;
        match set.of {
            None => return refuse(AppError::new("guard.where").field("of")),
            Some(set_guard::Of::Everywhere(_)) => {
                // Everywhere is on or off: there is no level above it.
                let Some(on) = says else {
                    return refuse(AppError::new("guard.switch").field("switch"));
                };
                // A store that refuses keeps nothing: the switch holds for
                // this run all the same.
                let _ = self
                    .store
                    .borrow_mut()
                    .set_setting(EVERYWHERE, if on { "on" } else { "off" });
                self.state.borrow_mut().set_guard_everywhere(on);
            }
            Some(set_guard::Of::SpaceId(space)) => {
                let space = SpaceId(space);
                if !self.state.borrow_mut().set_guard_space(space, says) {
                    return refuse(AppError::new("space.unknown").field("space_id"));
                }
                let kept = match says {
                    Some(true) => "on",
                    Some(false) => "off",
                    None => "",
                };
                let _ = self
                    .store
                    .borrow_mut()
                    .set_setting(&space_setting(space), kept);
            }
            Some(set_guard::Of::TabId(tab)) => {
                let tab = TabId(tab);
                let (login_set, site, web_view) = match self.state.borrow().guard_site_of(tab) {
                    Ok(found) => found,
                    Err(false) => return refuse(AppError::new("tab.unknown").field("tab_id")),
                    Err(true) => return refuse(AppError::new("guard.no_site").field("tab_id")),
                };
                let before = self.state.borrow().guard_for(tab);
                self.keep_site_guard(login_set, &site, says);
                self.state
                    .borrow_mut()
                    .set_guard_site(login_set, &site, says);
                // The page the person is looking at, under their choice: when
                // the choice changed what Guard is for it.
                if self.state.borrow().guard_for(tab).map(|(on, _)| on) != before.map(|(on, _)| on)
                {
                    reload = web_view;
                }
            }
        }
        // Whoever answers the fast path knows before anything is reloaded.
        self.tell_guard_switches();
        let Some(web_view) = reload else {
            return Box::pin(std::future::ready(Ok(response::Kind::Ack(Ack {}))));
        };
        let reloading = self
            .host
            .request(host_request::Kind::WebViewCommand(WebViewCommand {
                web_view_id: web_view.get(),
                command: NavigationCommand::Reload as i32,
            }));
        Box::pin(async move {
            // The switch is set whatever becomes of the reload.
            let _ = reloading.await;
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// Keeps a site's switch with its logins: in the store of an ordinary
    /// login set, and in memory for a private window's (037).
    fn keep_site_guard(&self, login_set: LoginSetId, site: &str, says: Option<bool>) {
        let _ = self
            .store_of(login_set)
            .borrow_mut()
            .set_site_guard(login_set, site, says);
    }

    /// Has `sink` told Guard's switches and which web view is whose: now,
    /// and each time either changes.
    pub(crate) fn on_guard_switches(&self, sink: SwitchesSink) {
        *self.guard_switches_sink.borrow_mut() = Some(sink);
        *self.guard_switches_told.borrow_mut() = None;
        self.tell_guard_switches();
    }

    /// Tells whoever answers the fast path Guard's switches and which web
    /// view is whose, when either is not what it was last told. Called when
    /// a switch is set; before a new web view is asked of the shell, so that
    /// its first request is under the right switches; and whenever the
    /// windows are told of a change.
    pub(crate) fn tell_guard_switches(&self) {
        let Some(sink) = self.guard_switches_sink.borrow().clone() else {
            return;
        };
        let now = self.state.borrow().guard_switches();
        if self.guard_switches_told.borrow().as_ref() == Some(&now) {
            return;
        }
        sink(&now);
        *self.guard_switches_told.borrow_mut() = Some(now);
    }

    pub(crate) fn tell_guard_rules(&self) {
        // (Neither is borrowed while the other's code runs.)
        let sink = self.guard_sink.borrow().clone();
        let rules = Rc::clone(&self.guard_rules.borrow());
        if let Some(sink) = sink {
            let lists = self.list_texts_in_force();
            sink(&lists, &rules);
        }
    }
}
