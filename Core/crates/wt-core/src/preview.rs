//! Whether a navigation of a page goes to a Preview, or back out of one
//! (100). The logic behind the fast path's `wt_nav_preview`: it is asked on
//! an engine's own thread, for each navigation of the whole page that the
//! core has allowed, by a shell that draws a Preview.

use crate::Address;

/// What a web view is to a Preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewRole {
    /// A Site's page (039; a Favourite is a Site, 042): a link a person
    /// presses in it that leads to another site opens in a Preview.
    Site,
    /// A Preview's page, opened from a link pressed in a page of `site`, by
    /// `scheme`: a navigation of it back to that site goes back to the Site.
    Preview { scheme: String, site: String },
}

/// What becomes of a navigation, for a Preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewVerdict {
    /// Nothing: the web view loads it.
    None,
    /// A link pressed in a Site's page that leads to another site: refused
    /// in the web view, it opens in a Preview over the Site.
    Open,
    /// A Preview's page going back to the site its link was pressed in:
    /// refused there, the Site loads it, and the Preview closes.
    Back,
}

/// A navigation as the fast path is told of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Navigation<'a> {
    /// Where it goes.
    pub url: &'a str,
    /// The address of the page the web view shows, as the engine has it.
    pub page_url: &'a str,
    /// It takes the whole page somewhere, and not a frame.
    pub main_frame: bool,
    /// A person did it: a press, a key.
    pub user_gesture: bool,
    /// The engine says a link was pressed, and not a form sent or a script
    /// run (Android's WebView does not tell them apart, and says so of any
    /// navigation a press set off).
    pub link: bool,
}

/// Decides a navigation, for a web view that is `role` to a Preview, or none.
///
/// - In a Site's page, a link a person pressed, for the whole page, that
///   leads to another site than the page's (as a link is held against the
///   document that has it, 073: another site, or the same by another
///   scheme), opens a Preview.
/// - In a Preview's page, any navigation of the whole page to the site its
///   link was pressed in, by the same scheme, goes back to the Site: a
///   sign-in that comes back, a link back, an address a server sends a load
///   on to.
/// - Anything else, and anything that is not an address of the web's, is
///   loaded as it is.
#[must_use]
pub fn preview_verdict(role: Option<&PreviewRole>, navigation: &Navigation<'_>) -> PreviewVerdict {
    if !navigation.main_frame {
        return PreviewVerdict::None;
    }
    let Some(role) = role else {
        return PreviewVerdict::None;
    };
    let Some(to) = Address::web(navigation.url) else {
        return PreviewVerdict::None;
    };
    match role {
        PreviewRole::Site => {
            if !(navigation.user_gesture && navigation.link) {
                return PreviewVerdict::None;
            }
            let Some(page) = Address::web(navigation.page_url) else {
                return PreviewVerdict::None;
            };
            if leads_elsewhere(&page, &to) {
                PreviewVerdict::Open
            } else {
                PreviewVerdict::None
            }
        }
        PreviewRole::Preview { scheme, site } => {
            if to.site() == Some(site.as_str()) && to.scheme() == scheme {
                PreviewVerdict::Back
            } else {
                PreviewVerdict::None
            }
        }
    }
}

