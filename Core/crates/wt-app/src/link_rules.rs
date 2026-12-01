//! Link rules (087): an address that comes from another app is held
//! against the rules a person made, in the order they were added, and the
//! first that means it names the Space it opens in.
//!
//! What a rule may look for and whether an address is one it means are
//! `wt-core`'s; the store keeps the rules. Here they are asked for, added
//! and taken away, and an address is sent by them.
//!
//! The rules are read from the store each time they are wanted: there are
//! at most two hundred, and an address comes from outside when a person
//! presses a link in another app.

use wt_core::{
    Address, LinkRuleHow, MOST_LINK_RULES, SpaceId, link_rule_matches, link_rule_pattern,
};
use wt_proto::v1::{
    Ack, AddLinkRule, LinkRule, LinkRuleAdded, LinkRuleHow as SaidHow, LinkRules, RemoveLinkRule,
    response,
};

use crate::app::App;
use crate::error::AppError;

impl App {
    /// The rules, in the order they are tried (087 §4).
    pub(crate) fn query_link_rules(&self) -> Result<response::Kind, AppError> {
        let rules = self
            .store
            .borrow()
            .link_rules()?
            .into_iter()
            .map(|rule| LinkRule {
                id: u64::try_from(rule.id).unwrap_or_default(),
                pattern: rule.pattern,
                how: if rule.is {
                    SaidHow::Is
                } else {
                    SaidHow::Contains
                }
                .into(),
                space_id: rule.space.get(),
            })
            .collect();
        Ok(response::Kind::LinkRules(LinkRules { rules }))
    }

    /// Adds a rule, after the ones there are (087 §3.5).
    pub(crate) fn add_link_rule(&self, add: &AddLinkRule) -> Result<response::Kind, AppError> {
        let pattern =
            link_rule_pattern(&add.pattern).map_err(|code| AppError::new(code).field("pattern"))?;
        let is = match SaidHow::try_from(add.how) {
            Ok(SaidHow::Contains) => false,
            Ok(SaidHow::Is) => true,
            Ok(SaidHow::Unspecified) | Err(_) => {
                return Err(AppError::new("link_rule.how").field("how"));
            }
        };
        let space = SpaceId(add.space_id);
        if !self
            .state
            .borrow()
            .spaces()
            .iter()
            .any(|there| there.id == space)
        {
            return Err(AppError::new("space.unknown").field("space_id"));
        }
        let mut store = self.store.borrow_mut();
        let rules = store.link_rules()?;
        // The same rule is not there twice, however many there are.
        if rules
            .iter()
            .any(|rule| rule.pattern == pattern && rule.is == is && rule.space == space)
        {
            return Err(AppError::new("link_rule.exists"));
        }
        if rules.len() >= MOST_LINK_RULES {
            return Err(AppError::new("link_rule.too_many"));
        }
        let id = store
            .add_link_rule(&pattern, is, space)?
            .ok_or_else(|| AppError::new("link_rule.exists"))?;
        Ok(response::Kind::LinkRuleAdded(LinkRuleAdded {
            id: u64::try_from(id).unwrap_or_default(),
        }))
    }

    /// Takes a rule away (087 §4).
    pub(crate) fn remove_link_rule(
        &self,
        remove: &RemoveLinkRule,
    ) -> Result<response::Kind, AppError> {
        let unknown = || AppError::new("link_rule.unknown").field("id");
        let id = i64::try_from(remove.id).map_err(|_| unknown())?;
        if self.store.borrow_mut().remove_link_rule(id)? {
            Ok(response::Kind::Ack(Ack {}))
        } else {
            Err(unknown())
        }
    }

    /// The Space a rule sends an address from another app to (087 §3.3):
    /// that of the first rule, in their order, that means it. `None` when
    /// none does; and when the rules cannot be read, for the address is
    /// then opened where it would be with no rules.
    pub(crate) fn space_by_link_rule(&self, address: &Address) -> Option<SpaceId> {
        let rules = self.store.borrow().link_rules().ok()?;
        rules
            .iter()
            .find(|rule| {
                let how = if rule.is {
                    LinkRuleHow::Is
                } else {
                    LinkRuleHow::Contains
                };
                link_rule_matches(how, &rule.pattern, address)
            })
            .map(|rule| rule.space)
    }
}
