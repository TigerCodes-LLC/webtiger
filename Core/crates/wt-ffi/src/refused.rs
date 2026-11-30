//! How many requests Guard refused for the page each web view shows (083).
//!
//! Counted on the fast path, from whatever thread an engine asks on, and
//! read by the core's own thread when a panel asks. A fixed table of
//! atomics, and not a map behind a lock: the fast path never waits for
//! another thread to let go of anything.
//!
//! A web view has a place in the table from the first thing counted of it
//! until the core says it has gone. More web views at once than the table
//! has places are not counted for: nothing is said to be known of them
//! that is not.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// How many web views are counted for at once: far more than are alive at
/// once (a tab out of sight sleeps, and gives its web view up).
const PLACES: usize = 256;

/// One web view's count. `web_view` is 0 while the place is nobody's.
struct Place {
    web_view: AtomicU64,
    count: AtomicU32,
}

/// The counts, by web view.
pub(crate) struct Refused {
    places: [Place; PLACES],
}

impl Refused {
    pub(crate) fn new() -> Refused {
        Refused {
            places: std::array::from_fn(|_| Place {
                web_view: AtomicU64::new(0),
                count: AtomicU32::new(0),
            }),
        }
    }

    /// A page begins in a web view: its count is nought, whatever it was.
    pub(crate) fn begin(&self, web_view: u64) {
        if let Some(place) = self.place_of(web_view) {
            place.count.store(0, Ordering::Release);
        }
    }

    /// A request of a web view's page was refused.
    pub(crate) fn add(&self, web_view: u64) {
        if let Some(place) = self.place_of(web_view) {
            // (Four thousand million refusals in one page are not counted
            // right: there is no such page.)
            place.count.fetch_add(1, Ordering::AcqRel);
        }
    }

    /// How many requests were refused for the page a web view shows: none
    /// for one nothing was counted of.
    pub(crate) fn of(&self, web_view: u64) -> u32 {
        self.places
            .iter()
            .find(|place| web_view != 0 && place.web_view.load(Ordering::Acquire) == web_view)
            .map_or(0, |place| place.count.load(Ordering::Acquire))
    }

    /// Lets go of the places of the web views that have gone: those `live`
    /// does not say are there. The core's own thread says so, each time the
    /// web views there are change.
    pub(crate) fn keep_only(&self, live: impl Fn(u64) -> bool) {
        for place in &self.places {
            let held = place.web_view.load(Ordering::Acquire);
            if held != 0 && !live(held) {
                // (Only if it is still that web view's: a place taken again
                // in this moment is the new one's.)
                let _ =
                    place
                        .web_view
                        .compare_exchange(held, 0, Ordering::AcqRel, Ordering::Acquire);
            }
        }
    }

    /// A web view's place: the one it has, or the first that is nobody's,
    /// which is its own from now, with nothing counted. None with every
    /// place taken. (No web view, 0, has a place that is nobody's: what is
    /// counted there is nobody's, and is nought again when the place is
    /// taken.)
    fn place_of(&self, web_view: u64) -> Option<&Place> {
        if let Some(held) = self
            .places
            .iter()
            .find(|place| place.web_view.load(Ordering::Acquire) == web_view)
        {
            return Some(held);
        }
        self.places.iter().find(|place| {
            match place
                .web_view
                .compare_exchange(0, web_view, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => {
                    place.count.store(0, Ordering::Release);
                    true
                }
                // (Another thread took it for the same web view just now.)
                Err(held) => held == web_view,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{PLACES, Refused};

    #[test]
    fn a_page_begins_at_nought_and_each_refusal_is_one_more_for_its_web_view_alone() {
        let refused = Refused::new();
        assert_eq!(refused.of(7), 0, "nothing was counted of it");
        refused.add(7);
        refused.add(7);
        refused.add(9);
        assert_eq!((refused.of(7), refused.of(9), refused.of(8)), (2, 1, 0));
        // Another page in the web view: counted from nought, and the other
        // web view's count is as it was.
        refused.begin(7);
        assert_eq!((refused.of(7), refused.of(9)), (0, 1));
        refused.add(7);
        assert_eq!(refused.of(7), 1);
        // No web view is nobody's: nothing is counted of it.
        refused.begin(0);
        refused.add(0);
        assert_eq!(refused.of(0), 0);
    }

    #[test]
    fn a_web_view_that_has_gone_gives_its_place_up_and_one_past_the_last_place_is_not_counted_for()
    {
        let refused = Refused::new();
        let places = u64::try_from(PLACES).unwrap_or(0);
        for web_view in 1..=places {
            refused.add(web_view);
        }
        // Every place is taken: one more web view has nothing counted.
        refused.add(places + 1);
        refused.begin(places + 1);
        assert_eq!(refused.of(places + 1), 0);
        assert_eq!((refused.of(1), refused.of(places)), (1, 1));
        // The even ones go: their counts with them, and their places are
        // there for others, counted from nought.
        refused.keep_only(|web_view| web_view % 2 == 1);
        assert_eq!((refused.of(2), refused.of(3)), (0, 1));
        // One that stays keeps its own place, though places before it are
        // nobody's now: what is counted of it next is added to what was.
        refused.add(3);
        assert_eq!(refused.of(3), 2);
        refused.begin(3);
        refused.add(3);
        refused.add(places + 1);
        refused.add(2);
        assert_eq!(
            (refused.of(places + 1), refused.of(2), refused.of(3)),
            (1, 1, 1)
        );
    }

    #[test]
    fn refusals_counted_from_many_threads_at_once_are_all_counted() {
        let refused = Arc::new(Refused::new());
        refused.begin(5);
        let threads: Vec<_> = (0..8)
            .map(|thread| {
                let refused = Arc::clone(&refused);
                std::thread::spawn(move || {
                    for _ in 0..5_000 {
                        refused.add(5);
                        refused.add(100 + thread);
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap_or_default();
        }
        assert_eq!(refused.of(5), 40_000);
        for thread in 0..8 {
            assert_eq!(refused.of(100 + thread), 5_000);
        }
    }
}
