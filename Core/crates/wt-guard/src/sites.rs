//! Whose site a host is of, for the blocker.
//!
//! The blocker library reads some rules by it: a rule that names where a
//! request goes (`$to=`) is weighed by whether what it names is somebody's
//! site or a suffix everybody's is under. The library is built without a
//! list of suffixes of its own (the app has one answer to "is this the same
//! site", and it is `wt-core`'s), and must be told whose answer to ask for
//! before it reads a rule: untold, it stops the thread that asked.

use std::net::IpAddr;
use std::sync::Once;

use adblock::url_parser::{ResolvesDomain, set_domain_resolver};
use wt_core::{Address, registrable_domain_of};

/// `wt-core`'s answer, in the library's words.
struct Sites;

impl ResolvesDomain for Sites {
    /// Where in a host what someone registered begins and ends; the whole
    /// host where nothing is registered.
    fn get_host_domain(&self, host: &str) -> (usize, usize) {
        let name = host.trim_end_matches('.');
        match registrable_domain_of(name) {
            Some(registered) => (name.len().saturating_sub(registered.len()), name.len()),
            None => (0, host.len()),
        }
    }

    /// Whether a name is a suffix alone (`com`, `co.uk`) or of one label:
    /// nobody's own site. An IP address is somebody's.
    fn is_public_suffix(&self, domain: &str) -> bool {
        // (By an address at it: in its ASCII form, whatever it was written in.)
        let Ok(at) = Address::parse(&format!("https://{domain}/")) else {
            return !domain.contains('.');
        };
        let Some(host) = at.host() else {
            return false;
        };
        let is_address = host.trim_matches(['[', ']']).parse::<IpAddr>().is_ok();
        !is_address && at.registrable_domain().is_none()
    }
}

/// Tells the library whose answer to ask for: once, before anything of it
/// reads a rule. Every way into the library from this crate begins here.
pub(crate) fn tell_the_blocker() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // (Told already is told: nothing else in the core tells it.)
        let _ = set_domain_resolver(Box::new(Sites));
    });
}
