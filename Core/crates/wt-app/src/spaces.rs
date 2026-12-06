//! Several Spaces (024): listing them, making and naming one, the Space a
//! window shows, and the session, which is each kept window's tabs of each
//! Space (009, 096).

use std::collections::BTreeMap;

use wt_core::{
    MOST_SPACES, SPACE_COLOURS, SPACE_ICONS, SpaceId, TabId, WindowId, next_space_colour,
    space_colour, space_icon, space_name,
};
use wt_proto::v1::{
    Ack, ColourSpace, CreateSpace, IconSpace, MoveSpace, MoveTabToSpace, MoveTabToWindow,
    OpenWindow, RenameSpace, RowPart, RowStep, SpaceCreated, SpaceSummary, SpacesPage, SwitchSpace,
    WebViewDestroy, WindowOpened, host_request, move_tab_to_window, response,
};
use wt_store::{Logins, SavedGroup, SavedTab, Space, Store};

use crate::app::{App, AppFuture, refuse};
use crate::error::AppError;
use crate::model::{KeptWindow, MoveTo};

/// The session as the store has it: written again only where it differs.
/// Each by a kept window's key (096).
#[derive(Debug, Default)]
pub(crate) struct Written {
    shown: BTreeMap<u32, SpaceId>,
    rows: BTreeMap<(u32, SpaceId), Vec<SavedTab>>,
    /// Each Space's Groups (041).
    groups: BTreeMap<(u32, SpaceId), Vec<SavedGroup>>,
}

/// What the store has of the Spaces as the app starts.
pub(crate) struct Kept {
    /// The Spaces, in their order.
    pub(crate) spaces: Vec<Space>,
    /// The one a window opens with: the one the first kept window showed
    /// when the app last ran, or the first.
    pub(crate) start: Space,
    /// What is kept of each window (096), in order, where anything is kept
    /// at all.
    pub(crate) windows: Option<Vec<KeptWindow>>,
    pub(crate) written: Written,
}

/// Reads what the store has of the Spaces. `own` is the app's own Space,
/// which is all there is when the list cannot be read; `session` is whether
/// tabs are kept between runs.
pub(crate) fn kept(store: &Store, own: Space, session: bool) -> Kept {
    let spaces = store
        .spaces()
        .ok()
        .filter(|spaces| !spaces.is_empty())
        .unwrap_or_else(|| vec![own.clone()]);
    // A session that cannot be read is no session: the window opens empty,
    // and what it then holds is what is kept. Each kept window has its tabs
    // of each Space, and its Groups (041), read with them.
    let windows: Vec<KeptWindow> = if session {
        store
            .kept_windows()
            .unwrap_or_default()
            .into_iter()
            .map(|kept| KeptWindow {
                key: kept.key,
                window: None,
                shown: kept.shown,
                rows: spaces
                    .iter()
                    .map(|space| {
                        (
                            space.id,
                            store.saved_tabs(kept.key, space.id).unwrap_or_default(),
                        )
                    })
                    .collect(),
                groups: spaces
                    .iter()
                    .map(|space| {
                        (
                            space.id,
                            store.saved_groups(kept.key, space.id).unwrap_or_default(),
                        )
                    })
                    .collect(),
            })
            .collect()
    } else {
        Vec::new()
    };
    let start = windows
        .first()
        .and_then(|first| first.shown)
        .and_then(|id| spaces.iter().find(|space| space.id == id))
        .or_else(|| spaces.first())
        .cloned()
        .unwrap_or(own);
    let mut written = Written::default();
    for kept in &windows {
        if let Some(shown) = kept.shown {
            written.shown.insert(kept.key, shown);
        }
        for (space, tabs) in &kept.rows {
            written.rows.insert((kept.key, *space), tabs.clone());
        }
        for (space, groups) in &kept.groups {
            written.groups.insert((kept.key, *space), groups.clone());
        }
    }
    Kept {
        spaces,
        start,
        windows: session.then_some(windows),
        written,
    }
}

