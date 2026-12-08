//! What every other crate of the core stands on: ids, addresses, the
//! navigation policy and clocks. No I/O, no async, no platform code.

pub mod address;
pub mod clock;
pub mod download;
pub mod guard;
pub mod id;
mod link_rule;
pub mod policy;
pub mod preview;
mod search;
mod space;
pub mod uuid;
pub mod words;
pub mod zoom;

pub use address::{
    Address, AddressError, Input, Security, classify, registrable_domain_of, search_address,
};
pub use clock::{Clock, ManualClock, SystemClock, Timestamp};
pub use download::{download_file_name, page_file_name};
pub use guard::{GuardSwitches, SaidBy, SwitchesSay};
pub use id::{GroupId, IdMint, LoginSetId, SpaceId, SubscriptionId, TabId, WebViewId, WindowId};
pub use link_rule::{
    LONGEST_LINK_RULE, LinkRuleHow, MOST_LINK_RULES, link_rule_matches, link_rule_pattern,
};
pub use policy::{NavigationAction, check_navigation, opens_outside};
pub use preview::{Navigation, PreviewRole, PreviewVerdict, leads_elsewhere, preview_verdict};
pub use search::{
    DEFAULT_SEARCH_ENGINE, SEARCH_ENGINES, SEARCHED_LENGTH, SearchEngine, search_engine,
    searched_words,
};
pub use space::{
    MOST_SPACES, SPACE_COLOURS, SPACE_ICONS, SPACE_NAME_LENGTH, nearest_space_colour,
    next_space_colour, space_colour, space_icon, space_name,
};
pub use uuid::Uuid;
pub use zoom::{ACTUAL_SIZE, ZOOM_LEVELS, zoom_in, zoom_out};