/// Whether an address leads to another site than a page's, as a link is held
/// against the document that has it (073): another site, or the same site by
/// another scheme.
#[must_use]
pub fn leads_elsewhere(page: &Address, to: &Address) -> bool {
    !(page.site() == to.site() && page.scheme() == to.scheme())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a test fails the way its assertions do")]
mod tests {
    use super::*;

    const MAIL: &str = "https://mail.example.com/inbox";

    fn pressed<'a>(url: &'a str, page_url: &'a str) -> Navigation<'a> {
        Navigation {
            url,
            page_url,
            main_frame: true,
            user_gesture: true,
            link: true,
        }
    }

    fn preview_of(site: &str) -> PreviewRole {
        PreviewRole::Preview {
            scheme: "https".to_owned(),
            site: site.to_owned(),
        }
    }

    #[test]
    fn a_link_pressed_in_a_sites_page_to_another_site_opens_a_preview() {
        let site = Some(&PreviewRole::Site);
        for elsewhere in [
            "https://shop.example.org/order/1",
            // The same site by another scheme is another, as 073 holds it.
            "http://mail.example.com/inbox",
            // A name of this device, and an address by its number, are each
            // a site of their own.
            "http://localhost:8080/",
            "http://127.0.0.1:8080/",
        ] {
            assert_eq!(
                preview_verdict(site, &pressed(elsewhere, MAIL)),
                PreviewVerdict::Open,
                "{elsewhere}"
            );
        }
        // Within the site, whatever the host: the Site at work.
        for within in [
            "https://mail.example.com/message/7",
            "https://calendar.example.com/",
            "https://example.com/",
        ] {
            assert_eq!(
                preview_verdict(site, &pressed(within, MAIL)),
                PreviewVerdict::None,
                "{within}"
            );
        }
    }

    #[test]
    fn only_a_link_a_person_pressed_for_the_whole_page_opens_one() {
        let site = Some(&PreviewRole::Site);
        let to = "https://shop.example.org/";
        let base = pressed(to, MAIL);
        for (navigation, what) in [
            (
                Navigation {
                    main_frame: false,
                    ..base
                },
                "a frame's",
            ),
            (
                Navigation {
                    user_gesture: false,
                    ..base
                },
                "with no press",
            ),
            (
                Navigation {
                    link: false,
                    ..base
                },
                "a form, or a script",
            ),
        ] {
            assert_eq!(
                preview_verdict(site, &navigation),
                PreviewVerdict::None,
                "{what}"
            );
        }
    }

    #[test]
    fn a_web_view_that_is_neither_a_sites_nor_a_previews_has_none() {
        assert_eq!(
            preview_verdict(None, &pressed("https://shop.example.org/", MAIL)),
            PreviewVerdict::None
        );
    }

    #[test]
    fn what_is_not_an_address_of_the_webs_is_loaded_as_it_is() {
        let site = Some(&PreviewRole::Site);
        for (url, page) in [
            ("javascript:alert(1)", MAIL),
            ("about:blank", MAIL),
            ("mailto:someone@example.org", MAIL),
            ("not an address", MAIL),
            // A page of no address of the web's has no site to leave.
            ("https://shop.example.org/", "about:blank"),
            ("https://shop.example.org/", ""),
        ] {
            assert_eq!(
                preview_verdict(site, &pressed(url, page)),
                PreviewVerdict::None,
                "{url} from {page}"
            );
        }
    }

    #[test]
    fn a_previews_page_going_to_the_site_its_link_was_pressed_in_goes_back() {
        let preview = preview_of("example.com");
        let role = Some(&preview);
        // By any means: a link, a script, an address a server sends it on to.
        for back in ["https://mail.example.com/signed-in", "https://example.com/"] {
            for navigation in [
                pressed(back, "https://accounts.example.net/"),
                Navigation {
                    user_gesture: false,
                    link: false,
                    ..pressed(back, "https://accounts.example.net/")
                },
            ] {
                assert_eq!(
                    preview_verdict(role, &navigation),
                    PreviewVerdict::Back,
                    "{back}"
                );
            }
        }
        // Another site, the same site in the clear, and a frame's: it stays.
        for (url, main_frame) in [
            ("https://shop.example.org/", true),
            ("http://mail.example.com/", true),
            ("https://mail.example.com/", false),
        ] {
            let navigation = Navigation {
                main_frame,
                ..pressed(url, "https://accounts.example.net/")
            };
            assert_eq!(
                preview_verdict(role, &navigation),
                PreviewVerdict::None,
                "{url}"
            );
        }
    }

    #[test]
    fn a_link_leads_elsewhere_by_its_site_and_its_scheme() {
        let page = Address::web("https://mail.example.com/").unwrap();
        let at = |text: &str| Address::web(text).unwrap();
        assert!(!leads_elsewhere(&page, &at("https://www.example.com/")));
        assert!(leads_elsewhere(&page, &at("http://www.example.com/")));
        assert!(leads_elsewhere(&page, &at("https://example.org/")));
    }
}