impl App {
    /// Writes the session to the store where it is not what the store has
    /// (009, 096): of each kept window, each Space's tabs, and the Space it
    /// shows (024); and forgets the windows kept no longer. Called when the
    /// windows' snapshots are published, so that what is kept is what was
    /// last seen. A store that refuses keeps what it had: the next change
    /// tries again.
    pub fn persist(&self) {
        let Some(session) = self.state.borrow_mut().session() else {
            return;
        };
        let mut written = self.written.borrow_mut();
        let mut store = self.store.borrow_mut();
        for key in session.forgotten {
            if store.forget_window(key).is_ok() {
                written.shown.remove(&key);
                written.rows.retain(|(of, _), _| *of != key);
                written.groups.retain(|(of, _), _| *of != key);
                self.state.borrow_mut().window_forgotten(key);
            }
        }
        for window in session.windows {
            let key = window.key;
            if let Some(shown) = window.shown
                && written.shown.get(&key) != Some(&shown)
                && store.keep_window(key, shown).is_ok()
            {
                written.shown.insert(key, shown);
            }
            // The Groups before the tabs (041): a tab says which Group it is
            // in by the Group's place, and a place with no Group at it is
            // none.
            for (space, groups) in window.groups {
                if written.groups.get(&(key, space)) == Some(&groups) {
                    continue;
                }
                // A Space with no Groups that never had any has nothing to
                // write.
                if groups.is_empty() && !written.groups.contains_key(&(key, space)) {
                    continue;
                }
                if store.save_groups(key, space, &groups).is_ok() {
                    written.groups.insert((key, space), groups);
                }
            }
            for (space, tabs) in window.rows {
                if written.rows.get(&(key, space)) == Some(&tabs) {
                    continue;
                }
                // A Space a window never had tabs of has nothing to write.
                if tabs.is_empty() && !written.rows.contains_key(&(key, space)) {
                    continue;
                }
                if store.save_tabs(key, space, &tabs).is_ok() {
                    written.rows.insert((key, space), tabs);
                }
            }
        }
    }

    /// Puts away each Space that no window shows and of which nothing is
    /// alive (061): the model lets go of its row, and what the session
    /// keeps of it is what is left. Only where the store has that: a store
    /// that refused the last writing keeps the Space in the model, where
    /// the next writing has it still.
    pub(crate) fn put_away_idle_spaces(&self) {
        let idle = self.state.borrow().idle_spaces();
        for (window, space) in idle {
            let stored = {
                let state = self.state.borrow();
                let written = self.written.borrow();
                state
                    .kept_of(window, space)
                    .is_some_and(|(key, tabs, groups)| {
                        written.rows.get(&(key, space)).map(Vec::as_slice) == Some(tabs)
                            && written
                                .groups
                                .get(&(key, space))
                                .map_or(&[][..], Vec::as_slice)
                                == groups
                    })
            };
            if stored {
                self.state.borrow_mut().put_away(window, space);
            }
        }
    }

    /// The Spaces, in their order, and which of them share their logins.
    pub(crate) fn query_spaces(&self) -> response::Kind {
        let state = self.state.borrow();
        let spaces = state.spaces();
        let summaries = spaces
            .iter()
            .map(|space| {
                // The place of the first Space with these logins names them:
                // a number of this answer's, and nothing of the login set.
                let first = spaces
                    .iter()
                    .position(|other| other.login_set == space.login_set)
                    .unwrap_or(0);
                SpaceSummary {
                    space_id: space.id.get(),
                    name: space.name.clone(),
                    logins: u32::try_from(first + 1).unwrap_or(u32::MAX),
                    colour: space.colour.clone(),
                    tidy_after_seconds: state.tidy_time(space.id),
                    icon: space.icon.clone(),
                }
            })
            .collect();
        response::Kind::SpacesPage(SpacesPage {
            spaces: summaries,
            // The colours a Space can have (025), for a shell to offer.
            colours: SPACE_COLOURS
                .iter()
                .map(|colour| (*colour).to_owned())
                .collect(),
            // The times a Space's tidying can have (049).
            tidy_times: crate::tidying::TIDY_TIMES.to_vec(),
            // The icons a Space can have (050), for a shell to offer.
            icons: SPACE_ICONS.iter().map(|icon| (*icon).to_owned()).collect(),
        })
    }

    /// Makes a Space, after the others (024 §3). Refused, nothing is made.
    pub(crate) fn create_space(&self, create: &CreateSpace) -> Result<response::Kind, AppError> {
        let name = space_name(&create.name)
            .ok_or_else(|| AppError::new("space.name_empty").field("name"))?;
        // Its colour (025 §3): the one asked for, which has to be one there
        // is; or the first that no Space has.
        let colour = {
            let state = self.state.borrow();
            let spaces = state.spaces();
            if spaces.len() >= MOST_SPACES {
                return Err(AppError::new("space.too_many"));
            }
            if create.colour.is_empty() {
                next_space_colour(spaces.iter().map(|space| space.colour.as_str()))
            } else {
                space_colour(&create.colour)
                    .ok_or_else(|| AppError::new("space.colour_unknown").field("colour"))?
            }
        };
        // Its icon (050 §3): the one asked for, which has to be one there is;
        // or none. No icon is given that was not asked for.
        let icon = if create.icon.is_empty() {
            ""
        } else {
            space_icon(&create.icon)
                .ok_or_else(|| AppError::new("space.icon_unknown").field("icon"))?
        };
        let logins = if create.share_logins_with == 0 {
            // Logins of its own: a login set nobody has had.
            Logins::Own((self.new_login_set)().ok_or_else(|| AppError::new("space.random"))?)
        } else {
            Logins::Of(SpaceId(create.share_logins_with))
        };
        // The store says whether the Space to share with is there.
        let made = self
            .store
            .borrow_mut()
            .create_space(&name, logins, colour, icon, self.clock.now())?
            .ok_or_else(|| AppError::new("space.unknown").field("share_logins_with"))?;
        let space_id = made.id.get();
        self.state.borrow_mut().space_made(made);
        Ok(response::Kind::SpaceCreated(SpaceCreated { space_id }))
    }

