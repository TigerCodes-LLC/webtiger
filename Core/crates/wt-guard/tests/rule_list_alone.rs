//! The list for WebKit (076), made in a process that has made nothing else
//! of Guard's: its own test, in its own process.
//!
//! The blocker library must be told whose answer to ask for about sites
//! before it reads a rule (`$to=` is weighed by it), and stops the thread if
//! it was not. Making a blocker tells it; so must making a list, which a
//! shell with WebKit does without ever making a blocker.

use wt_guard::RuleList;

#[test]
fn a_list_is_made_of_rules_that_name_where_a_request_goes_before_any_blocker_is() {
    let made = RuleList::of_rules([
        "||x.example.com^$to=y.example.com\n/ads/*$to=com\n||ads.example.net^",
    ]);
    // WebKit's form has no word for where a request goes: the two are left
    // out, and the rule beside them is the list.
    assert_eq!((made.kept, made.left_out), (1, 2));
    assert!(made.rules.contains("ads\\\\.example\\\\.net"));
    assert!(!made.rules.contains("x\\\\.example"));
}