    /// Names a Space, the app's own among them (024 §3).
    pub(crate) fn rename_space(&self, rename: &RenameSpace) -> Result<response::Kind, AppError> {
        let id = SpaceId(rename.space_id);
        let unknown = || AppError::new("space.unknown").field("space_id");
        if !self
            .state
            .borrow()
            .spaces()
            .iter()
            .any(|space| space.id == id)
        {
            return Err(unknown());
        }
        let name = space_name(&rename.name)
            .ok_or_else(|| AppError::new("space.name_empty").field("name"))?;
        if !self.store.borrow_mut().rename_space(id, &name)? {
            return Err(unknown());
        }
        self.state.borrow_mut().space_named(id, &name);
        Ok(response::Kind::Ack(Ack {}))
    }

    /// Moves a Space one place in the list (091 §3). Refused, nothing has
    /// moved; at an end of the list it stays, and that is done.
    pub(crate) fn move_space(&self, moved: &MoveSpace) -> Result<response::Kind, AppError> {
        let id = SpaceId(moved.space_id);
        let towards_start = match RowStep::try_from(moved.by) {
            Ok(RowStep::Back) => true,
            Ok(RowStep::Forward) => false,
            Ok(RowStep::Unspecified) | Err(_) => {
                return Err(AppError::new("move.nowhere").field("by"));
            }
        };
        // The store knows the Spaces there are: a private window's row is
        // none of them.
        if !self.store.borrow_mut().move_space(id, towards_start)? {
            return Err(AppError::new("space.unknown").field("space_id"));
        }
        self.state.borrow_mut().move_space(id, towards_start);
        Ok(response::Kind::Ack(Ack {}))
    }

    /// Gives a Space a colour, or none (025 §3).
    pub(crate) fn colour_space(&self, colour: &ColourSpace) -> Result<response::Kind, AppError> {
        let id = SpaceId(colour.space_id);
        let unknown = || AppError::new("space.unknown").field("space_id");
        if !self
            .state
            .borrow()
            .spaces()
            .iter()
            .any(|space| space.id == id)
        {
            return Err(unknown());
        }
        // No colour is none; any other has to be one there is.
        let colour = if colour.colour.is_empty() {
            ""
        } else {
            space_colour(&colour.colour)
                .ok_or_else(|| AppError::new("space.colour_unknown").field("colour"))?
        };
        if !self.store.borrow_mut().colour_space(id, colour)? {
            return Err(unknown());
        }
        self.state.borrow_mut().space_coloured(id, colour);
        Ok(response::Kind::Ack(Ack {}))
    }

    /// Gives a Space an icon, or none (050 §3).
    pub(crate) fn icon_space(&self, icon: &IconSpace) -> Result<response::Kind, AppError> {
        let id = SpaceId(icon.space_id);
        let unknown = || AppError::new("space.unknown").field("space_id");
        if !self
            .state
            .borrow()
            .spaces()
            .iter()
            .any(|space| space.id == id)
        {
            return Err(unknown());
        }
        // No icon is none; any other has to be one there is.
        let icon = if icon.icon.is_empty() {
            ""
        } else {
            space_icon(&icon.icon)
                .ok_or_else(|| AppError::new("space.icon_unknown").field("icon"))?
        };
        if !self.store.borrow_mut().icon_space(id, icon)? {
            return Err(unknown());
        }
        self.state.borrow_mut().space_iconed(id, icon);
        Ok(response::Kind::Ack(Ack {}))
    }

    /// Moves a tab to another Space (090 §3). Refused, nothing has changed.
    pub(crate) fn move_tab_to_space(&self, moved: &MoveTabToSpace) -> AppFuture {
        let done = self
            .state
            .borrow_mut()
            .move_tab_to_space(TabId(moved.tab_id), SpaceId(moved.space_id));
        let web_view = match done {
            Ok(web_view) => web_view,
            Err(code) => {
                let field = if code == "space.unknown" {
                    "space_id"
                } else {
                    "tab_id"
                };
                return refuse(AppError::new(code).field(field));
            }
        };
        // With other logins its page does not come: the web view is closed.
        let destroying = web_view.map(|web_view| {
            self.host
                .request(host_request::Kind::WebViewDestroy(WebViewDestroy {
                    web_view_id: web_view.get(),
                }))
        });
        // What waited in that page for the person has nobody to ask.
        self.drop_orphaned_downloads();
        // The tab that came forward in the row it left may be one that is
        // asleep (009).
        let waking = self.wake();
        Box::pin(async move {
            if let Some(destroyed) = destroying {
                let _ = destroyed.await;
            }
            for loading in waking {
                let _ = loading.await;
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }

    /// Moves a tab to another window (097). What it becomes there, what goes
    /// with it and what is left are the model's.
    pub(crate) fn move_tab_to_window(&self, moved: &MoveTabToWindow) -> AppFuture {
        let place = match moved.to {
            Some(move_tab_to_window::To::BeforeTabId(other)) => Some(MoveTo::Before(TabId(other))),
            Some(move_tab_to_window::To::EndOfGroupId(group)) => {
                Some(MoveTo::EndOfGroup(wt_core::GroupId(group)))
            }
            Some(move_tab_to_window::To::EndOf(part)) => match RowPart::try_from(part) {
                Ok(RowPart::Favourites) => Some(MoveTo::EndOfFavourites),
                Ok(RowPart::Sites) => Some(MoveTo::EndOfSites),
                Ok(RowPart::Tabs) => Some(MoveTo::EndOfTabs),
                Ok(RowPart::Unspecified) | Err(_) => None,
            },
            None => None,
        };
        let done = self.state.borrow_mut().move_tab_to_window(
            TabId(moved.tab_id),
            WindowId(moved.window_id),
            place,
        );
        let web_view = match done {
            Ok(web_view) => web_view,
            Err(code) => {
                let field = match code {
                    "window.unknown" => "window_id",
                    "move.other_row" => "before_tab_id",
                    "group.unknown" => "end_of_group_id",
                    _ => "tab_id",
                };
                return refuse(AppError::new(code).field(field));
            }
        };
        self.arrived(web_view, response::Kind::Ack(Ack {}))
    }

    /// Opens a window with a tab of another (097), and answers as a window
    /// opened is answered.
    pub(crate) fn open_window_with(&self, open: &OpenWindow) -> AppFuture {
        if open.private_window {
            return refuse(AppError::new("tab.private").field("moved_tab_id"));
        }
        let tab = TabId(open.moved_tab_id);
        let window = match self.state.borrow_mut().open_window_with(tab) {
            Ok(window) => window,
            Err(code) => return refuse(AppError::new(code).field("moved_tab_id")),
        };
        let kept_waiting = self.state.borrow().kept_waiting();
        self.arrived(
            None,
            response::Kind::WindowOpened(WindowOpened {
                window_id: window.get(),
                tab_id: tab.get(),
                kept_waiting,
            }),
        )
    }

    /// What follows a tab's arriving in another window (097): a web view it
    /// did not bring is closed, what waited in that page for the person is
    /// dropped, and a tab that came forward asleep is woken; then `answer`.
    fn arrived(&self, web_view: Option<wt_core::WebViewId>, answer: response::Kind) -> AppFuture {
        let destroying = web_view.map(|web_view| {
            self.host
                .request(host_request::Kind::WebViewDestroy(WebViewDestroy {
                    web_view_id: web_view.get(),
                }))
        });
        self.drop_orphaned_downloads();
        let waking = self.wake();
        Box::pin(async move {
            if let Some(destroyed) = destroying {
                let _ = destroyed.await;
            }
            for loading in waking {
                let _ = loading.await;
            }
            Ok(answer)
        })
    }

    /// A window shows another Space (024 §3).
    pub(crate) fn switch_space(&self, switch: &SwitchSpace) -> AppFuture {
        let switched = self
            .state
            .borrow_mut()
            .switch_space(WindowId(switch.window_id), SpaceId(switch.space_id));
        if let Err(code) = switched {
            let field = if code == "window.unknown" {
                "window_id"
            } else {
                "space_id"
            };
            return refuse(AppError::new(code).field(field));
        }
        // The Space may have been away (061), where nothing looked at its
        // tabs: those that are past its time are tidied before the window
        // is told of its row (049), so that none shows and then goes.
        self.tidy();
        // A tab that came back from the session is loaded when it comes in
        // front (009): the one in front of the Space now shown is. The
        // window shows the Space whatever becomes of that load.
        let waking = self.wake();
        Box::pin(async move {
            for loading in waking {
                let _ = loading.await;
            }
            Ok(response::Kind::Ack(Ack {}))
        })
    }
}
