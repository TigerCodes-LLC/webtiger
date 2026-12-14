//! The models: windows and tabs, and what each one shows. Plain state with
//! no I/O: [`crate::App`] changes it and asks the shell for the rest.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;

use tokio::time::Instant;
use wt_core::words::{all_found, typed_words};
use wt_core::{
    ACTUAL_SIZE, Address, GroupId, IdMint, LoginSetId, PreviewRole, Security, SpaceId, TabId,
    Timestamp, WebViewId, WindowId, leads_elsewhere, space_colour, space_name, zoom_in, zoom_out,
};
use wt_proto::v1::{
    AddressView, AwakePage, AwakeTab, DialogKind, DialogPrompt, DownloadPrompt, EngineKind,
    FindView, FullScreenView, GroupSummary, IconNamed, KeepAwake, Layout, LoadState,
    NavigationFailed, PagePicture, Pane, PermissionKind, PermissionPrompt, PictureView,
    PlayingView, PromptView, ShareView, SignInPrompt, SiteEntry, TabSummary, TabView,
    WindowSnapshot, ZoomView, address_view, engine_event, prompt_view,
};
use wt_store::{SavedGroup, SavedTab, Space};

use crate::error::is_code;
use crate::icons::{ICON_EVERY_MILLIS, Icons, chosen_icon};

/// Whether a tab is loading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Load {
    Idle,
    Loading,
    Failed,
}

/// What a window is told an undo would undo when a closed tab can be brought
/// back (033): `WindowSnapshot.undo`.
pub(crate) const UNDO_CLOSED_TAB: &str = "tab.closed";

/// The most a tab asks at once (014 §3): the prompt it shows, and three
/// waiting behind it. A page that asks for more is told no.
pub(crate) const MOST_PROMPTS: usize = 4;

/// A page's request that waits for the person (014): the tab's prompt, or
/// one waiting its turn.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Asking {
    /// The core's name for the prompt.
    prompt: u64,
    /// The shell's name for the request.
    pub(crate) request: u64,
    /// Who asks: the page's origin.
    pub(crate) origin: String,
    /// Who asks, as the prompt names it.
    site: String,
    pub(crate) kinds: Vec<PermissionKind>,
    /// What it is that waits: a page's request for permission, a download,
    /// or what a page says.
    what: AskedFor,
}

/// What a prompt is about. The shell names each kind's requests by numbers
/// of its own, from one: the kind is part of the name.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AskedFor {
    /// A page asks to use something of the device's (014).
    Permission,
    /// A download waits to be allowed (015), under this name.
    Download { file_name: String },
    /// A page says something, or asks (016).
    Dialog {
        kind: DialogKind,
        message: String,
        default_text: String,
        /// The page said something before: it can be stopped.
        may_silence: bool,
    },
    /// A server asks who is there (017).
    SignIn {
        /// The server's own name for what it protects: its questions are
        /// told apart by it, and it is never shown.
        realm: String,
        /// What is typed reaches the server unread.
        confidential: bool,
        /// The server refused an answer already.
        again: bool,
    },
}

/// The kind of thing that waited for the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Waited {
    Permission,
    Download,
    Dialog,
    SignIn,
}

impl Asking {
    fn view(&self) -> PromptView {
        let kind = match &self.what {
            AskedFor::Download { file_name } => prompt_view::Kind::Download(DownloadPrompt {
                site: self.site.clone(),
                file_name: file_name.clone(),
            }),
            AskedFor::Permission => prompt_view::Kind::Permission(PermissionPrompt {
                site: self.site.clone(),
                kinds: self.kinds.iter().map(|kind| *kind as i32).collect(),
            }),
            AskedFor::Dialog {
                kind,
                message,
                default_text,
                may_silence,
            } => prompt_view::Kind::Dialog(DialogPrompt {
                site: self.site.clone(),
                kind: *kind as i32,
                message: message.clone(),
                default_text: default_text.clone(),
                may_silence: *may_silence,
            }),
            AskedFor::SignIn {
                confidential,
                again,
                ..
            } => prompt_view::Kind::SignIn(SignInPrompt {
                site: self.site.clone(),
                confidential: *confidential,
                again: *again,
            }),
        };
        PromptView {
            prompt_id: self.prompt,
            kind: Some(kind),
        }
    }

    /// The kind of thing this is.
    pub(crate) fn waited(&self) -> Waited {
        match self.what {
            AskedFor::Permission => Waited::Permission,
            AskedFor::Download { .. } => Waited::Download,
            AskedFor::Dialog { .. } => Waited::Dialog,
            AskedFor::SignIn { .. } => Waited::SignIn,
        }
    }

    /// When this is a server asking who is there: its realm.
    pub(crate) fn sign_in(&self) -> Option<&str> {
        match &self.what {
            AskedFor::SignIn { realm, .. } => Some(realm),
            _ => None,
        }
    }

    /// When this is what a page said or asked: whether it may be silenced.
    pub(crate) fn dialog(&self) -> Option<bool> {
        match self.what {
            AskedFor::Dialog { may_silence, .. } => Some(may_silence),
            _ => None,
        }
    }

    /// What is to be answered, once this is settled.
    pub(crate) fn settled(&self) -> Settled {
        Settled {
            request: self.request,
            waited: self.waited(),
        }
    }
}

/// Something that waited for the person and has its answer, by the shell's
/// name for it among its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settled {
    pub(crate) request: u64,
    pub(crate) waited: Waited,
}

/// Who says something in a web view's page (016): the page's origin, the
/// name it is shown by, and how the page stands with the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Speaker {
    pub(crate) login_set: LoginSetId,
    pub(crate) origin: String,
    pub(crate) site: String,
    /// The person stopped this page's messages.
    pub(crate) silenced: bool,
    /// The page has said something before.
    pub(crate) spoke_before: bool,
}

/// Who asks for a download, and whether the person asked for it themselves
/// (015 §3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Downloader {
    pub(crate) login_set: LoginSetId,
    /// The site: the page's origin, or with no page, where the file comes
    /// from. `None` when neither is the web's: there is nothing to remember
    /// an answer by.
    pub(crate) origin: Option<String>,
    /// The site as the prompt names it.
    pub(crate) site: String,
    /// The load in flight was the person's own, and no page has come of it:
    /// what it turns out to be, they asked for.
    pub(crate) own: bool,
}

/// Who a web view's page is to a request for permission (014): its login
/// set, its origin, and the name the origin is shown by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Asker {
    pub(crate) login_set: LoginSetId,
    pub(crate) origin: String,
    pub(crate) site: String,
}

/// Whose a load is (072): the person's own (what they typed or chose, a tab
/// that comes back, a link from another app), or where a link of a page
/// leads (018), and then whether that is to another site than the page's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Whose {
    Person,
    Link { elsewhere: bool },
}

/// An address in the clear that a tab was sent to, and whose load that was
/// (075): what is loaded when the person goes on without a secure address.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InTheClear {
    pub(crate) address: Address,
    pub(crate) whose: Whose,
}

/// A tab: a browsing context, with or without a web view behind it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tab {
    pub(crate) window: WindowId,
    /// The Space it was opened in (024): it is in that Space's row of its
    /// window, and in no other.
    space: SpaceId,
    pub(crate) web_view: Option<WebViewId>,
    /// The page that owns the web view.
    committed: Option<Address>,
    /// Where the *user* sent the tab, until a page commits or the load ends.
    /// A load a page starts by itself never sets this, so a page cannot put
    /// an address in the field that it has not yet been allowed to become.
    pending: Option<Address>,
    title: String,
    load: Load,
    progress: f64,
    can_go_back: bool,
    can_go_forward: bool,
    /// With `Load::Failed`: the code.
    error: String,
    engine: EngineKind,
    login_set: LoginSetId,
    /// The tab whose page opened this one, while that tab is there to go
    /// back to (006).
    opener: Option<TabId>,
    /// A page opened this tab, and so a page may close it.
    opened_by_page: bool,
    /// A page has owned the web view at some time.
    had_page: bool,
    /// The click that opened this tab's window has been used to hand an
    /// address to the system (007): it is good for one.
    click_spent: bool,
    /// The page the tab shows, as history has it (008).
    visit: Option<TabVisit>,
    /// The tab came back from the session and has not been loaded since
    /// (009): it has where it was (`pending`) and what it was called, and no
    /// web view. It is loaded when it comes in front.
    asleep: bool,
    /// The title the session keeps for the tab, and the address it is the
    /// title of: the first a page says, so that a page that changes its
    /// title all the time is written once.
    session_title: Option<(String, String)>,
    /// What is being looked for in the tab's page, and what the engine has
    /// said of it (010). `None` while the tab has no find.
    find: Option<FindView>,
    /// The zoom the tab's web view was last told, in per cent (012). A web
    /// view that was never told is at actual size.
    zoom: u32,
    /// What the tab's page asks the person (014): the first is shown, the
    /// rest wait their turn.
    prompts: VecDeque<Asking>,
    /// What the person would not let this page use: it is not asked for the
    /// same again until another page has committed.
    refused: Vec<PermissionKind>,
    /// What the engine's adapter last said the page is doing that would keep
    /// the tab awake (052). Of the page: it goes when another commits.
    activity: PageActivity,
    /// When its page's sound last began (110), by the state's count of
    /// beginnings: of the tabs a window says may be playing, the one with the
    /// most is. Of the page, as `activity` is; 0 where none has begun.
    sound_began: u64,
    /// What the person asked of its page's sound from a window (110). Of the
    /// page, as `activity` is.
    sound_asked: SoundAsked,
    /// When its page last went full screen (112), by the state's count of
    /// those: of a window's tabs in sight that are full screen, the one with
    /// the most is the one it says. Set as the page goes full screen, and of
    /// no meaning while it is not.
    full_screen_began: u64,
    /// Its engine was asked to have the page leave full screen (112 D3), and
    /// the page has said nothing since: it is not asked again until it has.
    /// Every word of the page's sets it back, the one that says it went full
    /// screen too.
    leave_asked: bool,
    /// The core asked its engine to put the page's video in picture in
    /// picture (`Some(true)`), or to bring it back (`Some(false)`) (111), and
    /// the page has said nothing since: it is not asked again until it has.
    /// Every word of the page's sets it back.
    picture_asked: Option<bool>,
    /// The page's video in picture in picture is there because the core put
    /// it there as its tab was left (111 D2): the tab shown again brings it
    /// back. One the page or the person put there is left there. Said each
    /// time a video goes there, and of no other.
    picture_by_core: bool,
    /// The person brought the page's video back from picture in picture
    /// while its tab was shown (111 D5): the tab's next leaving does not send
    /// it there again; the one after does.
    picture_kept_back: bool,
    /// How many of the core's looks the tab has been out of sight for, with
    /// no reason to be awake (053): at so many, it is put to sleep.
    idle: u32,
    /// When the tab last went out of sight, or came alive (054): a number
    /// that only grows, and no time. Of the tabs that are alive, the one
    /// with the least has been out of sight the longest.
    out_since: u64,
    /// The web view the tab was put to sleep out of, while the state that
    /// was asked of it has not arrived (053): the state is the tab's when it
    /// does, unless the tab was woken first.
    sleeping_with: Option<WebViewId>,
    /// A download that this tab's web view started is coming (052).
    downloading: bool,
    /// The person sent the tab somewhere, and no page has come of it yet: a
    /// download that comes of it is what they asked for (015). Good for
    /// one.
    own_load: bool,
    /// Where the tab's failed load was going, when it failed for its site's
    /// certificate and the adapter holds what it refused (026): the load may
    /// be gone on with. `None` for any other failure, and once another load
    /// begins.
    passable: Option<Address>,
    /// Where the tab was sent in the clear, while the secure address is
    /// tried in its place (075). `None` once a page has come of the load, or
    /// it has ended.
    upgraded: Option<InTheClear>,
    /// The same, with a failed load: the secure address could not be had,
    /// and the person may go on in the clear. `None` for any other failure,
    /// and once another load begins.
    fallback: Option<InTheClear>,
    /// The address the shell was last asked to load in the tab's web view,
    /// until the engine says that a load has started there, or a page has
    /// come, or a load has failed, or the person stops what is under way.
    /// An engine says a load was stopped when another is begun in its
    /// place, and says so after the core has begun the other: a load that
    /// ends, stopped, at another address than this, while this is held, is
    /// the one that was replaced, and nothing of this one's.
    asked: Option<Address>,
    /// Where a navigation of the page's own was going that the shell
    /// refused on the core's word (077), in a tab that then offers the
    /// address in the clear and is sent nowhere: until the engine has said
    /// that it ended, a page has come, or the tab is sent anywhere. The
    /// engine's word that a load ended there, stopped, is the refusal
    /// itself, and nothing of the tab's. (Where the tab is sent to the
    /// secure address in its place, the address it was sent to says as
    /// much: see `asked`.)
    refused_at: Option<Address>,
    /// The host whose secure address the tab's page came from, in place of
    /// one in the clear (075): until another page comes. A page that came
    /// so and then sends the tab back to the clear at that host, with
    /// nobody pressing anything, is the site saying it has no secure page
    /// to offer (077).
    came_secured: Option<String>,
    /// The page has said something or asked (016): its next can be stopped.
    spoke: bool,
    /// The person stopped this page's messages: it says no more until
    /// another page has committed.
    silenced: bool,
    /// The empty tab that took the place of a row's last tab when that was
    /// closed (005). It makes way when the closed tab is brought back (033);
    /// an empty tab the person opened does not.
    stands_in: bool,
    /// The tab is kept (039): a Site.
    site: Option<Site>,
    /// The Group a Site is in (041), when it is in one.
    group: Option<GroupId>,
    /// The Site is one of its row's Favourites (042). No Favourite is in a
    /// Group, and only a Site is one.
    favourite: bool,
    /// A load of the Site's home is on its way: asked for by the person, by
    /// waking it or by sending it home. Where that load lands is the Site's
    /// home from then on (WT-D31): a home that sends the browser on to
    /// another address is at that address.
    homing: bool,
    /// When the tab's page was last heard about its icon (046): it is not
    /// heard again for a minute. `None` once another page has committed.
    icon_heard: Option<Timestamp>,
    /// An icon the engine handed over for a page that was still on its way
    /// (046): the page it named, and the picture. It waits for that page to
    /// arrive, and goes when another does, or when the load fails.
    icon_waiting: Option<(String, Vec<u8>)>,
    /// When the tab was last known to be in front of its row (049): what its
    /// Space's tidying counts from. `None` until tidying has looked at it.
    shown_at: Option<Timestamp>,
    /// The tab was in front of its row when tidying last looked.
    fronted: bool,
    /// The tab's kept state (051), by its id in the store: what its engine
    /// saved of its web view when it last left the front. `None` when it has
    /// none: it has not left the front, or has gone on to another page since.
    kept: Option<i64>,
    /// How many pages the tab has committed: by it, a state that was asked
    /// for before the tab went elsewhere is known to be an old one.
    commits: u64,
    /// How many loads the person has begun in the tab (100): by it, a
    /// Preview over the tab knows the person has sent the tab somewhere
    /// since it opened, however soon that load ended.
    user_loads: u64,
    /// The web view whose list of pages may hold what the person asked to
    /// be forgotten (051): while it is the tab's, its state is neither asked
    /// for nor kept. Another web view's list starts anew.
    withheld: Option<WebViewId>,
    /// The picture that is shown where the tab's page will be (059): the
    /// tab was woken from a sleep it has a picture of, and is on its way to
    /// its page still. `None` once the page has arrived, or has failed, or
    /// the tab was sent somewhere else: the picture is held by nothing then.
    waking: Option<Rc<PagePicture>>,
    /// How the page's asks to be printed have gone (105 §3.4). Of the page:
    /// they go when another commits.
    print_asks: PrintAsks,
}

/// How a page's asks to be printed have gone (105 §3.4): how many were
/// honoured since the person last printed it, and when the last of their
/// panels was closed (while it is open, when it was asked for).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PrintAsks {
    honoured: u32,
    since: Option<Instant>,
}

/// A page that may be printed now (105 §3.1), with what the shell is told
/// of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Printable {
    pub(crate) tab: TabId,
    pub(crate) window: WindowId,
    pub(crate) web_view: WebViewId,
    pub(crate) login_set: LoginSetId,
    /// The page's address: where a PDF of it is from.
    pub(crate) url: String,
    /// What the page is called (105 §3.2): its title, or its site where it
    /// has none. Never its address.
    pub(crate) name: String,
    /// What the system is to call the job: the page's name, and nothing in
    /// a private window.
    pub(crate) job_name: String,
}

/// What is being printed in a window, or saved as a PDF (105 §3.1): one
/// thing at a time. The tab whose page it is, and the web view the page had
/// then.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Printing {
    tab: TabId,
    web_view: WebViewId,
    /// The download a PDF is being made as, by the shell's name for it; or
    /// `None` for the system's panel.
    pdf: Option<u64>,
    /// The page asked for it, by calling `print()` (105 §3.4).
    by_page: bool,
    /// The page asked to close its tab meanwhile (`print(); close();`): the
    /// tab is closed when this ends.
    close_held: bool,
}

/// What a page is doing that would keep its tab awake, as far as an engine's
/// adapter can know (052).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PageActivity {
    /// An element of the page is playing something that can be heard.
    sound: bool,
    /// The page holds the camera or the microphone.
    capture: bool,
    /// The person typed into the page.
    typed: bool,
    /// An element of the page, or a film of its own, is full screen (112).
    full_screen: bool,
    /// A video of the page with a picture plays (111).
    video: bool,
    /// A video of the page is in picture in picture (111).
    picture: bool,
}

/// What the person asked of a page's sound from a window (110).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SoundAsked {
    /// Nothing, or what they asked has been answered.
    #[default]
    Nothing,
    /// They paused it: the page plays nothing now, and the window still says
    /// it, paused, for it to be played again.
    Paused,
    /// They asked it to play again, and its page has not yet said whether it
    /// does.
    Play,
}

/// What the limit of live tabs goes by (054).
#[derive(Debug, Default)]
struct Alive {
    /// The web views tabs had when the limit was last looked at.
    before: BTreeSet<WebViewId>,
    /// The web views that came alive last, together. The limit puts none of
    /// them to sleep: a tab is not put back to sleep by its own arrival.
    newest: BTreeSet<WebViewId>,
    /// How many times a tab has gone out of sight or come alive.
    turns: u64,
}

/// A tab that has just been put to sleep (053): the web view to let go, and
/// whether its state is to be asked for first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sleeper {
    pub(crate) tab: TabId,
    pub(crate) web_view: WebViewId,
    pub(crate) ask_state: bool,
    /// The engine the state will be of.
    pub(crate) engine: i32,
}

/// What makes a tab a Site (039): where its home is, and what it is called
/// while it is asleep. Both are what the page was when the tab was kept.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Site {
    home: Address,
    name: String,
    /// Its key (113): what names it outside the app. Given when the tab
    /// became a Site, kept with it wherever it goes and across a quit, and
    /// never given to another. Nought only for one a store kept without.
    key: u64,
}

/// Whether a kept home is one a Site comes back with (039): an address of
/// the web's. A home that is none (a store that was meddled with) is no
/// home, and its tab no Site.
fn web_home(text: &str) -> bool {
    Address::parse(text)
        .ok()
        .is_some_and(|address| matches!(address.scheme(), "http" | "https"))
}

/// The Sites of what a window keeps of a Space (113), in its order: each
/// with a home of the web's and a key.
fn list_saved(saved: &[SavedTab], space: SpaceId, listed: &mut Vec<SiteEntry>) {
    for one in saved.iter().filter(|one| web_home(&one.home)) {
        if let Ok(key @ 1..) = u64::try_from(one.site_key) {
            listed.push(SiteEntry {
                site_key: key,
                name: one.name.clone(),
                home: one.home.clone(),
                space_id: space.get(),
            });
        }
    }
}

/// The visit a tab's page is in the store, and what has been written of it.
#[derive(Clone, Debug, PartialEq)]
struct TabVisit {
    id: i64,
    /// The address it was written with: the same address again, straight
    /// after, is the same visit.
    url: String,
    /// The title the store has for it.
    title: String,
    /// The page has said a title since the visit was written, and it has
    /// been written: later changes wait until the tab goes on.
    titled: bool,
    /// The last title the page said that was one. An engine clears the
    /// title as the next page arrives, sometimes before it says the page
    /// has committed: no title is not the title a page was left with.
    latest: String,
}

impl Tab {
    fn new(window: WindowId, space: SpaceId, engine: EngineKind, login_set: LoginSetId) -> Tab {
        Tab {
            window,
            space,
            web_view: None,
            committed: None,
            pending: None,
            title: String::new(),
            load: Load::Idle,
            progress: 0.0,
            can_go_back: false,
            can_go_forward: false,
            error: String::new(),
            engine,
            login_set,
            opener: None,
            opened_by_page: false,
            had_page: false,
            click_spent: false,
            visit: None,
            asleep: false,
            session_title: None,
            find: None,
            zoom: ACTUAL_SIZE,
            prompts: VecDeque::new(),
            refused: Vec::new(),
            activity: PageActivity::default(),
            sound_began: 0,
            sound_asked: SoundAsked::Nothing,
            full_screen_began: 0,
            leave_asked: false,
            picture_asked: None,
            picture_by_core: false,
            picture_kept_back: false,
            idle: 0,
            out_since: 0,
            sleeping_with: None,
            downloading: false,
            own_load: false,
            passable: None,
            upgraded: None,
            asked: None,
            refused_at: None,
            came_secured: None,
            fallback: None,
            spoke: false,
            silenced: false,
            stands_in: false,
            site: None,
            group: None,
            favourite: false,
            homing: false,
            icon_heard: None,
            icon_waiting: None,
            shown_at: None,
            fronted: false,
            kept: None,
            commits: 0,
            user_loads: 0,
            withheld: None,
            waking: None,
            print_asks: PrintAsks::default(),
        }
    }

    /// Whether the tab shows a page of the web that may be printed (105
    /// §3.1): one that has committed, of `http` or `https`, with nothing the
    /// app draws in its place (a failure, a certificate's error, a renderer
    /// that is gone). A tab asleep, or on its way back from a sleep, has no
    /// such page: none has committed in its web view yet.
    fn has_printable_page(&self) -> bool {
        self.load != Load::Failed
            && self
                .committed
                .as_ref()
                .is_some_and(|page| matches!(page.scheme(), "http" | "https"))
    }

    /// What `page`, the tab's, is called where it is printed or shared (105
    /// §3.2, 106 §3.2): its title as its tab shows it, or its site where it
    /// has none. Never the address, which can hold what a person typed, or
    /// a token.
    fn page_name<'a>(&'a self, page: &'a Address) -> &'a str {
        let title = self.title.trim();
        if title.is_empty() {
            page.site().unwrap_or_default()
        } else {
            title
        }
    }

    /// Whether the web view the tab has is one whose state is withheld
    /// (051): history was forgotten while it had it.
    fn is_withheld(&self) -> bool {
        self.withheld.is_some() && self.withheld == self.web_view
    }

    /// A tab as the session kept it (009): where it was and what it was
    /// called, asleep. `None` when what was kept is no address of the
    /// web's: that is an empty tab.
    fn restored(
        window: WindowId,
        space: SpaceId,
        engine: EngineKind,
        login_set: LoginSetId,
        saved: &SavedTab,
    ) -> Tab {
        let mut tab = Tab::new(window, space, engine, login_set);
        // When it was last in front, as the session kept it (049): a quit
        // does not start a tab's time again.
        tab.shown_at = (saved.shown_at != 0).then_some(Timestamp(saved.shown_at));
        // Its state is the one it had (051): it wakes from it.
        tab.kept = (saved.state != 0).then_some(saved.state);
        let web = |text: &str| {
            Address::parse(text)
                .ok()
                .filter(|address| matches!(address.scheme(), "http" | "https"))
        };
        // A Site comes back as one (039). A home that is no address of the
        // web's (a store that was meddled with) is no home.
        tab.site = web(&saved.home).map(|home| Site {
            home,
            name: saved.name.clone(),
            key: u64::try_from(saved.site_key).unwrap_or(0),
        });
        let Some(address) = web(&saved.url) else {
            // A Site is never an empty tab: with nowhere kept, it is at home.
            return match tab.site.clone() {
                Some(site) => tab.asleep_at(&site),
                None => tab,
            };
        };
        tab.session_title =
            (!saved.title.is_empty()).then(|| (address.as_str().to_owned(), saved.title.clone()));
        tab.title.clone_from(&saved.title);
        tab.pending = Some(address);
        tab.asleep = true;
        tab
    }

    /// The tab asleep where it is (053): with no web view and no page, saying
    /// the address and the title it had, as a tab that came back at a start
    /// does; a Site, at its home (039). `None` for a tab that shows no page
    /// of the web's: it has nowhere to wake.
    /// Forgets what was asked of the page's sound, and when it began (110):
    /// of a page that has gone.
    fn forget_sound(&mut self) {
        self.sound_began = 0;
        self.sound_asked = SoundAsked::Nothing;
    }

    /// Forgets what was asked of the page's video, and that the person
    /// brought it back (111): of a page that has gone, as another commits.
    /// (A renderer that goes leaves no page to say anything until another
    /// commits.)
    fn forget_picture(&mut self) {
        self.picture_asked = None;
        self.picture_kept_back = false;
    }

    /// A window may say this tab is what is playing (110): it has a page,
    /// which plays something that can be heard, was paused from a window, or
    /// was asked to play again and has not said since.
    fn may_be_playing(&self) -> bool {
        self.activity.sound || self.sound_asked != SoundAsked::Nothing
    }

    fn asleep_here(&mut self) -> Option<Tab> {
        if let Some(site) = self.site.clone() {
            return Some(self.asleep_at(&site));
        }
        let saved = self.saved(false);
        if saved.url.is_empty() {
            return None;
        }
        Some(Tab::restored(
            self.window,
            self.space,
            self.engine,
            self.login_set,
            &saved,
        ))
    }

    /// The tab as a Site that is asleep at its home (039): no page, no web
    /// view, nothing of what its page was doing; its home is where it will
    /// wake, and its name is what it is called until then.
    fn asleep_at(&self, site: &Site) -> Tab {
        let mut tab = Tab::new(self.window, self.space, self.engine, self.login_set);
        tab.session_title =
            (!site.name.is_empty()).then(|| (site.home.as_str().to_owned(), site.name.clone()));
        tab.title.clone_from(&site.name);
        tab.pending = Some(site.home.clone());
        tab.asleep = true;
        tab.site = Some(site.clone());
        tab.group = self.group;
        tab.favourite = self.favourite;
        tab
    }

    /// The home the tab is away from (039): for a Site that is awake and
    /// shows an address that is not its home's. `None` for a tab that is no
    /// Site, for one asleep (it is at its home), and for one at its home.
    fn away_from(&self) -> Option<&Address> {
        let site = self.site.as_ref()?;
        (!self.asleep && self.shown().is_some_and(|at| *at != site.home)).then_some(&site.home)
    }

    /// The name the tab was kept with, when it is a Site.
    fn site_name(&self) -> String {
        self.site
            .as_ref()
            .map_or_else(String::new, |site| site.name.clone())
    }

    /// The page the tab is at: the one that owns its web view, or, for a tab
    /// that is asleep, the one it will wake at.
    fn page(&self) -> Option<&Address> {
        if self.asleep {
            self.pending.as_ref()
        } else {
            self.committed.as_ref()
        }
    }

    /// The host whose icon the tab shows (046): of a Site's home, wherever
    /// it has wandered; of the page any other tab is at. `None` for a tab
    /// with no page of the web's.
    fn icon_host(&self) -> Option<&str> {
        let at = self
            .site
            .as_ref()
            .map(|site| &site.home)
            .or_else(|| self.page())?;
        if matches!(at.scheme(), "http" | "https") {
            at.host()
        } else {
            None
        }
    }

    /// The tab as the session keeps it (009): its address when that is the
    /// web's, and the first title its page said.
    fn saved(&mut self, front: bool) -> SavedTab {
        let shown_at = self.shown_at.map_or(0, |at| at.0);
        let (home, name) = self.site.as_ref().map_or_else(Default::default, |site| {
            (site.home.as_str().to_owned(), site.name.clone())
        });
        let site_key = self
            .site
            .as_ref()
            .map_or(0, |site| i64::try_from(site.key).unwrap_or(0));
        // A Site that is not in front comes back asleep at its home (039):
        // a quit closes it, as closing it does.
        if !front && !home.is_empty() {
            return SavedTab {
                url: home.clone(),
                title: name.clone(),
                front,
                home,
                name,
                group: 0,
                favourite: false,
                shown_at,
                state: 0,
                split: 0,
                split_place: 0,
                split_share: 0,
                site_key,
            };
        }
        let url = self
            .shown()
            .filter(|address| matches!(address.scheme(), "http" | "https"))
            .map(|address| address.as_str().to_owned())
            .unwrap_or_default();
        if url.is_empty() {
            self.session_title = None;
            return SavedTab {
                url,
                title: String::new(),
                front,
                home,
                name,
                group: 0,
                favourite: false,
                shown_at,
                state: 0,
                split: 0,
                split_place: 0,
                split_share: 0,
                site_key,
            };
        }
        let kept = self
            .session_title
            .as_ref()
            .is_some_and(|(of, _)| *of == url);
        // While the tab is on its way somewhere, the title is still the
        // page's it is leaving.
        if !kept && self.pending.is_none() && !self.title.is_empty() {
            self.session_title = Some((url.clone(), self.title.clone()));
        }
        let title = self
            .session_title
            .as_ref()
            .filter(|(of, _)| *of == url)
            .map(|(_, title)| title.clone())
            .unwrap_or_default();
        SavedTab {
            url,
            title,
            front,
            home,
            name,
            group: 0,
            favourite: false,
            shown_at,
            state: self.kept.unwrap_or(0),
            split: 0,
            split_place: 0,
            split_share: 0,
            site_key,
        }
    }

    /// The user sent the tab to `address`: which stands for `plain`, where
    /// they sent it in the clear and its secure address is tried first (075).
    fn begin_user_load(&mut self, address: Address, plain: Option<&Address>) {
        self.user_loads = self.user_loads.wrapping_add(1);
        // A Site sent to its own home, however: woken, sent back, or its
        // address typed. Where the load lands is its home; and a home in
        // the clear whose secure address arrives is at that from then.
        self.homing = self
            .site
            .as_ref()
            .is_some_and(|site| site.home == address || plain == Some(&site.home));
        self.upgraded = None;
        self.fallback = None;
        self.asleep = false;
        // Wherever it is sent, the picture of where it slept is not of that
        // (059). (A tab that wakes is given its picture after this.)
        self.waking = None;
        self.own_load = true;
        self.pending = Some(address);
        self.load = Load::Loading;
        self.progress = 0.0;
        self.error.clear();
    }

    /// The tab is sent where a page's link leads (018). Nobody typed that
    /// address: it is not shown as the tab's until its page commits, and
    /// what comes of it is not the person's own load.
    fn begin_link_load(&mut self) {
        self.homing = false;
        self.upgraded = None;
        self.fallback = None;
        self.load = Load::Loading;
        self.progress = 0.0;
        self.error.clear();
    }

    /// Whether a load the engine says has ended, stopped, at `url`, is
    /// another's than the tab's own.
    ///
    /// One is the navigation the shell refused on the core's word, in a tab
    /// that then offers the address in the clear (077): what the engine
    /// says of its end is the refusal itself. The other is a load that was
    /// under way when the tab was sent where it is going now, stopped to
    /// make way for that one: the engine says so after the core has begun
    /// the other, at the address the stopped one had (075).
    fn is_anothers_end(&self, url: &str) -> bool {
        let Ok(ended) = Address::parse(url) else {
            return false;
        };
        self.refused_at.as_ref() == Some(&ended)
            || self.asked.as_ref().is_some_and(|asked| *asked != ended)
    }

    /// The tab's load failed with a code.
    fn fail(&mut self, code: &str) {
        // Nothing came of a load of the Site's home: its home is as it was.
        self.homing = false;
        // Nor of the page a picture stood in for (059): what is shown is the
        // failure.
        self.waking = None;
        self.load = Load::Failed;
        self.progress = 0.0;
        self.passable = None;
        self.upgraded = None;
        self.fallback = None;
        self.error = if is_code(code) {
            code.to_owned()
        } else {
            "net.failed".to_owned()
        };
    }

    /// What a shell reported about the tab's web view.
    fn apply(&mut self, event: engine_event::Kind) {
        use engine_event::Kind;
        match event {
            Kind::NavigationStarted(started) => {
                // The load the shell was asked for is under way: what ends
                // from here is that load.
                if self.asked.is_some() && Address::parse(&started.url).ok() == self.asked {
                    self.asked = None;
                }
                self.load = Load::Loading;
                self.progress = 0.0;
                self.error.clear();
                self.passable = None;
                self.fallback = None;
            }
            Kind::NavigationCommitted(committed) => {
                self.commits = self.commits.wrapping_add(1);
                // The page has arrived: its picture has done its work (059).
                self.waking = None;
                // An address the engine reports but the parser refuses is
                // shown as no address at all rather than as the old one.
                self.committed = Address::parse(&committed.url).ok();
                // A Site's home was asked for, and this is where the load
                // landed: its home, wherever the home's address sent the
                // browser on to (WT-D31). Only an address of the web's is one.
                if std::mem::take(&mut self.homing)
                    && let (Some(site), Some(landed)) = (&mut self.site, &self.committed)
                    && matches!(landed.scheme(), "http" | "https")
                {
                    site.home.clone_from(landed);
                }
                // What was found went with the page it was found in, and so
                // did what the person would not let it use. (What it was
                // still asking is ended by the app, which tells the shell.)
                self.find = None;
                self.refused.clear();
                // Nor is the new page doing what the one before was (052): the
                // adapter says when it is; nor is it full screen (112). Nor was
                // it paused, or asked to play (110).
                self.activity = PageActivity::default();
                self.forget_sound();
                self.forget_picture();
                // A page came of what the person asked for: what the page
                // then starts is the page's.
                self.own_load = false;
                // And a new page has said nothing yet, nor asked to be
                // printed (105 §3.4).
                self.spoke = false;
                self.silenced = false;
                self.print_asks = PrintAsks::default();
                self.had_page = true;
                self.pending = None;
                self.passable = None;
                self.asked = None;
                self.refused_at = None;
                // Whether this page came of a secure address tried in place
                // of one in the clear (077), and at which host.
                self.came_secured = self
                    .upgraded
                    .as_ref()
                    .and_then(|plain| plain.address.host().map(str::to_owned));
                // The secure address arrived, or the site sent the load on
                // to wherever this is (075): nothing is left to offer. But
                // a commit that follows a failure, with no load begun
                // between, is the engine's own page about that failure
                // (the System WebView commits one, at the address that
                // failed): what the failed tab offers is offered still.
                self.upgraded = None;
                if self.load != Load::Failed {
                    self.fallback = None;
                }
                // And is heard about its icon.
                self.icon_heard = None;
                self.title.clear();
            }
            Kind::NavigationFinished(_) => {
                // A load that failed stays failed. Some engines report a
                // finish after the failure, for the error page they show
                // themselves; only a new load clears a failure.
                if self.load != Load::Failed {
                    self.load = Load::Idle;
                    self.progress = 1.0;
                }
                // Nothing more is coming that a picture could stand in for
                // (059).
                self.waking = None;
            }
            Kind::NavigationFailed(failed)
                if failed.code == "net.cancelled" && self.is_anothers_end(&failed.url) =>
            {
                // Not the end of the tab's own load: the tab is as it was,
                // with all it holds.
            }
            Kind::NavigationFailed(failed) => {
                self.asked = None;
                // The page an icon was waiting for is not coming (046).
                self.icon_waiting = None;
                if failed.code == "net.cancelled" {
                    // The user stopped it, or another load replaced it: the
                    // field goes back to the page that is still on screen.
                    // Nor is the page coming that a picture stood in for
                    // (059).
                    self.waking = None;
                    self.homing = false;
                    self.load = Load::Idle;
                    self.progress = 0.0;
                    self.pending = None;
                    self.passable = None;
                    self.upgraded = None;
                    self.fallback = None;
                } else {
                    // Nothing came of what the person asked for, and the
                    // page that is still there is not it.
                    self.own_load = false;
                    let plain = self
                        .upgraded
                        .take()
                        .filter(|plain| no_secure_site(&failed, &plain.address));
                    if let Some(plain) = plain {
                        // The secure address that was tried first could not
                        // be had (075 §3): the tab says so, and offers the
                        // address in the clear. Not a way past the secure
                        // address's certificate, whatever its trouble: the
                        // person asked for the address in the clear.
                        self.fail("net.https_unavailable");
                        self.fallback = Some(plain);
                    } else {
                        self.fail(&failed.code);
                        // It may be gone on with (026 §3) when the trouble
                        // was the site's certificate and the adapter holds
                        // what it refused.
                        self.passable = passable(&failed);
                    }
                }
            }
            Kind::AddressChanged(changed) => {
                if let Ok(address) = Address::parse(&changed.url) {
                    self.committed = Some(address);
                }
                // The page has gone on, as far as a kept state goes (051):
                // its list has a place more than the state has.
                self.commits = self.commits.wrapping_add(1);
            }
            Kind::TitleChanged(changed) => self.title = changed.title,
            Kind::ProgressChanged(changed) => {
                if changed.fraction.is_finite() {
                    self.progress = changed.fraction.clamp(0.0, 1.0);
                }
            }
            Kind::HistoryChanged(changed) => {
                self.can_go_back = changed.can_go_back;
                self.can_go_forward = changed.can_go_forward;
            }
            Kind::RendererGone(_) => {
                self.fail("page.renderer_gone");
                // The page is gone, and what it was doing with it (052), its
                // full screen too (112), and what it was asked of its sound
                // (110).
                self.activity = PageActivity::default();
                self.forget_sound();
            }
            Kind::PageActivityChanged(changed) => {
                self.activity = PageActivity {
                    sound: changed.plays_sound,
                    capture: changed.captures,
                    typed: changed.typed_into,
                    full_screen: changed.full_screen,
                    video: changed.plays_video,
                    picture: changed.in_picture,
                };
                // The page has said what it does since its engine was asked to
                // have it leave full screen (112): where it still is, and
                // still out of sight, it is asked again. So too what was asked
                // of its video (111).
                self.leave_asked = false;
                self.picture_asked = None;
                // What the person asked of its sound is answered (110): a page
                // that plays is no longer paused, and one asked to play again
                // has said whether it does.
                if changed.plays_sound || self.sound_asked == SoundAsked::Play {
                    self.sound_asked = SoundAsked::Nothing;
                }
            }
            // About windows, not about this tab's page: `State::apply` has
            // dealt with them. And an address for the system changes nothing
            // of the page that asked for it: the app has dealt with that.
            Kind::NewWindowRequested(_)
            | Kind::CloseRequested(_)
            | Kind::OutsideLinkRequested(_)
            | Kind::DownloadRequested(_)
            | Kind::DownloadProgress(_)
            | Kind::DownloadFinished(_)
            | Kind::DownloadFailed(_)
            | Kind::PermissionRequested(_)
            | Kind::PermissionWithdrawn(_)
            | Kind::DialogRequested(_)
            | Kind::SignInRequested(_)
            | Kind::LinkOpenRequested(_)
            | Kind::SearchRequested(_)
            | Kind::SecureFirstRequested(_)
            // A link for a Preview, or back out of one, is the app's (100).
            | Kind::PreviewRequested(_)
            | Kind::PreviewCameBack(_)
            // And a page's ask to be printed, and a print's end (105).
            | Kind::PrintAsked(_)
            | Kind::PrintEnded(_)
            // An icon is the app's to keep, and the store's (046); and one
            // a page names is the app's to ask for.
            | Kind::IconReceived(_)
            | Kind::IconNamed(_) => {}
            // What the engine found is for the text now looked for (010).
            // With no find, it is a late word about one that has stopped.
            Kind::FindResult(result) => {
                if let Some(find) = &mut self.find {
                    find.answered = true;
                    find.found = result.found;
                    find.counted = result.counted;
                    find.matches = if result.counted { result.matches } else { 0 };
                    find.current = if result.counted {
                        result.current.min(result.matches)
                    } else {
                        0
                    };
                }
            }
        }
    }

    /// The address the tab shows: where the user sent it, until a page
    /// commits; otherwise the page that owns the web view.
    fn shown(&self) -> Option<&Address> {
        self.pending.as_ref().or(self.committed.as_ref())
    }

    /// The tab as a strip of tabs shows it.
    fn summary(&self, id: TabId) -> TabSummary {
        TabSummary {
            tab_id: id.get(),
            title: self.title.clone(),
            host: self
                .shown()
                .and_then(Address::host)
                .unwrap_or_default()
                .to_owned(),
            loading: self.load == Load::Loading,
            kept: self.site.is_some(),
            asleep: self.asleep,
            away: self.away_from().is_some(),
            site_name: self.site_name(),
            group_id: self.group.map_or(0, GroupId::get),
            favourite: self.favourite,
            keeps_awake: self.keeps_awake(),
            // Which way a step would move it is the row's to say (045),
            // which icon it has is the icons' (046), and which split it is
            // of is the row's (084).
            steps_back: false,
            steps_forward: false,
            icon_id: 0,
            split_id: 0,
        }
    }

    fn view(&self, id: TabId) -> TabView {
        let shown = self.shown();
        let mut address = shown.map_or_else(AddressView::default, address_view);
        // The mark beside the address speaks of a page that has arrived
        // (029). An address the tab was sent to that has not committed, one
        // a sleeping tab remembers, and a load that failed have no page to
        // speak of: beside an address whose certificate was just refused,
        // "secure" would be a lie (026 §3).
        if self.load == Load::Failed || self.pending.is_some() {
            address.security = address_view::Security::Unspecified as i32;
        }
        TabView {
            tab_id: id.get(),
            web_view_id: self.web_view.map_or(0, WebViewId::get),
            address: Some(address),
            title: self.title.clone(),
            load_state: match self.load {
                Load::Idle => LoadState::Idle,
                Load::Loading => LoadState::Loading,
                Load::Failed => LoadState::Failed,
            } as i32,
            progress: self.progress,
            can_go_back: self.can_go_back,
            can_go_forward: self.can_go_forward,
            error_code: self.error.clone(),
            engine: self.engine as i32,
            login_set_id: self.login_set.to_string(),
            find: self.find.clone(),
            zoom: self.zoom_view(),
            prompt: self.prompts.front().map(Asking::view),
            certificate_passable: self.passable.is_some(),
            certificate_host: self
                .passable
                .as_ref()
                .and_then(Address::host)
                .unwrap_or_default()
                .to_owned(),
            kept: self.site.is_some(),
            away: self.away_from().is_some(),
            site_name: self.site_name(),
            favourite: self.favourite,
            keeps_awake: self.keeps_awake(),
            picture_id: self.waking.as_ref().map_or(0, |picture| picture.picture_id),
            // What Guard is for the page is the window's to say, which knows
            // the switches (067).
            guard: None,
            plain_fallback_host: self
                .fallback
                .as_ref()
                .and_then(|plain| plain.address.host())
                .unwrap_or_default()
                .to_owned(),
        }
    }

    /// Why the tab would not be put to sleep (052), in the order of the
    /// kinds: what its page is doing, as the adapter says; a download its web
    /// view started; a question that waits in it; a load on its way. (A tab
    /// that is asleep has none: it is made with no page to be doing anything.)
    fn keeps_awake(&self) -> Vec<i32> {
        [
            (self.activity.sound, KeepAwake::Sound),
            (self.activity.capture, KeepAwake::Capture),
            (self.activity.typed, KeepAwake::Typed),
            (self.downloading, KeepAwake::Download),
            (!self.prompts.is_empty(), KeepAwake::Question),
            (self.load == Load::Loading, KeepAwake::Loading),
            (self.activity.picture, KeepAwake::Picture),
        ]
        .into_iter()
        .filter_map(|(holds, reason)| holds.then_some(reason as i32))
        .collect()
    }

    /// Whether nothing keeps the tab from sleeping when the system is short
    /// of memory (055): it has no reason to be awake; or, when the system is
    /// `very` short, none but that it is on its way somewhere. What a page
    /// plays, holds, was told, is fetching or asks is the person's, however
    /// short the system is.
    fn gives_way(&self, very: bool) -> bool {
        let reasons = self.keeps_awake();
        reasons.is_empty() || (very && reasons == [KeepAwake::Loading as i32])
    }

    /// The site of the page that owns the web view (012). `None` with no
    /// page, and for a page with no host.
    fn site(&self) -> Option<&str> {
        self.committed.as_ref()?.site()
    }

    /// What the page is zoomed to, for the snapshot: what its web view was
    /// last told. `None` while the tab has no page with a site.
    fn zoom_view(&self) -> Option<ZoomView> {
        self.web_view?;
        self.site()?;
        Some(ZoomView {
            percent: self.zoom,
            can_zoom_in: zoom_in(self.zoom).is_some(),
            can_zoom_out: zoom_out(self.zoom).is_some(),
        })
    }
}

/// Where a failed load may be gone on to (026 §3): the address that failed,
/// when the trouble was its site's certificate, the adapter holds the
/// certificate it refused, and the address is a page's over `https`.
fn passable(failed: &NavigationFailed) -> Option<Address> {
    let certificate = matches!(
        failed.code.as_str(),
        "net.tls.untrusted" | "net.tls.date" | "net.tls.name"
    );
    if !certificate || !failed.certificate_held {
        return None;
    }
    Address::parse(&failed.url)
        .ok()
        .filter(|address| address.scheme() == "https" && address.origin().is_some())
}

/// Whether a failed load of the secure address that was tried in place of
/// `plain` says that the site has none (075 §3): it could not be reached at
/// its secure port, did not answer in time, no secure connection could be
/// made, or its certificate is not one to trust. Not a failure the address
/// in the clear would meet as well (no connection at all, a name nobody
/// knows); and not one that happened at another host, where the secure
/// address answered and sent the load on: that is the other host's trouble.
fn no_secure_site(failed: &NavigationFailed, plain: &Address) -> bool {
    let code = failed.code.as_str();
    let says_so =
        matches!(code, "net.connect" | "net.timeout" | "net.tls") || code.starts_with("net.tls.");
    // An adapter that could not say where it failed is taken to speak of
    // the address that was being loaded.
    let here = Address::parse(&failed.url)
        .ok()
        .is_none_or(|at| at.host() == plain.host());
    says_so && here
}

fn address_view(address: &Address) -> AddressView {
    AddressView {
        url: address.as_str().to_owned(),
        display: address.display(),
        host: address.host().unwrap_or_default().to_owned(),
        registrable_domain: address.registrable_domain().unwrap_or_default().to_owned(),
        security: match address.security() {
            Security::Secure => address_view::Security::Secure,
            Security::Insecure => address_view::Security::Insecure,
            Security::Local => address_view::Security::Local,
        } as i32,
    }
}

/// A web view the model has just asked for, and whether the shell has to
/// create it first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LoadTarget {
    pub(crate) web_view: WebViewId,
    pub(crate) create: bool,
    pub(crate) engine: EngineKind,
    pub(crate) login_set: LoginSetId,
}

/// A row of tabs: a Space's, in one window. In the order they are shown,
/// and the one in front. It always has a tab (005, T1).
#[derive(Debug)]
struct Row {
    /// The tabs, in the row's order (041): the Sites that are in no Group;
    /// each Group's Sites, Group by Group; the tabs that are no Sites.
    tabs: Vec<TabId>,
    front: TabId,
    /// The Groups, in their order.
    groups: Vec<Group>,
    /// What each of the newest things done to arrange the row changed (044,
    /// 062), the newest last: what undoing them puts back.
    arrangements: Vec<Arrangement>,
    /// The splits (084): which of the tabs are shown together.
    splits: Vec<Split>,
}

/// Tabs of a row that are shown together (084): side by side, in this
/// order, whenever one of them is in front. At least two, each a tab of the
/// row, and none of them in another split. Each stays where it is in the
/// row, in its own part of it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Split {
    /// Its number: what a window is told of each of its tabs, so that it
    /// can draw them as one.
    id: u64,
    tabs: Vec<TabId>,
    /// Each page's share of the width (092), in thousandths, in the order
    /// of `tabs`: a thousand between them, each at least the least share.
    shares: Vec<u32>,
}

/// The most pages a split shows: three, on a wide window (093 D1; two
/// first, 084 D2).
const MOST_SHOWN_TOGETHER: usize = 3;

/// The least share of the width a page of a split has (092 D2): a fifth,
/// in thousandths.
const LEAST_SHARE: u32 = 200;

/// The shares, in thousandths, that the shares asked for come to (092): a
/// thousand between them, as near as can be to what was asked, and none less
/// than the least share (where so many pages leave room for it). `None` for
/// none, and for none above nought.
fn shares_of(asked: &[u32]) -> Option<Vec<u32>> {
    let count = u32::try_from(asked.len()).ok().filter(|count| *count > 0)?;
    let total: u64 = asked.iter().map(|share| u64::from(*share)).sum();
    if total == 0 {
        return None;
    }
    let least = LEAST_SHARE.min(1000 / count);
    let most = 1000 - least * (count - 1);
    let mut shares: Vec<u32> = asked
        .iter()
        .map(|share| {
            let near = (u64::from(*share) * 1000 + total / 2) / total;
            u32::try_from(near).unwrap_or(most).clamp(least, most)
        })
        .collect();
    // What rounding and the bounds leave over is taken from the pages, or
    // given to them, from the last, each within its bounds.
    let mut over = i64::from(shares.iter().sum::<u32>()) - 1000;
    for share in shares.iter_mut().rev() {
        if over > 0 {
            let taken = over.min(i64::from(*share - least));
            *share -= u32::try_from(taken).unwrap_or(0);
            over -= taken;
        } else if over < 0 {
            let given = over.abs().min(i64::from(most - *share));
            *share += u32::try_from(given).unwrap_or(0);
            over += given;
        }
    }
    Some(shares)
}

/// The shares of so many pages, each as wide as the others (092): what a
/// split is made with.
fn even_shares(count: usize) -> Vec<u32> {
    shares_of(&vec![1; count]).unwrap_or_default()
}

/// The split a tab is of, in its row.
fn split_of(row: &Row, id: TabId) -> Option<&Split> {
    row.splits.iter().find(|split| split.tabs.contains(&id))
}

/// The tabs a window has in sight: the one in front of the row it shows, or
/// those shown beside it (084), the one over it (100), and a Quick window's
/// (101).
fn in_sight_in(window: &Window) -> Vec<TabId> {
    window
        .shown()
        .map(shown_together)
        .unwrap_or_default()
        .into_iter()
        .chain(window.preview.as_ref().map(|preview| preview.tab))
        .chain(window.quick.as_ref().map(|quick| quick.tab))
        .collect()
}

/// The tabs a row shows when its window shows it (084): the tab in front,
/// and with it the others of its split, in the order they are drawn.
fn shown_together(row: &Row) -> Vec<TabId> {
    split_of(row, row.front).map_or_else(|| vec![row.front], |split| split.tabs.clone())
}

/// Takes a tab out of the split it is of. A split left with one tab is no
/// split, and ends; one left with two goes on, the two sharing the width as
/// they shared it between them (093 D4). The tab that comes in front when
/// the one that left was in use: the page drawn after it, or, where it was
/// the last, the one before it (093 D5; of two, the other: 084 D7).
fn leave_split(row: &mut Row, id: TabId) -> Option<TabId> {
    let place = row
        .splits
        .iter()
        .position(|split| split.tabs.contains(&id))?;
    let split = row.splits.get_mut(place)?;
    let page = split.tabs.iter().position(|tab| *tab == id)?;
    split.tabs.remove(page);
    if page < split.shares.len() {
        split.shares.remove(page);
    }
    let beside = split
        .tabs
        .get(page)
        .or_else(|| {
            page.checked_sub(1)
                .and_then(|before| split.tabs.get(before))
        })
        .copied();
    if split.tabs.len() < 2 {
        row.splits.remove(place);
    } else {
        let kept = if split.shares.len() == split.tabs.len() {
            shares_of(&split.shares)
        } else {
            None
        };
        split.shares = kept.unwrap_or_else(|| even_shares(split.tabs.len()));
    }
    beside
}

/// What a thing done to arrange a row changed (044): what undoing it puts
/// back. Not the row as it was, which for a long row arranged all day was
/// most of what the core held (062): the tabs the thing changed, the order
/// when it changed, the Groups when they changed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Arrangement {
    /// What was done, by the kind a window is told an undo would undo.
    kind: &'static str,
    /// The Groups there were, when the thing changed a Group.
    groups: Option<Vec<Group>>,
    /// The row's tabs in the order they were in, when the thing changed the
    /// order.
    order: Option<Vec<TabId>>,
    /// The tabs the thing changed, each as it was.
    tabs: Vec<Arranged>,
    /// The splits there were (084), when the thing changed a split.
    splits: Option<Vec<Split>>,
}

/// A row's whole arrangement, as it is for a moment: what the row is
/// compared with once a thing has been done to it, to keep what changed.
struct WholeRow {
    groups: Vec<Group>,
    tabs: Vec<Arranged>,
    splits: Vec<Split>,
}

/// A tab as an arrangement has it: whether it was a Site, and of which
/// home and name; the Group it was in; whether it was a Favourite.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Arranged {
    tab: TabId,
    site: Option<Site>,
    group: Option<GroupId>,
    favourite: bool,
}

/// How many arrangements a row keeps to go back to (044).
const MOST_ARRANGEMENTS: usize = 50;

/// A Group of a row (041): a folder of Sites, one level deep.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Group {
    id: GroupId,
    name: String,
    /// The name of its colour, one of a Space's (025); empty for none.
    colour: String,
    /// Its Sites are out of the way: not among the tabs a window is told to
    /// draw, but for one that is in front.
    shut: bool,
}

/// The most Groups a row has.
pub(crate) const MOST_GROUPS: usize = 64;

/// The tabs there are, each by its number. Each is kept in a place of its
/// own, and the map holds where: a tab is some nine hundred bytes, and a map
/// that held the tabs themselves would keep room for more of them than it
/// has, a third as much again for every tab that sleeps (060).
type Tabs = BTreeMap<TabId, Box<Tab>>;

/// The row and the Groups a Space made of an imported file has when it is
/// first shown (085), as a session keeps them.
pub(crate) type ImportedRow = (Vec<SavedTab>, Vec<SavedGroup>);

/// A part of a row (041, 042), in the order a row has its parts: the
/// Favourites; the Sites that are in no Group; each Group's Sites, Group by
/// Group; the tabs that are no Sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Favourites,
    Sites,
    /// A Group's Sites: the Group by its place among the row's Groups.
    Group(usize),
    Tabs,
}

/// The part of its row a tab is of.
fn part_of(tabs: &Tabs, row: &Row, id: TabId) -> Part {
    match tabs.get(&id) {
        // (Only a Site is a Favourite: where the mark is set sees to it.)
        Some(tab) if tab.favourite => Part::Favourites,
        Some(tab) if tab.site.is_some() => tab
            .group
            .and_then(|group| row.groups.iter().position(|one| one.id == group))
            .map_or(Part::Sites, Part::Group),
        _ => Part::Tabs,
    }
}

/// Puts a row's tabs in the order a row has (041, 042): part by part. Within
/// each, the tabs stay in the order they were in.
fn arrange(tabs: &Tabs, row: &mut Row) {
    let parts: BTreeMap<TabId, Part> = row
        .tabs
        .iter()
        .map(|id| (*id, part_of(tabs, row, *id)))
        .collect();
    row.tabs
        .sort_by_key(|id| parts.get(id).copied().unwrap_or(Part::Tabs));
}

/// Where a tab is moved to in its row (045).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MoveTo {
    /// Just before this tab of the row, as one of its part.
    Before(TabId),
    /// The end of the Favourites.
    EndOfFavourites,
    /// The end of the Sites that are in no Group.
    EndOfSites,
    /// The end of a Group.
    EndOfGroup(GroupId),
    /// The end of the tabs that are no Sites.
    EndOfTabs,
    /// One place towards the row's start, among the tabs of its part.
    Back,
    /// One place towards the row's end, among the tabs of its part.
    Forward,
}

/// The most Favourites a row has (042).
pub(crate) const MOST_FAVOURITES: usize = 12;

/// Whether a tab is out of the way (041): a Site of a Group that is shut,
/// unless it is the tab in front, which is always shown, or is shown beside
/// it (084).
fn is_hidden(tabs: &Tabs, row: &Row, id: TabId) -> bool {
    id != row.front
        && tabs
            .get(&id)
            .and_then(|tab| tab.group)
            .is_some_and(|group| row.groups.iter().any(|one| one.id == group && one.shut))
        // (Asked last, and so only of a Site of a shut Group: a row is gone
        // over tab by tab each time a window is told anything.)
        && !split_of(row, row.front).is_some_and(|split| split.tabs.contains(&id))
}

/// The tabs of a row that are shown, in order: all but those out of the way.
fn shown_tabs(tabs: &Tabs, row: &Row) -> Vec<TabId> {
    row.tabs
        .iter()
        .copied()
        .filter(|id| !is_hidden(tabs, row, *id))
        .collect()
}

/// Whether a row's only tab is the empty one that was put there when its
/// last tab left it (closed, or moved to another Space), and is empty still:
/// a tab that comes to the row takes its place. An empty tab a person
/// opened is none.
fn only_a_stand_in(tabs: &Tabs, row: &Row) -> bool {
    match row.tabs.as_slice() {
        [only] => tabs
            .get(only)
            .is_some_and(|tab| tab.stands_in && tab.shown().is_none() && tab.web_view.is_none()),
        _ => false,
    }
}

/// How many of a row's tabs are Sites (039): they are the first of it, and
/// no other tab is put among them.
fn sites_in(tabs: &Tabs, row: &Row) -> usize {
    row.tabs
        .iter()
        .filter(|id| tabs.get(*id).is_some_and(|tab| tab.site.is_some()))
        .count()
}

/// A way to go along a row of tabs (035).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// The next tab; from the last, the first.
    Next,
    /// The tab before; from the first, the last.
    Previous,
    /// The last tab.
    Last,
    /// The tab at a place, counted from one.
    Place(u32),
}

/// A window: the Space it shows, and the row of tabs of each Space it has
/// shown (024). The Space it shows has a row.
#[derive(Debug)]
struct Window {
    space: SpaceId,
    rows: BTreeMap<SpaceId, Row>,
    /// How the window lays out its tabs (043): a view setting, and nothing
    /// in the model goes by it.
    layout: Layout,
    /// The Preview over the tab in front (100), while there is one.
    preview: Option<Preview>,
    /// What makes it a Quick window (101): its one tab, which is in no row.
    /// A Quick window has no rows; `space` is the Space whose logins it
    /// has. `None` for every other window.
    quick: Option<Quick>,
    /// What is being printed in it, or saved as a PDF (105).
    printing: Option<Printing>,
}

/// A Quick window's own (101): its one tab, in no row and kept nowhere; the
/// window it was opened from (the one an address from outside was handed
/// to, or the Quick window whose page opened it), where its tab is moved
/// into the Space; and the Quick windows its page opened that no shell has
/// subscribed to yet.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Quick {
    tab: TabId,
    from: WindowId,
    opened: Vec<WindowId>,
}

impl Window {
    /// The row the window shows.
    fn shown(&self) -> Option<&Row> {
        self.rows.get(&self.space)
    }
}

/// A window's Preview (100): the tab of the core's own that shows it, which
/// is in no row and kept nowhere; the tab it is over; and the site its link
/// was pressed in, by its scheme, which its page goes back to the Site from.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Preview {
    tab: TabId,
    from: TabId,
    scheme: String,
    site: String,
    /// How many loads the person had begun in the tab it came from when it
    /// opened: one more, and the tab has been sent somewhere.
    user_loads: u64,
}

/// The session as it now is (009, 024, 096): what is kept of each kept
/// window, in order, and the keys of those kept no longer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Session {
    pub(crate) windows: Vec<WindowKept>,
    pub(crate) forgotten: Vec<u32>,
}

/// A tab to be tidied (049): which it is, and what its Space's Archive lists
/// of it.
#[derive(Debug)]
pub(crate) struct Tidied {
    pub(crate) tab: TabId,
    pub(crate) space: SpaceId,
    pub(crate) url: String,
    pub(crate) title: String,
}

/// What deleting a Space took out of the model (088).
#[derive(Debug)]
pub(crate) struct SpaceGone {
    /// The web views its tabs had: each is to be destroyed.
    pub(crate) web_views: Vec<WebViewId>,
    /// Its login set, where no other Space has it: gone with it.
    pub(crate) login_set: Option<LoginSetId>,
}

/// A window kept between runs (096): what is kept of it, as last worked
/// out, by the key it is kept under; and the window of this run that is it,
/// if one is. A kept window that no window is waits for the next one opened.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct KeptWindow {
    pub(crate) key: u32,
    pub(crate) window: Option<WindowId>,
    /// The Space it shows, where one is known.
    pub(crate) shown: Option<SpaceId>,
    /// Its tabs of each Space, and its Groups of each (009, 041).
    pub(crate) rows: BTreeMap<SpaceId, Vec<SavedTab>>,
    pub(crate) groups: BTreeMap<SpaceId, Vec<SavedGroup>>,
}

/// What is kept of one window, as it now is (096): to be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WindowKept {
    pub(crate) key: u32,
    pub(crate) shown: Option<SpaceId>,
    pub(crate) rows: BTreeMap<SpaceId, Vec<SavedTab>>,
    pub(crate) groups: BTreeMap<SpaceId, Vec<SavedGroup>>,
}

/// Everything the app knows.
#[derive(Debug)]
pub(crate) struct State {
    /// The Spaces, in their order (024).
    spaces: Vec<Space>,
    /// The Space a window opens with, and its login set: the one the first
    /// kept window shows, or showed (024, 096).
    start: (SpaceId, LoginSetId),
    engine: EngineKind,
    /// One mint for windows, tabs and web views, so an id of one kind never
    /// equals an id of another.
    ids: IdMint,
    windows: BTreeMap<WindowId, Window>,
    tabs: Tabs,
    web_views: BTreeMap<WebViewId, TabId>,
    /// Windows whose snapshot may have changed since the last publish.
    dirty: BTreeSet<WindowId>,
    /// Windows closed since the last publish.
    closed: Vec<WindowId>,
    /// Of those, the Quick windows the core closed itself (101), whose
    /// subscribers are told so.
    ended: Vec<WindowId>,
    /// The kept windows (009, 096): what is kept of each window that is not
    /// private, as last worked out, in the order they were opened. A window
    /// opened has the first that waits for one, if any does. `None` when
    /// nothing is kept between runs: fake mode.
    kept: Option<Vec<KeptWindow>>,
    /// The keys of kept windows that are kept no longer, which the store
    /// has still to forget (096).
    forgotten: BTreeSet<u32>,
    /// Where no session is kept: the row and the Groups of each Space that
    /// was made of an imported file (085) and has not been shown yet. The
    /// first window that shows it has them.
    unshown: BTreeMap<SpaceId, ImportedRow>,
    /// The layout a new window has (043): the one that was last chosen.
    pub(crate) layout: Layout,
    /// Guard's switches (067): everywhere's, each Space's and each site's
    /// that says anything. (Which web view is whose is not kept here: it is
    /// read from the tabs when the switches are told.)
    pub(crate) guard: wt_core::GuardSwitches,
    /// How many downloads of each login set are coming (013), for the
    /// snapshots of its windows.
    downloads_active: BTreeMap<LoginSetId, u32>,
    /// The certificates a person went on past (026): each a login set and
    /// the origin whose certificate it was. Until the app quits, and kept
    /// nowhere else. A page of one is never shown as secure.
    exceptions: BTreeSet<(LoginSetId, String)>,
    /// The hosts a person went on to in the clear (075): each a login set
    /// and the host. Their addresses in the clear are loaded as they are
    /// written. Until the app quits, and kept nowhere else.
    in_the_clear: BTreeSet<(LoginSetId, String)>,
    /// Fake mode: its one host of this device that is tried at its secure
    /// address first too (075), for a suite that must see what follows.
    pub(crate) https_first_fake_host: bool,
    /// The numbers of the icons known this run (046).
    pub(crate) icons: Icons,
    /// How many closed tabs of each Space the journal has (033), for the
    /// snapshots of the windows that show it: whether there is something
    /// to undo. A Space that is not here has none.
    closed_tabs: BTreeMap<SpaceId, usize>,
    /// The rows of private windows (037): each a Space only in name, with a
    /// login set of its own, held here and in no store. It is in no list of
    /// Spaces, has no name and no colour, and goes with its window.
    private: Vec<Space>,
    /// How many private windows have been opened: each one's row is numbered
    /// from [`PRIVATE_SPACES_FROM`], far above any Space a store has.
    private_made: u64,
    /// Each Space's time (049), in seconds: after how long out of sight a
    /// tab of its that is no Site is tidied. A Space that is not here is
    /// never tidied.
    tidy_after: BTreeMap<SpaceId, u32>,
    /// The tabs each window showed when the tabs that had left the front
    /// were last asked for (051): its tab in front, and those shown beside
    /// it (084).
    was_front: BTreeMap<WindowId, Vec<TabId>>,
    /// The kept states whose tabs are gone, or have gone on to another page
    /// (051): to be dropped from the store.
    states_to_drop: Vec<i64>,
    /// Which tabs were alive, and which came alive last (054).
    alive: Alive,
    /// How many times a page's sound has begun (110): the count a tab's
    /// `sound_began` is taken from.
    sound_turns: u64,
    /// How many times a page has gone full screen (112): the count a tab's
    /// `full_screen_began` is taken from.
    full_screen_turns: u64,
    /// The tabs the windows showed in their rows when the core last looked
    /// for videos to put in picture in picture (111): a tab of them that is
    /// shown no more has been left.
    was_shown: BTreeSet<TabId>,
    /// The engines that put a page's video in picture in picture themselves
    /// (111 D9): a tab of another is offered none of it, and asked nothing.
    pub(crate) picture_engines: Vec<EngineKind>,
    /// The largest key a Site has had (113): the store's at a start, and
    /// each given since. The next is one more.
    pub(crate) last_site_key: u64,
}

/// The number of the first private window's row, where a Space's number is
/// wanted: far above any a store gives a Space.
const PRIVATE_SPACES_FROM: u64 = 1 << 62;

impl State {
    /// A state with no windows. `spaces` are the Spaces in their order, and
    /// `start` the one of them a window opens with. `kept` is what the store
    /// kept of each window, in order, each to be given back to a window
    /// opened; `None` keeps nothing at all.
    pub(crate) fn new(
        spaces: Vec<Space>,
        start: &Space,
        engine: EngineKind,
        kept: Option<Vec<KeptWindow>>,
    ) -> State {
        State {
            kept,
            forgotten: BTreeSet::new(),
            unshown: BTreeMap::new(),
            layout: Layout::Strip,
            guard: wt_core::GuardSwitches::default(),
            downloads_active: BTreeMap::new(),
            exceptions: BTreeSet::new(),
            in_the_clear: BTreeSet::new(),
            https_first_fake_host: false,
            icons: Icons::default(),
            closed_tabs: BTreeMap::new(),
            private: Vec::new(),
            private_made: 0,
            tidy_after: BTreeMap::new(),
            was_front: BTreeMap::new(),
            states_to_drop: Vec::new(),
            alive: Alive::default(),
            sound_turns: 0,
            full_screen_turns: 0,
            was_shown: BTreeSet::new(),
            picture_engines: Vec::new(),
            last_site_key: 0,
            spaces,
            start: (start.id, start.login_set),
            engine,
            ids: IdMint::new(),
            windows: BTreeMap::new(),
            tabs: BTreeMap::new(),
            web_views: BTreeMap::new(),
            dirty: BTreeSet::new(),
            closed: Vec::new(),
            ended: Vec::new(),
        }
    }

    /// Opens a window. Its id, the tab in front, and whether its tabs came
    /// back from what was kept (009, 096): they do when a kept window waits
    /// for one, as each kept at a quit does at a start, and as the last
    /// window closed does until another is opened. The window has the first
    /// that waits, and shows the Space it showed; where none waits, it is
    /// one more kept window, and shows the Space a window opens with (024).
    ///
    /// With `private`, the login set made for it, the window is a private
    /// one (037): it has that login set and a row of its own with one empty
    /// tab, it is never kept, and no window opened after it takes its
    /// place.
    pub(crate) fn open_window(&mut self, private: Option<LoginSetId>) -> (WindowId, TabId, bool) {
        let window = WindowId(self.ids.mint());
        let (space, login_set) = match private {
            Some(login_set) => {
                let space = SpaceId(PRIVATE_SPACES_FROM.saturating_add(self.private_made));
                self.private_made = self.private_made.saturating_add(1);
                self.private.push(Space {
                    id: space,
                    name: String::new(),
                    login_set,
                    colour: String::new(),
                    icon: String::new(),
                });
                (space, login_set)
            }
            None => self.keep(window),
        };
        let (row, restored) = self.make_row(window, space, login_set);
        let front = row.front;
        let rows = BTreeMap::from([(space, row)]);
        // A new window has the layout that was last chosen (043).
        let layout = self.layout;
        self.windows.insert(
            window,
            Window {
                space,
                rows,
                layout,
                preview: None,
                quick: None,
                printing: None,
            },
        );
        self.dirty.insert(window);
        (window, front, restored)
    }

    /// The kept window a window that is not private has, as it opens (096):
    /// the first that waits for one, or one more. The Space it shows, with
    /// its login set: the one its kept window showed, where that is a Space
    /// there is; otherwise the one a window opens with.
    fn keep(&mut self, window: WindowId) -> (SpaceId, LoginSetId) {
        let Some(kept) = self.kept.as_mut() else {
            return self.start;
        };
        let shown = match kept.iter_mut().find(|kept| kept.window.is_none()) {
            Some(waits) => {
                waits.window = Some(window);
                waits.shown
            }
            None => {
                let key = kept
                    .iter()
                    .map(|kept| kept.key)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                kept.push(KeptWindow {
                    key,
                    window: Some(window),
                    shown: Some(self.start.0),
                    ..KeptWindow::default()
                });
                None
            }
        };
        shown
            .and_then(|space| self.logins_of_space(space).map(|logins| (space, logins)))
            .unwrap_or(self.start)
    }

    /// The kept window a window is, if it is one (096).
    fn kept_window(&self, window: WindowId) -> Option<&KeptWindow> {
        self.kept
            .as_ref()?
            .iter()
            .find(|kept| kept.window == Some(window))
    }

    /// How many kept windows wait for a window (096): to be told to the
    /// shell as a window opens.
    pub(crate) fn kept_waiting(&self) -> u32 {
        let waiting = self.kept.as_ref().map_or(0, |kept| {
            kept.iter().filter(|kept| kept.window.is_none()).count()
        });
        u32::try_from(waiting).unwrap_or(u32::MAX)
    }

    /// The row of a Space in a window that has not shown it: the tabs its
    /// kept window has of it, asleep (009, 096); with none kept, one empty
    /// tab. The row, and whether its tabs came back.
    fn make_row(&mut self, window: WindowId, space: SpaceId, login_set: LoginSetId) -> (Row, bool) {
        // Where no session is kept, a Space made of an imported file (085)
        // has its row the first time a window shows it, and not again.
        let imported = match self.kept {
            None => self.unshown.remove(&space),
            Some(_) => None,
        };
        let (kept, kept_groups) = match imported {
            Some(imported) => imported,
            // The Groups the Space had (041) are kept with its tabs.
            None => self
                .kept_window(window)
                .map(|kept| {
                    (
                        kept.rows.get(&space).cloned().unwrap_or_default(),
                        kept.groups.get(&space).cloned().unwrap_or_default(),
                    )
                })
                .unwrap_or_default(),
        };
        // The Groups under ids of this run's own.
        let groups: Vec<Group> = kept_groups
            .into_iter()
            .map(|group| Group {
                id: GroupId(self.ids.mint()),
                name: group.name,
                colour: group.colour,
                shut: group.shut,
            })
            .collect();
        let mut tabs = Vec::new();
        let mut front = None;
        for saved in &kept {
            let id = TabId(self.ids.mint());
            let mut tab = Tab::restored(window, space, self.engine, login_set, saved);
            // A Site a store kept without a key has one from now (113).
            if tab.site.as_ref().is_some_and(|site| site.key == 0) {
                let key = self.give_site_key();
                if let Some(site) = tab.site.as_mut() {
                    site.key = key;
                }
            }
            // A Site is in the Group it was in, by that Group's place; a place
            // there is no Group at (a store that was meddled with) is none.
            tab.group = usize::try_from(saved.group)
                .ok()
                .and_then(|place| place.checked_sub(1))
                .and_then(|place| groups.get(place))
                .filter(|_| tab.site.is_some())
                .map(|group| group.id);
            // Only a Site is a Favourite (042), and a Favourite is in no Group.
            tab.favourite = saved.favourite && tab.site.is_some();
            if tab.favourite {
                tab.group = None;
            }
            self.tabs.insert(id, Box::new(tab));
            if saved.front {
                front = Some(id);
            }
            tabs.push(id);
        }
        // The splits the row had (084), under numbers of this run's own: the
        // tabs that said the same split, in the order each said it is drawn
        // in. What is no split (a store that was meddled with) is none: one
        // tab by itself; and of more tabs than a split shows, the first.
        let mut together: BTreeMap<u32, Vec<(u32, TabId, u32)>> = BTreeMap::new();
        for (saved, id) in kept.iter().zip(&tabs) {
            if saved.split != 0 {
                together.entry(saved.split).or_default().push((
                    saved.split_place,
                    *id,
                    saved.split_share,
                ));
            }
        }
        let mut splits = Vec::new();
        for mut shown in together.into_values() {
            shown.sort_by_key(|(place, _, _)| *place);
            shown.truncate(MOST_SHOWN_TOGETHER);
            if shown.len() > 1 {
                let kept_shares: Vec<u32> = shown.iter().map(|(_, _, share)| *share).collect();
                splits.push(Split {
                    id: self.ids.mint(),
                    tabs: shown.iter().map(|(_, id, _)| *id).collect(),
                    // As they were kept (092); a split kept before a split had
                    // shares says none, and is half and half.
                    shares: shares_of(&kept_shares).unwrap_or_else(|| even_shares(shown.len())),
                });
            }
        }
        let restored = !tabs.is_empty();
        let first = match tabs.first() {
            Some(first) => *first,
            None => {
                let id = TabId(self.ids.mint());
                self.tabs.insert(
                    id,
                    Box::new(Tab::new(window, space, self.engine, login_set)),
                );
                tabs.push(id);
                id
            }
        };
        // A session with nobody in front (a store that was meddled with)
        // puts its first tab there: a row always has one.
        let front = front.unwrap_or(first);
        let mut row = Row {
            tabs,
            front,
            groups,
            arrangements: Vec::new(),
            splits,
        };
        // What was kept is in a row's order already; a store that was
        // meddled with is put in it.
        arrange(&self.tabs, &mut row);
        (row, restored)
    }

    /// A Space, or a private window's row, which is one in name only.
    fn space(&self, id: SpaceId) -> Option<&Space> {
        self.spaces
            .iter()
            .chain(&self.private)
            .find(|space| space.id == id)
    }

    /// The login set is a private window's (037): nothing of it is written,
    /// and the engine is to keep nothing of it.
    pub(crate) fn is_private(&self, login_set: LoginSetId) -> bool {
        self.private
            .iter()
            .any(|space| space.login_set == login_set)
    }

    /// The tab whose page a window shows (105 §3.1): its Preview's, drawn
    /// over the tab in front, where it has one; a Quick window's one tab;
    /// and otherwise the tab in front of the row it shows, which in a split
    /// is the page in use. `None` for no such window.
    pub(crate) fn page_shown(&self, window_id: WindowId) -> Option<TabId> {
        let window = self.windows.get(&window_id)?;
        if let Some(preview) = &window.preview {
            return Some(preview.tab);
        }
        if let Some(quick) = &window.quick {
            return Some(quick.tab);
        }
        window.shown().map(|row| row.front)
    }

    /// The tabs whose pages a window draws (105 §3.4): those of the split in
    /// front, or the tab in front alone, or a Quick window's one tab; and a
    /// Preview's, over them.
    fn pages_drawn(window: &Window) -> Vec<TabId> {
        let mut drawn = match &window.quick {
            Some(quick) => vec![quick.tab],
            None => window.shown().map(shown_together).unwrap_or_default(),
        };
        drawn.extend(window.preview.as_ref().map(|preview| preview.tab));
        drawn
    }

    /// What is being printed in a window, or saved as a PDF (105), while it
    /// is: of a page whose web view is its tab's still. (Of one that has
    /// gone, nothing is being printed any longer.)
    fn printing_in<'a>(&self, window: &'a Window) -> Option<&'a Printing> {
        window
            .printing
            .as_ref()
            .filter(|printing| self.web_views.get(&printing.web_view) == Some(&printing.tab))
    }

    /// Whether a page is being printed, or saved as a PDF, in any window
    /// (105 §3.1): in the one it was printed from, where its tab has gone
    /// to another since (097).
    fn is_printing(&self, web_view: WebViewId) -> bool {
        self.windows.values().any(|window| {
            self.printing_in(window)
                .is_some_and(|printing| printing.web_view == web_view)
        })
    }

    /// Whether a tab's page may be printed now (105 §3.1): it is the page
    /// its window shows, a page of the web that has committed, and nothing
    /// is being printed in the window, nor this page anywhere. Its window
    /// and web view; or the code to refuse with.
    fn may_print(&self, tab_id: TabId) -> Result<(WindowId, WebViewId), &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let window = self.windows.get(&tab.window).ok_or("tab.unknown")?;
        if self.page_shown(tab.window) != Some(tab_id) || !tab.has_printable_page() {
            return Err("print.no_page");
        }
        let web_view = tab.web_view.ok_or("print.no_page")?;
        if self.printing_in(window).is_some() || self.is_printing(web_view) {
            return Err("print.busy");
        }
        Ok((tab.window, web_view))
    }

    /// A tab's page as it may be printed now (105), with its names; or the
    /// code to refuse with, as [`State::may_print`] says.
    pub(crate) fn printable(&self, tab_id: TabId) -> Result<Printable, &'static str> {
        let (window, web_view) = self.may_print(tab_id)?;
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let page = tab.committed.as_ref().ok_or("print.no_page")?;
        let name = tab.page_name(page);
        // The system keeps a list of what it printed: a private window adds
        // nothing of its pages to it (105 D3).
        let job_name = if self.is_private(tab.login_set) {
            String::new()
        } else {
            name.to_owned()
        };
        Ok(Printable {
            tab: tab_id,
            window,
            web_view,
            login_set: tab.login_set,
            url: page.as_str().to_owned(),
            name: name.to_owned(),
            job_name,
        })
    }

    /// What the page a window shows would be shared as (106): its address,
    /// without what follows a click (068) where Guard is on for its site,
    /// and its name. `None` where it may not be shared: the page the window
    /// shows is no page of the web that has committed, or the field shows
    /// an address on its way and not the page's (106 §3.1).
    fn share_view(&self, window_id: WindowId) -> Option<ShareView> {
        let tab = self.tabs.get(&self.page_shown(window_id)?)?;
        let page = tab.committed.as_ref()?;
        if !tab.has_printable_page() || tab.shown() != Some(page) {
            return None;
        }
        let (guarded, _) = self.guard.for_page(tab.space, tab.login_set, tab.site());
        let cleaned = if guarded { page.cleaned() } else { None };
        Some(ShareView {
            url: cleaned.as_ref().unwrap_or(page).as_str().to_owned(),
            title: tab.page_name(page).to_owned(),
        })
    }

    /// Begins printing a page, or saving it as a PDF, as the download the
    /// shell names `pdf` (105): nothing else is printed in its window until
    /// it ends.
    pub(crate) fn begin_printing(&mut self, page: &Printable, pdf: Option<u64>, by_page: bool) {
        if let Some(window) = self.windows.get_mut(&page.window) {
            window.printing = Some(Printing {
                tab: page.tab,
                web_view: page.web_view,
                pdf,
                by_page,
                close_held: false,
            });
            self.dirty.insert(page.window);
        }
    }

    /// A page asked to be printed, from a frame of `origin` (105 §3.4). The
    /// page to print where the ask is honoured: the page is the one its
    /// window shows, and may be printed; the frame that asked is of the
    /// page's own site; nothing the page asks the person is shown in the
    /// window; and the page has waited long enough since the last print it
    /// asked for was closed. Counted when it is honoured, and only then.
    pub(crate) fn print_asked(
        &mut self,
        web_view: WebViewId,
        origin: &str,
        now: Instant,
    ) -> Option<Printable> {
        let tab_id = self.tab_id_of(web_view)?;
        let page = self.printable(tab_id).ok()?;
        let tab = self.tabs.get(&tab_id)?;
        // Of the page's own site: never a frame of another's (an
        // advertisement's), nor one of no site's (a sandboxed frame, whose
        // origin is "null"). The top frame's is the page's own, unless the
        // ask is of a page that has gone.
        let asker = Address::web(origin)?;
        let committed = tab.committed.as_ref()?;
        if asker.scheme() != committed.scheme() || asker.site() != committed.site() {
            return None;
        }
        let window = self.windows.get(&page.window)?;
        let asking = Self::pages_drawn(window)
            .iter()
            .filter_map(|drawn| self.tabs.get(drawn))
            .any(|drawn| !drawn.prompts.is_empty());
        if asking {
            return None;
        }
        let asks = tab.print_asks;
        if let Some(wait) = crate::print::wait_before(asks.honoured) {
            let waited = asks
                .since
                .is_some_and(|since| now.saturating_duration_since(since) >= wait);
            if !waited {
                return None;
            }
        }
        // Noted when it is honoured, as well as when its panel is closed:
        // the closing replaces it before any ask is weighed again, and a
        // page whose print ended unseen is not shut out for want of it.
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.print_asks = PrintAsks {
                honoured: asks.honoured.saturating_add(1),
                since: Some(now),
            };
        }
        Some(page)
    }

    /// The panel a web view's page was being printed with is closed (105),
    /// and the window may print again. Printed, the page's asks are counted
    /// from none again; not printed, a page that asked for it waits from
    /// now. The tab to close, where its page asked to close it meanwhile.
    pub(crate) fn print_ended(
        &mut self,
        web_view: WebViewId,
        printed: bool,
        now: Instant,
    ) -> Option<TabId> {
        let printing =
            self.end_printing(|printing| printing.pdf.is_none() && printing.web_view == web_view)?;
        let still = self.web_views.get(&printing.web_view) == Some(&printing.tab);
        if let Some(tab) = self.tabs.get_mut(&printing.tab).filter(|_| still) {
            if printed {
                tab.print_asks = PrintAsks::default();
            } else if printing.by_page {
                tab.print_asks.since = Some(now);
            }
        }
        (still && printing.close_held).then_some(printing.tab)
    }

    /// The download a page's PDF was being made as has ended (105 §3.3), and
    /// its window may print again. The tab to close, where its page asked to
    /// close it meanwhile.
    pub(crate) fn pdf_ended(&mut self, download: u64) -> Option<TabId> {
        let printing = self.end_printing(|printing| printing.pdf == Some(download))?;
        let still = self.web_views.get(&printing.web_view) == Some(&printing.tab);
        (still && printing.close_held).then_some(printing.tab)
    }

    /// Takes what a window was printing, where it is what `which` says.
    fn end_printing(&mut self, which: impl Fn(&Printing) -> bool) -> Option<Printing> {
        let (window_id, window) = self
            .windows
            .iter_mut()
            .find(|(_, window)| window.printing.as_ref().is_some_and(&which))?;
        let printing = window.printing.take();
        self.dirty.insert(*window_id);
        // Its tab may be in another window by now (097), which may print it
        // again from now.
        if let Some(tab) = printing
            .as_ref()
            .and_then(|printing| self.tabs.get(&printing.tab))
        {
            self.dirty.insert(tab.window);
        }
        printing
    }

    /// There is such a window.
    pub(crate) fn has_window(&self, window: WindowId) -> bool {
        self.windows.contains_key(&window)
    }

    /// The tab in front of a window as a plugin is told of it (114 §3.4):
    /// its id, its title, and the address of the page that committed in it,
    /// never one on its way, which may be what the person typed. `None`
    /// where there is no such window.
    pub(crate) fn front_told_to_plugins(
        &self,
        window: WindowId,
    ) -> Option<(TabId, String, String)> {
        let id = self.front_tab(window)?;
        let tab = self.tabs.get(&id)?;
        let address = tab
            .committed
            .as_ref()
            .map(|address| address.as_str().to_owned())
            .unwrap_or_default();
        Some((id, tab.title.clone(), address))
    }

    /// The window is a private one (037).
    pub(crate) fn is_private_window(&self, window: WindowId) -> bool {
        self.windows
            .get(&window)
            .is_some_and(|window| self.is_private_space(window.space))
    }

    /// The window that was opened first of those there are, private windows
    /// and Quick windows (101) apart (063). `None` when there is none.
    pub(crate) fn first_ordinary_window(&self) -> Option<WindowId> {
        self.windows
            .iter()
            .find(|(_, window)| window.quick.is_none() && !self.is_private_space(window.space))
            .map(|(id, _)| *id)
    }

    /// The login set of a private window; `None` for an ordinary window and
    /// for one there is not.
    pub(crate) fn private_login_set(&self, window: WindowId) -> Option<LoginSetId> {
        let window = self.windows.get(&window)?;
        self.private
            .iter()
            .find(|space| space.id == window.space)
            .map(|space| space.login_set)
    }

    /// The row is a private window's (037), where a Space's number is wanted.
    pub(crate) fn is_private_space(&self, space: SpaceId) -> bool {
        self.private.iter().any(|private| private.id == space)
    }

    /// The Spaces, in their order (024).
    pub(crate) fn spaces(&self) -> &[Space] {
        &self.spaces
    }

    /// A Space was made: it is after the others.
    pub(crate) fn space_made(&mut self, space: Space) {
        self.spaces.push(space);
    }

    /// Spaces were made of an imported file (085): each is after the
    /// others, with the row and the Groups it has when it is first shown.
    /// Where windows are kept they are what the first kept window has of
    /// the Space, as the store does (096); where none is, they wait for the
    /// first window that shows it.
    pub(crate) fn spaces_imported(&mut self, made: Vec<(Space, ImportedRow)>) {
        for (space, (row, groups)) in made {
            match &mut self.kept {
                Some(kept) => {
                    if kept.is_empty() {
                        kept.push(KeptWindow {
                            key: 1,
                            ..KeptWindow::default()
                        });
                    }
                    if let Some(first) = kept.first_mut() {
                        first.rows.insert(space.id, row);
                        first.groups.insert(space.id, groups);
                    }
                }
                None => {
                    self.unshown.insert(space.id, (row, groups));
                }
            }
            self.spaces.push(space);
        }
    }

    /// Moves a Space one place in the list (091): towards its start, or
    /// towards its end; at an end it stays. No window is told: none says
    /// the order.
    pub(crate) fn move_space(&mut self, id: SpaceId, towards_start: bool) {
        let Some(at) = self.spaces.iter().position(|space| space.id == id) else {
            return;
        };
        let beside = if towards_start {
            at.checked_sub(1)
        } else {
            Some(at + 1).filter(|next| *next < self.spaces.len())
        };
        if let Some(beside) = beside {
            self.spaces.swap(at, beside);
        }
    }

    /// A Space has a name now: the windows that show it say so. Whether
    /// there is such a Space.
    pub(crate) fn space_named(&mut self, id: SpaceId, name: &str) -> bool {
        let Some(space) = self.spaces.iter_mut().find(|space| space.id == id) else {
            return false;
        };
        if space.name != name {
            name.clone_into(&mut space.name);
            let showing = self
                .windows
                .iter()
                .filter(|(_, window)| window.space == id)
                .map(|(window, _)| *window);
            self.dirty.extend(showing);
        }
        true
    }

    /// A Space has a colour now, or none (025): the windows that show it say
    /// so. Whether there is such a Space.
    pub(crate) fn space_coloured(&mut self, id: SpaceId, colour: &str) -> bool {
        let Some(space) = self.spaces.iter_mut().find(|space| space.id == id) else {
            return false;
        };
        if space.colour != colour {
            colour.clone_into(&mut space.colour);
            let showing = self
                .windows
                .iter()
                .filter(|(_, window)| window.space == id)
                .map(|(window, _)| *window);
            self.dirty.extend(showing);
        }
        true
    }

    /// A Space has an icon now, or none (050): the windows that show it say
    /// so. Whether there is such a Space.
    pub(crate) fn space_iconed(&mut self, id: SpaceId, icon: &str) -> bool {
        let Some(space) = self.spaces.iter_mut().find(|space| space.id == id) else {
            return false;
        };
        if space.icon != icon {
            icon.clone_into(&mut space.icon);
            let showing = self
                .windows
                .iter()
                .filter(|(_, window)| window.space == id)
                .map(|(window, _)| *window);
            self.dirty.extend(showing);
        }
        true
    }

    /// A window shows another Space (024 §3): that Space's row, as it was
    /// left, or as the session kept it, or one empty tab. The row of the
    /// Space it showed stays as it is. The Space the window shows already
    /// changes nothing. (A Space that was put away, 061, is one the window
    /// has no row of: its row is made as the session kept it.) Refused with
    /// the code for a window, or a Space, that is not there.
    pub(crate) fn switch_space(
        &mut self,
        window_id: WindowId,
        space: SpaceId,
    ) -> Result<(), &'static str> {
        let window = self.windows.get(&window_id).ok_or("window.unknown")?;
        // A Quick window has no row, and no Space to switch (101): its tab
        // goes into its Space by MoveQuickWindow.
        if window.quick.is_some() {
            return Err("window.unknown");
        }
        // A private window has no Space to switch (037); and its row is no
        // Space that a window could be switched to.
        if self.is_private_space(window.space) {
            return Err("window.private");
        }
        let login_set = self
            .spaces
            .iter()
            .find(|stored| stored.id == space)
            .ok_or("space.unknown")?
            .login_set;
        if window.space == space {
            return Ok(());
        }
        let made = if window.rows.contains_key(&space) {
            None
        } else {
            Some(self.make_row(window_id, space, login_set).0)
        };
        let window = self.windows.get_mut(&window_id).ok_or("window.unknown")?;
        if let Some(row) = made {
            window.rows.insert(space, row);
        }
        window.space = space;
        if self
            .kept
            .as_ref()
            .and_then(|kept| kept.first())
            .and_then(|first| first.window)
            == Some(window_id)
        {
            self.start = (space, login_set);
        }
        self.dirty.insert(window_id);
        Ok(())
    }

    /// The Spaces that can be put away (061): of each kept window that is
    /// open (096), each that the window does not show, none of whose tabs
    /// has a web view, and none of whose tabs waits still for the state it
    /// was asked for as it was put to sleep (053).
    pub(crate) fn idle_spaces(&self) -> Vec<(WindowId, SpaceId)> {
        let open = self
            .kept
            .iter()
            .flatten()
            .filter_map(|kept| kept.window)
            .filter_map(|id| self.windows.get(&id).map(|window| (id, window)));
        open.flat_map(|(id, window)| {
            window
                .rows
                .iter()
                .filter(|(space, _)| **space != window.space)
                .filter(|(_, row)| {
                    row.tabs.iter().all(|tab| {
                        self.tabs
                            .get(tab)
                            .is_none_or(|tab| tab.web_view.is_none() && tab.sleeping_with.is_none())
                    })
                })
                .map(move |(space, _)| (id, *space))
        })
        .collect()
    }

    /// What a kept window keeps of a Space, as the model last said it
    /// ([`State::session`]): the window's key, and its tabs and Groups of
    /// the Space. `None` where no window is kept, or none of that Space.
    pub(crate) fn kept_of(
        &self,
        window: WindowId,
        space: SpaceId,
    ) -> Option<(u32, &[SavedTab], &[SavedGroup])> {
        let kept = self.kept_window(window)?;
        let tabs = kept.rows.get(&space)?;
        let groups = kept.groups.get(&space).map_or(&[][..], Vec::as_slice);
        Some((kept.key, tabs, groups))
    }

    /// Puts a Space away (061): its row goes from a kept window, and its tabs
    /// from the model, with the row's line of things to undo (044). What the
    /// window keeps of it stays, and is what its row is made from when it is
    /// shown again, as at a start. The states its tabs sleep on are the
    /// store's still: what is kept names them. Only of a Space
    /// [`State::idle_spaces`] names.
    pub(crate) fn put_away(&mut self, window: WindowId, space: SpaceId) {
        if self.kept_window(window).is_none() {
            return;
        }
        let Some(row) = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.remove(&space))
        else {
            return;
        };
        for id in row.tabs {
            self.tabs.remove(&id);
        }
    }

    /// The login set of a Space there is (089). A private window's row is no
    /// Space, and has none here.
    pub(crate) fn logins_of_space(&self, space: SpaceId) -> Option<LoginSetId> {
        self.spaces
            .iter()
            .find(|one| one.id == space)
            .map(|one| one.login_set)
    }

    /// The web views that are alive in a login set, in whichever Space and
    /// window (089), in the order they were made.
    pub(crate) fn web_views_in(&self, login_set: LoginSetId) -> Vec<WebViewId> {
        self.web_views
            .iter()
            .filter(|(_, tab)| {
                self.tabs
                    .get(tab)
                    .is_some_and(|tab| tab.login_set == login_set)
            })
            .map(|(web_view, _)| *web_view)
            .collect()
    }

    /// Whether a Space may be deleted (088 §3.1): its login set, and whether
    /// that is its own, which no other Space has. Refused with the code for
    /// a Space that is not there, or for the only one there is.
    pub(crate) fn deletable(&self, space: SpaceId) -> Result<(LoginSetId, bool), &'static str> {
        let login_set = self
            .spaces
            .iter()
            .find(|one| one.id == space)
            .ok_or("space.unknown")?
            .login_set;
        if self.spaces.len() < 2 {
            return Err("space.only");
        }
        let have_it = self
            .spaces
            .iter()
            .filter(|one| one.login_set == login_set)
            .count();
        Ok((login_set, have_it == 1))
    }

    /// Deletes a Space (088 §3). Each window that shows it shows the one
    /// before it in the list from now on, or the one after where it was
    /// the first; its row goes from every window that has one, and its tabs
    /// from the model, with the states they were kept by; and nothing that
    /// is kept by Space is kept of it. Where its login set is its own, what
    /// is kept here by login set goes too. `None`, with nothing changed,
    /// for a Space that may not be deleted ([`State::deletable`]).
    pub(crate) fn delete_space(&mut self, space: SpaceId) -> Option<SpaceGone> {
        let (login_set, own) = self.deletable(space).ok()?;
        let at = self.spaces.iter().position(|one| one.id == space)?;
        let beside = self.spaces.get(if at == 0 { 1 } else { at - 1 })?;
        let (beside, beside_logins) = (beside.id, beside.login_set);
        // A Quick window of it ends (101), and a Preview in it closes (100):
        // their web views go with its tabs', before the engines' stores of
        // its logins are asked to go.
        let mut web_views = Vec::new();
        let quick: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, window)| window.quick.is_some() && window.space == space)
            .map(|(id, _)| *id)
            .collect();
        for window in quick {
            web_views.extend(self.end_quick_window(window));
        }
        let previews: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, window)| {
                window.preview.as_ref().is_some_and(|preview| {
                    self.tabs
                        .get(&preview.tab)
                        .is_some_and(|tab| tab.space == space)
                })
            })
            .map(|(id, _)| *id)
            .collect();
        for window in previews {
            web_views.extend(self.close_preview(window).flatten());
        }
        // The windows that show it are shown another before anything of it
        // goes: no window shows a row that is going.
        let showing: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, window)| window.space == space)
            .map(|(id, _)| *id)
            .collect();
        for window in showing {
            let _ = self.switch_space(window, beside);
        }
        // A window opened when there is none opens with a Space there is.
        if self.start.0 == space {
            self.start = (beside, beside_logins);
        }
        let rows: Vec<Row> = self
            .windows
            .values_mut()
            .filter_map(|window| window.rows.remove(&space))
            .collect();
        for tab in rows.into_iter().flat_map(|row| row.tabs) {
            let Some(tab) = self.tabs.remove(&tab) else {
                continue;
            };
            self.states_to_drop.extend(tab.kept);
            if let Some(web_view) = tab.web_view {
                self.web_views.remove(&web_view);
                web_views.push(web_view);
            }
        }
        self.spaces.remove(at);
        for kept in self.kept.iter_mut().flatten() {
            kept.rows.remove(&space);
            kept.groups.remove(&space);
            if kept.shown == Some(space) {
                kept.shown = Some(beside);
            }
        }
        self.unshown.remove(&space);
        self.closed_tabs.remove(&space);
        self.tidy_after.remove(&space);
        self.guard.spaces.remove(&space);
        if own {
            self.guard.sites.remove(&login_set);
            self.exceptions.retain(|(of, _)| *of != login_set);
            self.in_the_clear.retain(|(of, _)| *of != login_set);
            self.icons.forget(login_set);
            self.downloads_active.remove(&login_set);
        }
        Some(SpaceGone {
            web_views,
            login_set: own.then_some(login_set),
        })
    }

    /// The tabs in sight that are asleep, and where each was (009): each is
    /// to be loaded now, and is asleep no longer. The tab in front of what
    /// a window shows is never left asleep, nor one that is shown beside it
    /// (084); one in front of a Space that is not shown sleeps on until it
    /// is.
    pub(crate) fn tabs_to_wake(&mut self) -> Vec<(TabId, Address, Option<i64>)> {
        self.in_sight()
            .into_iter()
            .filter_map(|id| {
                let tab = self.tabs.get_mut(&id)?;
                if !tab.asleep {
                    return None;
                }
                tab.asleep = false;
                // With its kept state, where it has one (051): it wakes from it.
                Some((id, tab.pending.clone()?, tab.kept))
            })
            .collect()
    }

    /// The tabs that have left the front since this was last asked (051):
    /// each was a tab its window showed (the one in front, or one shown
    /// beside it, 084), is so no longer, and is at rest
    /// on a page of the web's in a web view of its own. A Site is none of them (it
    /// sleeps at its home, 039), nor a private window's tab, of which
    /// nothing is written (037), nor one whose list may hold what was asked
    /// to be forgotten. With each: its web view, how many pages it has
    /// committed, and the engine its state will be of.
    pub(crate) fn left_the_front(&mut self) -> Vec<(TabId, WebViewId, u64, i32)> {
        let now: BTreeMap<WindowId, Vec<TabId>> = self
            .windows
            .iter()
            .filter_map(|(id, window)| window.shown().map(|row| (*id, shown_together(row))))
            .collect();
        let before = std::mem::replace(&mut self.was_front, now);
        let left: Vec<TabId> = before
            .into_iter()
            .flat_map(|(window, tabs)| {
                let still = self.was_front.get(&window);
                tabs.into_iter()
                    .filter(|tab| !still.is_some_and(|still| still.contains(tab)))
                    .collect::<Vec<TabId>>()
            })
            .collect();
        // Its time out of sight begins now (053), however long it was out of
        // sight before it was last seen: a tab that was in front between two
        // looks has been looked at.
        for id in &left {
            if let Some(tab) = self.tabs.get_mut(id) {
                tab.idle = 0;
                self.alive.turns += 1;
                tab.out_since = self.alive.turns;
            }
        }
        left.into_iter()
            .filter_map(|id| {
                let tab = self.tabs.get(&id)?;
                let web = tab
                    .committed
                    .as_ref()
                    .is_some_and(|at| matches!(at.scheme(), "http" | "https"));
                // At rest on the page it has: a tab that is on its way
                // somewhere, or whose load failed, is shown where it was
                // going, and its web view's state is of where it was.
                let kept = tab.site.is_none()
                    && web
                    && !tab.is_withheld()
                    && !tab.asleep
                    && tab.pending.is_none()
                    && !self.is_private(tab.login_set);
                kept.then_some((id, tab.web_view?, tab.commits, tab.engine as i32))
            })
            .collect()
    }

    /// Whether a look for tabs to put to sleep has anything to look at
    /// (053): a tab with a web view that is out of sight, and of no private
    /// window.
    pub(crate) fn could_sleep(&self) -> bool {
        let in_sight = self.in_sight();
        self.tabs.iter().any(|(id, tab)| {
            tab.web_view.is_some() && !in_sight.contains(id) && !self.is_private(tab.login_set)
        })
    }

    /// The tabs that are in sight: each the one in front of the row its
    /// window shows, or one that is shown beside it (084), or over it
    /// (100); and each Quick window's (101).
    fn in_sight(&self) -> BTreeSet<TabId> {
        self.windows.values().flat_map(in_sight_in).collect()
    }

    /// A look for tabs to put to sleep (053). A tab that is out of sight,
    /// has a web view and no reason to be awake (052), and is of no private
    /// window (037), has been so a look longer; one that is in sight, or has
    /// a reason, starts again. At `after` looks it is put to sleep: it has
    /// no web view from now, and says the address and the title it had. The
    /// web views to let go, each with whether its state is to be asked for
    /// first: of a tab at rest on its page, that is no Site and has nothing
    /// forgotten in its list.
    pub(crate) fn sleepers(&mut self, after: u32) -> Vec<Sleeper> {
        let in_sight = self.in_sight();
        let ids: Vec<TabId> = self.tabs.keys().copied().collect();
        let mut due = Vec::new();
        for id in ids {
            let stays = match self.tabs.get(&id) {
                Some(tab) if tab.web_view.is_some() => self.stays_awake(id, tab, &in_sight),
                _ => continue,
            };
            let Some(tab) = self.tabs.get_mut(&id) else {
                continue;
            };
            if stays {
                tab.idle = 0;
                continue;
            }
            tab.idle = tab.idle.saturating_add(1);
            if tab.idle < after {
                continue;
            }
            match self.put_to_sleep(id) {
                Some(sleeper) => due.push(sleeper),
                // Nothing of the web's to wake to: it is left as it is.
                None => {
                    if let Some(tab) = self.tabs.get_mut(&id) {
                        tab.idle = 0;
                    }
                }
            }
        }
        due
    }

    /// Whether a tab is one that is not put to sleep, by the time (053) or
    /// by the limit (054): it is in sight, it has a reason to be awake
    /// (052), or it is of a private window (037).
    fn stays_awake(&self, id: TabId, tab: &Tab, in_sight: &BTreeSet<TabId>) -> bool {
        in_sight.contains(&id) || !tab.keeps_awake().is_empty() || self.is_private(tab.login_set)
    }

    /// Puts a tab to sleep where it is (053): it has no web view from now,
    /// and says the address and the title it had. The web view to let go,
    /// with whether its state is to be asked for first: of a tab at rest on
    /// its page, that is no Site and has nothing forgotten in its list.
    /// `None`, and nothing done, for a tab that has no web view, or nothing
    /// of the web's to wake to.
    fn put_to_sleep(&mut self, id: TabId) -> Option<Sleeper> {
        let tab = self.tabs.get_mut(&id)?;
        let web_view = tab.web_view?;
        let at_rest = tab.pending.is_none()
            && tab
                .committed
                .as_ref()
                .is_some_and(|at| matches!(at.scheme(), "http" | "https"));
        let ask_state = tab.site.is_none() && at_rest && !tab.is_withheld();
        let mut asleep = tab.asleep_here()?;
        asleep.sleeping_with = ask_state.then_some(web_view);
        let (window, engine) = (tab.window, tab.engine as i32);
        self.web_views.remove(&web_view);
        self.tabs.insert(id, Box::new(asleep));
        self.dirty.insert(window);
        Some(Sleeper {
            tab: id,
            web_view,
            ask_state,
            engine,
        })
    }

    /// A look at the limit of live tabs (054): with more tabs alive than
    /// `limit`, the ones that have been out of sight the longest are put to
    /// sleep, down to the limit, as the time puts a tab to sleep (053). A
    /// tab that would not be put to sleep by the time is not by the limit:
    /// one in sight, one with a reason to be awake, a private window's. Nor
    /// are the tabs that came alive last. With nobody to put to sleep, the
    /// limit is passed. The web views to let go.
    pub(crate) fn over_the_limit(&mut self, limit: usize) -> Vec<Sleeper> {
        let alive: BTreeSet<WebViewId> =
            self.tabs.values().filter_map(|tab| tab.web_view).collect();
        let came: BTreeSet<WebViewId> = alive.difference(&self.alive.before).copied().collect();
        if !came.is_empty() {
            // A tab that comes alive behind has been out of sight since now.
            for tab in self.tabs.values_mut() {
                if tab
                    .web_view
                    .is_some_and(|web_view| came.contains(&web_view))
                {
                    self.alive.turns += 1;
                    tab.out_since = self.alive.turns;
                }
            }
            self.alive.newest = came;
        }
        let over = alive.len().saturating_sub(limit);
        self.alive.before = alive;
        if over == 0 {
            return Vec::new();
        }
        let in_sight = self.in_sight();
        let mut may: Vec<(u64, TabId)> = self
            .tabs
            .iter()
            .filter(|(id, tab)| {
                tab.web_view
                    .is_some_and(|web_view| !self.alive.newest.contains(&web_view))
                    && !self.stays_awake(**id, tab, &in_sight)
            })
            .map(|(id, tab)| (tab.out_since, *id))
            .collect();
        may.sort_unstable();
        let mut due = Vec::new();
        for (_, id) in may {
            if due.len() == over {
                break;
            }
            // One with nothing of the web's to wake to is left as it is,
            // and the next is looked at in its place.
            if let Some(sleeper) = self.put_to_sleep(id) {
                due.push(sleeper);
            }
        }
        due
    }

    /// The system is short of memory (055): every tab that is out of sight,
    /// has a web view and no reason to be awake (052), and is of no private
    /// window (037), is put to sleep now, as the time puts one to sleep
    /// (053): however short a time it has been out of sight, however few
    /// tabs are alive, and whether or not it has just come alive (054). When
    /// the system is `very` short, a tab whose only reason is that it is on
    /// its way sleeps too. The web views to let go.
    pub(crate) fn short_of_memory(&mut self, very: bool) -> Vec<Sleeper> {
        let in_sight = self.in_sight();
        let giving: Vec<TabId> = self
            .tabs
            .iter()
            .filter(|(id, tab)| {
                tab.web_view.is_some()
                    && !in_sight.contains(id)
                    && !self.is_private(tab.login_set)
                    && tab.gives_way(very)
            })
            .map(|(id, _)| *id)
            .collect();
        // One with nothing of the web's to wake to is left as it is.
        giving
            .into_iter()
            .filter_map(|id| self.put_to_sleep(id))
            .collect()
    }

    /// What is awake (056): every tab that has a web view, for the window
    /// that asks. By window, the asking one first and the others in the
    /// order they were opened; within a window by Space, the one it shows
    /// first and then the others in the Spaces' own order; within a Space,
    /// in the row's order. A private window's tabs are named to that window
    /// alone (037): to another they are counted. With how many tabs are
    /// asleep. `None` when there is no such window.
    pub(crate) fn awake(&self, asking: WindowId) -> Option<AwakePage> {
        self.windows.get(&asking)?;
        let in_sight = self.in_sight();
        let mut page = AwakePage::default();
        let others = self.windows.keys().copied().filter(|id| *id != asking);
        for id in std::iter::once(asking).chain(others) {
            let Some(window) = self.windows.get(&id) else {
                continue;
            };
            let private = self.is_private_space(window.space);
            let behind = self
                .spaces
                .iter()
                .map(|space| space.id)
                .filter(|space| *space != window.space);
            for space in std::iter::once(window.space).chain(behind) {
                let Some(row) = window.rows.get(&space) else {
                    continue;
                };
                let name = self
                    .spaces
                    .iter()
                    .find(|known| known.id == space)
                    .map_or_else(String::new, |known| known.name.clone());
                for tab_id in &row.tabs {
                    let Some(tab) = self.tabs.get(tab_id).filter(|tab| tab.web_view.is_some())
                    else {
                        continue;
                    };
                    if private && id != asking {
                        page.private_tabs = page.private_tabs.saturating_add(1);
                        continue;
                    }
                    let summary = tab.summary(*tab_id);
                    page.tabs.push(AwakeTab {
                        tab_id: tab_id.get(),
                        window_id: id.0,
                        space_id: space.0,
                        space_name: name.clone(),
                        title: summary.title,
                        host: summary.host,
                        in_sight: in_sight.contains(tab_id),
                        keeps_awake: summary.keeps_awake,
                        kept: summary.kept,
                        // Neither engine built here says what a web view uses.
                        memory_bytes: 0,
                        private_window: private,
                    });
                }
            }
        }
        page.asleep = u32::try_from(self.asleep()).unwrap_or(u32::MAX);
        Some(page)
    }

    /// How many tabs are asleep (056): the ones in the rows windows have,
    /// and the ones each kept window keeps of Spaces it has not shown in this
    /// run (009, 096), which are nowhere but in the store until it does; a
    /// kept window that waits for a window has shown none. An empty tab is
    /// not asleep: it has nothing to wake to.
    fn asleep(&self) -> usize {
        let here = self.tabs.values().filter(|tab| tab.asleep).count();
        let kept: usize = self
            .kept
            .iter()
            .flatten()
            .map(|kept| {
                let shown: BTreeSet<SpaceId> = kept
                    .window
                    .and_then(|window| self.windows.get(&window))
                    .map(|window| window.rows.keys().copied().collect())
                    .unwrap_or_default();
                kept.rows
                    .iter()
                    .filter(|(space, _)| !shown.contains(space))
                    .map(|(_, tabs)| tabs.iter().filter(|tab| !tab.url.is_empty()).count())
                    .sum::<usize>()
            })
            .sum();
        here.saturating_add(kept)
    }

    /// The state of a tab that was put to sleep has arrived (053), kept in
    /// the store as `id`; or, with `None`, the shell had none to give. It is
    /// the tab's while the tab is asleep still, out of that web view. What
    /// is to be dropped from the store: the state the tab had; or the new
    /// one, when the tab was woken before it came. And the state the tab
    /// sleeps on now, when it sleeps still: a picture of its page is kept
    /// with that one (059).
    pub(crate) fn sleeper_state_kept(
        &mut self,
        tab: TabId,
        web_view: WebViewId,
        id: Option<i64>,
    ) -> (Vec<i64>, Option<i64>) {
        let waiting = self
            .tabs
            .get_mut(&tab)
            .filter(|tab| tab.asleep && tab.sleeping_with == Some(web_view));
        let Some(tab) = waiting else {
            return (id.into_iter().collect(), None);
        };
        tab.sleeping_with = None;
        let unwanted = match id {
            Some(id) => tab.kept.replace(id).into_iter().collect(),
            // The one it had from when it left the front is of the same
            // page: with none given now, it is the tab's still.
            None => Vec::new(),
        };
        (unwanted, tab.kept)
    }

    /// A tab that has just been woken is shown with this picture where its
    /// page will be (059), until its page arrives. (Its window is to be told
    /// already: the tab was sent on its way a moment ago.)
    pub(crate) fn wakes_with(&mut self, tab: TabId, picture: PagePicture) {
        if let Some(tab) = self.tabs.get_mut(&tab) {
            tab.waking = Some(Rc::new(picture));
        }
    }

    /// The picture of that number (059), while some tab is shown with it.
    pub(crate) fn picture(&self, number: u64) -> Option<PagePicture> {
        self.tabs
            .values()
            .filter_map(|tab| tab.waking.as_deref())
            .find(|picture| picture.picture_id == number)
            .cloned()
    }

    /// A tab's state was kept in the store as `id`; or, with `None`, there
    /// was none to keep (051). What is to be dropped from the store: the
    /// state the tab had; or the new one, when the tab is gone, has another
    /// web view, or has gone on to another page, or been sent to one, or
    /// become a Site, or had its history forgotten, since it was asked.
    pub(crate) fn state_kept(
        &mut self,
        tab: TabId,
        web_view: WebViewId,
        commits: u64,
        id: Option<i64>,
    ) -> Vec<i64> {
        let asked = self.tabs.get_mut(&tab).filter(|tab| {
            tab.web_view == Some(web_view)
                && tab.commits == commits
                && tab.pending.is_none()
                && tab.site.is_none()
                && !tab.is_withheld()
        });
        match asked {
            Some(tab) => std::mem::replace(&mut tab.kept, id).into_iter().collect(),
            None => id.into_iter().collect(),
        }
    }

    /// The kept states that are wanted no longer (051), once.
    pub(crate) fn take_states_to_drop(&mut self) -> Vec<i64> {
        std::mem::take(&mut self.states_to_drop)
    }

    /// The session as it now is (009, 024, 096): what is kept of each kept
    /// window, in order, the tabs of every Space a window has shown in this
    /// run worked out anew, and what was kept of the others; and the keys
    /// of the kept windows the store has still to forget. `None` where
    /// nothing is kept.
    pub(crate) fn session(&mut self) -> Option<Session> {
        let open: Vec<WindowId> = self
            .kept
            .as_ref()?
            .iter()
            .filter_map(|kept| kept.window)
            .collect();
        for window in open {
            self.keep_rows_of(window);
        }
        let windows = self
            .kept
            .as_ref()?
            .iter()
            .map(|kept| WindowKept {
                key: kept.key,
                shown: kept.shown,
                rows: kept.rows.clone(),
                groups: kept.groups.clone(),
            })
            .collect();
        Some(Session {
            windows,
            forgotten: self.forgotten.iter().copied().collect(),
        })
    }

    /// The store has forgotten a kept window (096).
    pub(crate) fn window_forgotten(&mut self, key: u32) {
        self.forgotten.remove(&key);
    }

    /// Works out anew what is kept of an open window (096): the Space it
    /// shows, and the tabs and the Groups of each Space it has shown in this
    /// run. A Space it has not shown keeps what was kept of it.
    fn keep_rows_of(&mut self, window: WindowId) {
        let Some((shown, rows, groups)) = self.rows_of(window) else {
            return;
        };
        if let Some(kept) = self
            .kept
            .as_mut()
            .and_then(|kept| kept.iter_mut().find(|kept| kept.window == Some(window)))
        {
            kept.shown = Some(shown);
            kept.rows.extend(rows);
            kept.groups.extend(groups);
        }
    }

    /// An open window's rows as they are kept (009): the Space it shows, and
    /// the tabs and the Groups of each Space it has shown in this run.
    #[allow(
        clippy::type_complexity,
        reason = "a tuple of what is kept, spelt out once"
    )]
    fn rows_of(
        &mut self,
        window: WindowId,
    ) -> Option<(
        SpaceId,
        BTreeMap<SpaceId, Vec<SavedTab>>,
        BTreeMap<SpaceId, Vec<SavedGroup>>,
    )> {
        let window = self.windows.get(&window)?;
        let shown = window.space;
        /// A row as the session is made from it.
        struct Listed {
            space: SpaceId,
            front: TabId,
            ids: Vec<TabId>,
            groups: Vec<Group>,
            splits: Vec<Split>,
        }
        let listed: Vec<Listed> = window
            .rows
            .iter()
            .map(|(space, row)| Listed {
                space: *space,
                front: row.front,
                ids: row.tabs.clone(),
                groups: row.groups.clone(),
                splits: row.splits.clone(),
            })
            .collect();
        let mut rows = BTreeMap::new();
        let mut groups = BTreeMap::new();
        for Listed {
            space,
            front,
            ids,
            groups: row_groups,
            splits: row_splits,
        } in listed
        {
            // The split each tab is of (084), by its place among the row's,
            // and the tab's place in it: each counted from one; and its share
            // of the split's width (092).
            let together: BTreeMap<TabId, (u32, u32, u32)> = row_splits
                .iter()
                .zip(1_u32..)
                .flat_map(|(split, number)| {
                    split
                        .tabs
                        .iter()
                        .zip(split.shares.iter().copied().chain(std::iter::repeat(0)))
                        .zip(1_u32..)
                        .map(move |((tab, share), place)| (*tab, (number, place, share)))
                })
                .collect();
            let tabs: Vec<SavedTab> = ids
                .into_iter()
                .filter_map(|id| {
                    let tab = self.tabs.get_mut(&id)?;
                    let mut saved = tab.saved(id == front);
                    // A Site's Group by its place among the row's, from one.
                    saved.group = tab
                        .group
                        .and_then(|group| row_groups.iter().position(|one| one.id == group))
                        .and_then(|place| u32::try_from(place + 1).ok())
                        .unwrap_or(0);
                    saved.favourite = tab.favourite;
                    (saved.split, saved.split_place, saved.split_share) =
                        together.get(&id).copied().unwrap_or((0, 0, 0));
                    Some(saved)
                })
                .collect();
            rows.insert(space, tabs);
            groups.insert(
                space,
                row_groups
                    .into_iter()
                    .map(|group| SavedGroup {
                        name: group.name,
                        colour: group.colour,
                        shut: group.shut,
                    })
                    .collect::<Vec<_>>(),
            );
        }
        Some((shown, rows, groups))
    }

    /// Closes a window. The web views to destroy, or `None` when there is no
    /// such window.
    pub(crate) fn close_window(&mut self, window: WindowId) -> Option<Vec<WebViewId>> {
        // A kept window closed while another is open is kept no longer, and
        // its tabs go (096); the last open keeps its tabs, as the one window
        // with the session did (009), and they keep their states (051): they
        // wait for the next window opened, in this run or the next.
        let others = self.kept.as_ref().is_some_and(|kept| {
            kept.iter()
                .any(|kept| kept.window.is_some_and(|other| other != window))
        });
        // What it keeps is as it was last written: every change is.
        let kept_by_the_session = self.kept_window(window).is_some() && !others;
        if let Some(kept) = self.kept.as_mut()
            && let Some(at) = kept.iter().position(|kept| kept.window == Some(window))
        {
            if kept_by_the_session {
                if let Some(waits) = kept.get_mut(at) {
                    waits.window = None;
                }
            } else {
                let gone = kept.remove(at);
                self.forgotten.insert(gone.key);
            }
        }
        let closing = self.windows.remove(&window)?;
        let closing_space = closing.space;
        let mut web_views = Vec::new();
        // Its Preview, which is in no row (100).
        if let Some(preview) = &closing.preview {
            web_views.extend(self.drop_preview_tab(preview.tab));
        }
        // A Quick window's tab, which is in no row either (101); and the
        // Quick windows its page opened that no shell has drawn, which
        // nothing would ever close.
        if let Some(quick) = &closing.quick {
            // Where its tab has gone to a window's row already, it is that
            // window's now.
            if self
                .tabs
                .get(&quick.tab)
                .is_some_and(|tab| tab.window == window)
            {
                web_views.extend(self.drop_preview_tab(quick.tab));
            }
            for opened in &quick.opened {
                web_views.extend(self.close_window(*opened).into_iter().flatten());
            }
        }
        // The tabs of every Space it has shown, not only the one it shows.
        for tab in closing.rows.into_values().flat_map(|row| row.tabs) {
            let Some(tab) = self.tabs.remove(&tab) else {
                continue;
            };
            if !kept_by_the_session {
                self.states_to_drop.extend(tab.kept);
            }
            if let Some(web_view) = tab.web_view {
                self.web_views.remove(&web_view);
                web_views.push(web_view);
            }
        }
        self.dirty.remove(&window);
        self.closed.push(window);
        // A private window's row goes with it (037), and what was kept of
        // its login set here: the certificates gone on past, the count of
        // its downloads.
        if let Some(at) = self
            .private
            .iter()
            .position(|space| space.id == closing_space)
        {
            let login_set = self.private.remove(at).login_set;
            self.exceptions.retain(|(of, _)| *of != login_set);
            self.in_the_clear.retain(|(of, _)| *of != login_set);
            self.icons.forget(login_set);
            self.downloads_active.remove(&login_set);
        }
        Some(web_views)
    }

    /// The tab in front in a window, in the Space it shows. `None` when
    /// there is no such window.
    pub(crate) fn front_tab(&self, window_id: WindowId) -> Option<TabId> {
        self.windows
            .get(&window_id)
            .and_then(Window::shown)
            .map(|row| row.front)
    }

    /// Opens an empty tab in a window, in the Space it shows: after `after`
    /// when that is one of the tabs shown, at the end otherwise; in front
    /// unless `background`. `None` when there is no such window.
    pub(crate) fn open_tab(
        &mut self,
        window_id: WindowId,
        after: Option<TabId>,
        background: bool,
    ) -> Option<TabId> {
        let window = self.windows.get_mut(&window_id)?;
        let space = window.space;
        // The Space the window shows; or, for a private window, its own row.
        let login_set = self
            .spaces
            .iter()
            .chain(&self.private)
            .find(|s| s.id == space)?
            .login_set;
        let row = window.rows.get_mut(&space)?;
        let tab = TabId(self.ids.mint());
        let place = after
            .and_then(|after| row.tabs.iter().position(|id| *id == after))
            .map_or(row.tabs.len(), |index| index + 1)
            .max(sites_in(&self.tabs, row));
        row.tabs.insert(place, tab);
        if !background {
            row.front = tab;
        }
        self.tabs.insert(
            tab,
            Box::new(Tab::new(window_id, space, self.engine, login_set)),
        );
        self.dirty.insert(window_id);
        Some(tab)
    }

    /// Closes a tab. Its web view to destroy, if it had one; or `None` when
    /// there is no such tab.
    ///
    /// When the tab was in front, the one after it comes forward, or the one
    /// before it when it was the last. A row always has a tab: an empty one
    /// takes the place of its only tab, in the Space that one was in.
    pub(crate) fn close_tab(&mut self, tab_id: TabId) -> Option<Option<WebViewId>> {
        // A Preview's tab is in no row (100): closing it is closing the
        // Preview.
        if let Some(window) = self.window_of_preview(tab_id) {
            return self.close_preview(window);
        }
        if self.tabs.get(&tab_id)?.site.is_some() {
            return self.sleep_site(tab_id);
        }
        let tab = self.tabs.remove(&tab_id)?;
        // Its state goes with it (051).
        self.states_to_drop.extend(tab.kept);
        if let Some(web_view) = tab.web_view {
            self.web_views.remove(&web_view);
        }
        self.leave_row(tab_id, &tab);
        Some(tab.web_view)
    }

    /// Moves a tab to another Space's row in its window (090 §3): out of the
    /// row it is in, as a closed tab leaves it, and to the end of its part
    /// of the other row, which is made first where the window has not shown
    /// that Space. With the same logins the tab goes as it is, its page with
    /// it. With other logins it arrives asleep where it was (a Site, at its
    /// home), with nothing of its page: the web view its page had is said,
    /// to be destroyed, and the state that was kept for it is dropped. A
    /// Site arrives in no Group, and no Favourite. It is not in front
    /// there, but where it takes the place of the empty tab a row was left
    /// with. Moved to the Space it is in, nothing changes. Or the code to refuse with: for a tab there is
    /// none of, a private window's tab, and a Space there is none of.
    pub(crate) fn move_tab_to_space(
        &mut self,
        tab_id: TabId,
        to: SpaceId,
    ) -> Result<Option<WebViewId>, &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let (window, from) = (tab.window, tab.space);
        if self.is_private_space(from) {
            return Err("tab.private");
        }
        let logins = self.logins_of_space(to).ok_or("space.unknown")?;
        if from == to {
            return Ok(None);
        }
        let has_row = self
            .windows
            .get(&window)
            .is_some_and(|found| found.rows.contains_key(&to));
        if !has_row {
            let row = self.make_row(window, to, logins).0;
            if let Some(found) = self.windows.get_mut(&window) {
                found.rows.insert(to, row);
            }
        }
        let mut tab = self.tabs.remove(&tab_id).ok_or("tab.unknown")?;
        self.leave_row(tab_id, &tab);
        let mut web_view = None;
        if tab.login_set != logins {
            // Nothing of its page comes: it was another account's.
            web_view = tab.web_view;
            if let Some(gone) = web_view {
                self.web_views.remove(&gone);
            }
            // Nor the state that was kept of it (051): the tab has none.
            self.states_to_drop.extend(tab.kept.take());
            let mut arrived = tab
                .asleep_here()
                .unwrap_or_else(|| Tab::new(window, to, tab.engine, logins));
            arrived.login_set = logins;
            *tab = arrived;
        }
        tab.space = to;
        // A Group is its Space's, and a Favourite one of its row's (041, 042).
        tab.group = None;
        tab.favourite = false;
        // Its time out of sight (049) begins in the row it is now in.
        tab.shown_at = None;
        self.tabs.insert(tab_id, tab);
        if let Some(row) = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&to))
        {
            // Where the row's only tab is the empty one that was put there
            // when its last tab left, the tab takes its place, as a tab that
            // is brought back does (033): and is then the one in front.
            if only_a_stand_in(&self.tabs, row) {
                for gone in row.tabs.drain(..) {
                    self.tabs.remove(&gone);
                }
                row.front = tab_id;
            }
            row.tabs.push(tab_id);
            arrange(&self.tabs, row);
        }
        Ok(web_view)
    }

    /// Moves a tab to another window (097): to the row of the Space that
    /// window shows, at `place` where one is named, as a move in that row
    /// puts it (045), and otherwise at the end of its own part. What goes
    /// with it is as for a tab moved to another Space (090): with the same
    /// logins its page, alive; with other logins nothing of its page, and it
    /// is asleep at the address it showed. It is the tab in front where it
    /// arrives; the row it left shows what closing it would have left. The
    /// web view to destroy, where the logins differ; or the code to refuse
    /// with, for a tab or a window there is none of, a private window's tab
    /// or a move into a private window, and a place that is not of that row.
    pub(crate) fn move_tab_to_window(
        &mut self,
        tab_id: TabId,
        to_window: WindowId,
        place: Option<MoveTo>,
    ) -> Result<Option<WebViewId>, &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let from_window = tab.window;
        if self.is_private_space(tab.space) {
            return Err("tab.private");
        }
        let target = self.windows.get(&to_window).ok_or("window.unknown")?;
        let to = target.space;
        if self.is_private_space(to) {
            return Err("tab.private");
        }
        if from_window == to_window {
            return Ok(None);
        }
        let logins = self.logins_of_space(to).ok_or("window.unknown")?;
        // A place named is of that row: looked at before anything moves.
        let row = target.rows.get(&to).ok_or("window.unknown")?;
        match place {
            Some(MoveTo::Before(other)) if !row.tabs.contains(&other) => {
                return Err("move.other_row");
            }
            Some(MoveTo::EndOfGroup(group)) if !row.groups.iter().any(|one| one.id == group) => {
                return Err("group.unknown");
            }
            _ => {}
        }
        let mut tab = self.tabs.remove(&tab_id).ok_or("tab.unknown")?;
        self.leave_row(tab_id, &tab);
        let mut web_view = None;
        if tab.login_set != logins {
            // Nothing of its page comes: it was another account's.
            web_view = tab.web_view;
            if let Some(gone) = web_view {
                self.web_views.remove(&gone);
            }
            // Nor the state that was kept of it (051): the tab has none.
            self.states_to_drop.extend(tab.kept.take());
            let mut arrived = tab
                .asleep_here()
                .unwrap_or_else(|| Tab::new(to_window, to, tab.engine, logins));
            arrived.login_set = logins;
            *tab = arrived;
        }
        tab.window = to_window;
        tab.space = to;
        // A Group and the Favourites are a row's own (041, 042); and the tab
        // that opened it is of the window it left.
        tab.group = None;
        tab.favourite = false;
        tab.opener = None;
        // Its time out of sight (049) begins in the row it is now in.
        tab.shown_at = None;
        self.tabs.insert(tab_id, tab);
        if let Some(row) = self
            .windows
            .get_mut(&to_window)
            .and_then(|found| found.rows.get_mut(&to))
        {
            // Where the row's only tab is the empty one that was put there
            // when its last tab left, the tab takes its place (033).
            if only_a_stand_in(&self.tabs, row) {
                for gone in row.tabs.drain(..) {
                    self.tabs.remove(&gone);
                }
            }
            row.tabs.push(tab_id);
            arrange(&self.tabs, row);
            row.front = tab_id;
        }
        // Where it was let go, as a move in the row puts it and makes it what
        // the place makes it; what it cannot be there leaves it where it is.
        if let Some(place) = place {
            let _ = self.move_tab(tab_id, place);
        }
        self.dirty.insert(from_window);
        self.dirty.insert(to_window);
        Ok(web_view)
    }

    /// Opens a window with a tab of another (097): one more kept window
    /// (096), and no kept window that waits, which is another window's. It
    /// shows the tab's Space, and the tab is its only tab and in front, with
    /// its page as it was: the same logins. Its id, and the tab; or the code
    /// to refuse with, for a tab there is none of and a private window's tab.
    pub(crate) fn open_window_with(&mut self, tab_id: TabId) -> Result<WindowId, &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let space = tab.space;
        if self.is_private_space(space) {
            return Err("tab.private");
        }
        let window = WindowId(self.ids.mint());
        if let Some(kept) = self.kept.as_mut() {
            let key = kept
                .iter()
                .map(|kept| kept.key)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            kept.push(KeptWindow {
                key,
                window: Some(window),
                shown: Some(space),
                ..KeptWindow::default()
            });
        }
        let row = Row {
            tabs: Vec::new(),
            front: tab_id,
            groups: Vec::new(),
            arrangements: Vec::new(),
            splits: Vec::new(),
        };
        let layout = self.layout;
        self.windows.insert(
            window,
            Window {
                space,
                rows: BTreeMap::from([(space, row)]),
                layout,
                preview: None,
                quick: None,
                printing: None,
            },
        );
        self.move_tab_to_window(tab_id, window, None)?;
        Ok(window)
    }

    /// Takes a tab out of the row it is in: one that is closed, or is moved to
    /// another Space (090). It is of the model no more, or not of this row;
    /// what the row then shows in front is what follows.
    fn leave_row(&mut self, tab_id: TabId, tab: &Tab) {
        let row = self
            .windows
            .get_mut(&tab.window)
            .and_then(|window| window.rows.get_mut(&tab.space));
        if let Some(row) = row {
            let index = row.tabs.iter().position(|id| *id == tab_id);
            row.tabs.retain(|id| *id != tab_id);
            // It is shown with nothing any more (084): a split of two ends.
            let beside = leave_split(row, tab_id);
            if row.tabs.is_empty() {
                let fresh = TabId(self.ids.mint());
                let mut stand_in = Tab::new(tab.window, tab.space, self.engine, tab.login_set);
                stand_in.stands_in = true;
                self.tabs.insert(fresh, Box::new(stand_in));
                row.tabs.push(fresh);
                row.front = fresh;
            } else if row.front == tab_id {
                // To the tab it was shown beside (084 D7): the page that is
                // left is the one the person is looking at. Otherwise
                // back to the tab whose page opened it, when that is still
                // here. Otherwise what was after it, which is now where it
                // was; past the end, the last. Only among the tabs that are
                // shown: a Site out of the way in a Group that is shut is
                // not brought out by another tab's closing (041). When
                // nothing is shown, an empty tab is opened, as for a row
                // with no tab left.
                let opener = tab.opener.filter(|opener| row.tabs.contains(opener));
                let index = index.unwrap_or(0);
                let shown = |id: &&TabId| !is_hidden(&self.tabs, row, **id);
                let next = row.tabs[index.min(row.tabs.len())..]
                    .iter()
                    .find(shown)
                    .or_else(|| {
                        row.tabs[..index.min(row.tabs.len())]
                            .iter()
                            .rev()
                            .find(shown)
                    })
                    .copied();
                match beside.or(opener).or(next) {
                    Some(next) => row.front = next,
                    None => {
                        let fresh = TabId(self.ids.mint());
                        self.tabs.insert(
                            fresh,
                            Box::new(Tab::new(tab.window, tab.space, self.engine, tab.login_set)),
                        );
                        row.tabs.push(fresh);
                        row.front = fresh;
                    }
                }
            }
            self.dirty.insert(tab.window);
        }
    }

    /// Closing a Site puts it to sleep (039): its page and its web view go,
    /// and it stays in its row, at its home and by its name. Its web view to
    /// destroy, if it had one.
    ///
    /// When it was in front, the tab that comes forward is the nearest that
    /// is awake or is no Site, the one after before the one before: closing
    /// a Site does not wake another. With none, an empty tab is opened at
    /// the end, as when a row's last tab is closed.
    fn sleep_site(&mut self, tab_id: TabId) -> Option<Option<WebViewId>> {
        let tab = self.tabs.get(&tab_id)?;
        let site = tab.site.clone()?;
        let (window, space, login_set, web_view) =
            (tab.window, tab.space, tab.login_set, tab.web_view);
        let asleep = tab.asleep_at(&site);
        if let Some(web_view) = web_view {
            self.web_views.remove(&web_view);
        }
        self.tabs.insert(tab_id, Box::new(asleep));
        // A Site that is closed is shown with nothing any more (084): its
        // split ends, and the tab it was shown beside comes in front when
        // the Site was there.
        let beside = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
            .and_then(|row| leave_split(row, tab_id));
        let row = self.windows.get(&window)?.rows.get(&space)?;
        if row.front == tab_id {
            let index = row.tabs.iter().position(|id| *id == tab_id).unwrap_or(0);
            // Nor one that is out of the way in a Group that is shut (041).
            let comes_forward = |id: &&TabId| {
                !is_hidden(&self.tabs, row, **id)
                    && self
                        .tabs
                        .get(*id)
                        .is_some_and(|tab| tab.site.is_none() || !tab.asleep)
            };
            let next = row.tabs[index + 1..]
                .iter()
                .find(comes_forward)
                .or_else(|| row.tabs[..index].iter().rev().find(comes_forward))
                .copied();
            let next = beside.or(next).unwrap_or_else(|| {
                let fresh = TabId(self.ids.mint());
                self.tabs.insert(
                    fresh,
                    Box::new(Tab::new(window, space, self.engine, login_set)),
                );
                fresh
            });
            let row = self.windows.get_mut(&window)?.rows.get_mut(&space)?;
            if !row.tabs.contains(&next) {
                row.tabs.push(next);
            }
            row.front = next;
        }
        self.dirty.insert(window);
        Some(web_view)
    }

    /// Keeps a tab (039): it becomes a Site, whose home is the page it is
    /// at and whose name is that page's title, and moves to the end of its
    /// row's Sites. A tab that is a Site already stays as it is. The code
    /// to refuse with, for a tab there is not, one with no page of the
    /// web's, and one of a private window, of which nothing is kept.
    pub(crate) fn keep_tab(&mut self, tab_id: TabId) -> Result<(), &'static str> {
        // A Preview's tab is in no row (100): it becomes a tab of one by
        // KeepPreview, and only then may be kept as a Site. So is a Quick
        // window's (101), by MoveQuickWindow.
        if self.window_of_preview(tab_id).is_some() || self.quick_window_of_tab(tab_id).is_some() {
            return Err("tab.unknown");
        }
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        if self.is_private_space(tab.space) {
            return Err("window.private");
        }
        if tab.site.is_some() {
            return Ok(());
        }
        let home = tab
            .page()
            .filter(|address| matches!(address.scheme(), "http" | "https"))
            .cloned()
            .ok_or("tab.no_page")?;
        let (window, space, name) = (tab.window, tab.space, tab.title.clone());
        let key = self.give_site_key();
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.site = Some(Site { home, name, key });
            // A Site has no state (051 D4): it sleeps at its home, and the
            // one it had as a tab goes.
            let stale = tab.kept.take();
            self.states_to_drop.extend(stale);
        }
        // Among the tabs that were no Sites it was after every Site: in a
        // row's order it is the last of the Sites that are in no Group.
        self.arrange_row(window, space);
        Ok(())
    }

    /// The row a tab is in: its window, and the Space whose row it is.
    pub(crate) fn row_of_tab(&self, tab: TabId) -> Option<(WindowId, SpaceId)> {
        self.tabs.get(&tab).map(|tab| (tab.window, tab.space))
    }

    /// The row a window shows.
    pub(crate) fn row_shown(&self, window: WindowId) -> Option<(WindowId, SpaceId)> {
        self.windows.get(&window).map(|found| (window, found.space))
    }

    /// A row's arrangement as it is now (044).
    fn arrangement(&self, row: (WindowId, SpaceId)) -> Option<WholeRow> {
        let found = self.windows.get(&row.0)?.rows.get(&row.1)?;
        Some(WholeRow {
            groups: found.groups.clone(),
            splits: found.splits.clone(),
            tabs: found
                .tabs
                .iter()
                .filter_map(|id| {
                    let tab = self.tabs.get(id)?;
                    Some(Arranged {
                        tab: *id,
                        site: tab.site.clone(),
                        group: tab.group,
                        favourite: tab.favourite,
                    })
                })
                .collect(),
        })
    }

    /// What of a row is not as it was (062): the tabs that are not what
    /// they were, each as it was; the order it had, when the order is
    /// another; the Groups it had, when they are others. `None` when the row
    /// is as it was.
    fn changed_since(
        &self,
        row: (WindowId, SpaceId),
        kind: &'static str,
        before: WholeRow,
    ) -> Option<Arrangement> {
        let found = self.windows.get(&row.0)?.rows.get(&row.1)?;
        let now = found.tabs.iter().filter(|id| self.tabs.contains_key(id));
        let order = (!before.tabs.iter().map(|was| &was.tab).eq(now))
            .then(|| before.tabs.iter().map(|was| was.tab).collect());
        let groups = (before.groups != found.groups).then_some(before.groups);
        let splits = (before.splits != found.splits).then_some(before.splits);
        // (Gathered into a list of their own: one made by sifting the whole
        // row's keeps the room the whole row took, however few are left.)
        let mut tabs = Vec::new();
        for was in before.tabs {
            if self.tabs.get(&was.tab).is_some_and(|tab| {
                tab.site != was.site || tab.group != was.group || tab.favourite != was.favourite
            }) {
                tabs.push(was);
            }
        }
        tabs.shrink_to_fit();
        (order.is_some() || groups.is_some() || splits.is_some() || !tabs.is_empty()).then_some(
            Arrangement {
                kind,
                groups,
                order,
                tabs,
                splits,
            },
        )
    }

    /// Does one of the things that arrange a row (044), and keeps what the
    /// doing changed, as it was before: what an undo puts back. A thing that
    /// changed nothing is not kept; nor is anything of a row there is not.
    pub(crate) fn arranging<T>(
        &mut self,
        row: Option<(WindowId, SpaceId)>,
        kind: &'static str,
        action: impl FnOnce(&mut State) -> T,
    ) -> T {
        let before = row.and_then(|row| self.arrangement(row));
        let done = action(self);
        if let (Some(row), Some(before)) = (row, before)
            && let Some(changed) = self.changed_since(row, kind, before)
            && let Some(found) = self
                .windows
                .get_mut(&row.0)
                .and_then(|window| window.rows.get_mut(&row.1))
        {
            found.arrangements.push(changed);
            if found.arrangements.len() > MOST_ARRANGEMENTS {
                found.arrangements.remove(0);
            }
            self.dirty.insert(row.0);
        }
        done
    }

    /// Undoes the newest thing done to arrange the row a window shows
    /// (044): what it changed is put back as it was before it (062). Every
    /// tab it changed that is still in the row is what it was; where it
    /// changed the order, the tabs that are still there are where they were
    /// among those, and a tab that has come since stays, where a row's order
    /// puts a tab of its kind; where it changed the Groups, they are those
    /// there were, each shut or open as it is now when it is still there.
    /// What it did not change is left as it is: nothing else can have
    /// changed it but a newer thing, and that was undone before this. The
    /// code to refuse with.
    pub(crate) fn undo_arrangement(&mut self, window_id: WindowId) -> Result<(), &'static str> {
        let window = self.windows.get_mut(&window_id).ok_or("window.unknown")?;
        let space = window.space;
        let row = window.rows.get_mut(&space).ok_or("window.unknown")?;
        let was = row.arrangements.pop().ok_or("undo.nothing")?;
        if let Some(groups) = was.groups {
            let shut_now: BTreeMap<GroupId, bool> = row
                .groups
                .iter()
                .map(|group| (group.id, group.shut))
                .collect();
            row.groups = groups
                .into_iter()
                .map(|mut group| {
                    if let Some(shut) = shut_now.get(&group.id) {
                        group.shut = *shut;
                    }
                    group
                })
                .collect();
        }
        let here: BTreeSet<TabId> = row.tabs.iter().copied().collect();
        if let Some(order) = was.order {
            // The tabs that are still in the row, in the order they had;
            // then those that have come since, in theirs.
            let then: BTreeSet<TabId> = order.iter().copied().collect();
            let mut put_back: Vec<TabId> =
                order.into_iter().filter(|id| here.contains(id)).collect();
            put_back.extend(row.tabs.iter().copied().filter(|id| !then.contains(id)));
            row.tabs = put_back;
        }
        for arranged in was.tabs {
            if here.contains(&arranged.tab)
                && let Some(tab) = self.tabs.get_mut(&arranged.tab)
            {
                tab.site = arranged.site;
                tab.group = arranged.group;
                tab.favourite = arranged.favourite;
            }
        }
        if let Some(splits) = was.splits {
            // The splits there were (084), of the tabs that are still in
            // the row: one that is left with a single tab is none.
            row.splits = splits
                .into_iter()
                .filter_map(|mut split| {
                    split.tabs.retain(|tab| here.contains(tab));
                    (split.tabs.len() > 1).then_some(split)
                })
                .collect();
        }
        // In a row's order (041), whatever has come since: the row was in
        // one when the thing was done, a tab that has gone leaves the rest
        // in theirs, and one that has come since is put where a row's order
        // has a tab of its kind, the others staying as they are.
        arrange(&self.tabs, row);
        self.dirty.insert(window_id);
        Ok(())
    }

    /// The window and the Space whose row a Group is in.
    pub(crate) fn row_of_group(&self, group: GroupId) -> Option<(WindowId, SpaceId)> {
        self.windows.iter().find_map(|(id, window)| {
            window
                .rows
                .iter()
                .find(|(_, row)| row.groups.iter().any(|one| one.id == group))
                .map(|(space, _)| (*id, *space))
        })
    }

    /// Makes a Group in the row a window shows (041), after the Groups
    /// there are. Its id; or the code to refuse with.
    pub(crate) fn make_group(
        &mut self,
        window_id: WindowId,
        name: &str,
    ) -> Result<GroupId, &'static str> {
        if !self.windows.contains_key(&window_id) {
            return Err("window.unknown");
        }
        // Nothing of a private window is kept (037): it has no Sites, and
        // so no Groups.
        if self.is_private_window(window_id) {
            return Err("window.private");
        }
        let name = space_name(name).ok_or("group.name_empty")?;
        let window = self.windows.get_mut(&window_id).ok_or("window.unknown")?;
        let row = window.rows.get_mut(&window.space).ok_or("window.unknown")?;
        if row.groups.len() >= MOST_GROUPS {
            return Err("group.too_many");
        }
        let id = GroupId(self.ids.mint());
        row.groups.push(Group {
            id,
            name,
            colour: String::new(),
            shut: false,
        });
        self.dirty.insert(window_id);
        Ok(id)
    }

    /// Names a Group, gives it a colour or none, or shuts and opens it
    /// (041): whichever of the three is given. The code to refuse with.
    pub(crate) fn change_group(
        &mut self,
        group: GroupId,
        name: Option<&str>,
        colour: Option<&str>,
        shut: Option<bool>,
    ) -> Result<(), &'static str> {
        let (window, space) = self.row_of_group(group).ok_or("group.unknown")?;
        let name = name
            .map(|name| space_name(name).ok_or("group.name_empty"))
            .transpose()?;
        let colour = colour
            .map(|colour| match colour {
                "" => Ok(""),
                named => space_colour(named).ok_or("group.colour_unknown"),
            })
            .transpose()?;
        let one = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
            .and_then(|row| row.groups.iter_mut().find(|one| one.id == group))
            .ok_or("group.unknown")?;
        if let Some(name) = name {
            one.name = name;
        }
        if let Some(colour) = colour {
            colour.clone_into(&mut one.colour);
        }
        if let Some(shut) = shut {
            one.shut = shut;
        }
        self.dirty.insert(window);
        Ok(())
    }

    /// Takes a Group away (041). Its Sites stay, in no Group, after the
    /// Sites that were in none. Whether there was such a Group.
    pub(crate) fn remove_group(&mut self, group: GroupId) -> bool {
        let Some((window, space)) = self.row_of_group(group) else {
            return false;
        };
        if let Some(row) = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
        {
            row.groups.retain(|one| one.id != group);
        }
        for tab in self.tabs.values_mut() {
            if tab.group == Some(group) {
                tab.group = None;
            }
        }
        self.arrange_row(window, space);
        true
    }

    /// Puts a tab in a Group of its row, at the Group's end (041); with no
    /// Group, takes a Site out of the one it is in. A tab that is no Site
    /// is kept first, and one that cannot be kept is refused as keeping
    /// refuses it. The code to refuse with.
    pub(crate) fn move_to_group(
        &mut self,
        tab_id: TabId,
        group: Option<GroupId>,
    ) -> Result<(), &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let (window, space) = (tab.window, tab.space);
        let Some(group) = group else {
            // Out of its Group: after the Sites that are in none. A tab that
            // is in no Group is as it was.
            if let Some(tab) = self.tabs.get_mut(&tab_id)
                && tab.group.take().is_some()
            {
                self.arrange_row(window, space);
            }
            return Ok(());
        };
        // Nothing of a private window is kept (037).
        if self.is_private_window(window) {
            return Err("window.private");
        }
        let in_this_row = self
            .windows
            .get(&window)
            .and_then(|found| found.rows.get(&space))
            .is_some_and(|row| row.groups.iter().any(|one| one.id == group));
        if !in_this_row {
            return Err("group.unknown");
        }
        self.keep_tab(tab_id)?;
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.group = Some(group);
            // The row of Favourites is its own place: one put in a Group is
            // a Favourite no longer (042).
            tab.favourite = false;
        }
        // At the Group's end.
        self.last_of_its_kind(window, space, tab_id);
        Ok(())
    }

    /// Switches a window's layout (043), and nothing else. Whether the
    /// choice is the app's from now on: a private window's is its own
    /// (037). `None` for a window there is not.
    pub(crate) fn set_layout(&mut self, window_id: WindowId, layout: Layout) -> Option<bool> {
        let private = self.is_private_window(window_id);
        let window = self.windows.get_mut(&window_id)?;
        if window.layout != layout {
            window.layout = layout;
            self.dirty.insert(window_id);
        }
        if !private {
            self.layout = layout;
        }
        Some(!private)
    }

    /// Marks a tab as one of its row's Favourites, or unmarks it (042). A tab
    /// that is no Site is kept first, and one that cannot be kept is refused
    /// as keeping refuses it. Marked, it leaves its Group and is the last of
    /// the Favourites; unmarked, it is the last of the Sites that are in no
    /// Group. The code to refuse with.
    ///
    /// Only a Site is ever marked: a tab is kept before it is, and a Site
    /// that is let go is unmarked.
    pub(crate) fn set_favourite(
        &mut self,
        tab_id: TabId,
        favourite: bool,
    ) -> Result<(), &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let (window, space, is) = (tab.window, tab.space, tab.favourite);
        if !favourite {
            // A tab that is none is as it was, and is not kept by it.
            if is {
                if let Some(tab) = self.tabs.get_mut(&tab_id) {
                    tab.favourite = false;
                }
                self.last_of_its_kind(window, space, tab_id);
            }
            return Ok(());
        }
        if is {
            return Ok(());
        }
        // (A private window's tab is refused where it is kept: nothing of
        // one is, 037. Its row has no Favourite to count.)
        let favourites = self
            .windows
            .get(&window)
            .and_then(|found| found.rows.get(&space))
            .map_or(0, |row| {
                row.tabs
                    .iter()
                    .filter(|id| self.tabs.get(*id).is_some_and(|tab| tab.favourite))
                    .count()
            });
        if favourites >= MOST_FAVOURITES {
            return Err("favourite.too_many");
        }
        self.keep_tab(tab_id)?;
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.favourite = true;
            tab.group = None;
        }
        // It was after every Favourite, as every other tab is: in a row's
        // order it is the last of them.
        self.arrange_row(window, space);
        Ok(())
    }

    /// Puts a tab last in its row and the row in a row's order again, which
    /// leaves it the last of its kind: of the Favourites, of the Sites in
    /// no Group, or of a Group's.
    fn last_of_its_kind(&mut self, window: WindowId, space: SpaceId, tab_id: TabId) {
        if let Some(row) = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
        {
            row.tabs.retain(|id| *id != tab_id);
            row.tabs.push(tab_id);
        }
        self.arrange_row(window, space);
    }

    /// Whether the page an engine names as an icon's has arrived in a web
    /// view's tab (046). `Some(true)`: it is the page that owns the web
    /// view, by its host. `Some(false)`: it is not, and a load is on its
    /// way that it may be the page of (an engine may have a page's icon a
    /// moment before it says the page has arrived). `None`: neither, or the
    /// web view is no tab's, or what is named is no address.
    pub(crate) fn icon_page_arrived(&self, web_view: WebViewId, page_url: &str) -> Option<bool> {
        let tab = self.tab_of(web_view)?;
        let named = Address::parse(page_url).ok()?;
        let host = named.host()?;
        if tab.committed.as_ref().and_then(Address::host) == Some(host) {
            return Some(true);
        }
        (tab.load == Load::Loading).then_some(false)
    }

    /// An icon waits for the page it was handed over for (046), in the
    /// place of any that was waiting.
    pub(crate) fn icon_waits(&mut self, web_view: WebViewId, page_url: &str, png: &[u8]) {
        if let Some(tab) = self.tab_of_mut(web_view) {
            tab.icon_waiting = Some((page_url.to_owned(), png.to_vec()));
        }
    }

    /// The icon that was waiting for a page to arrive in a web view's tab
    /// (046), now that one has: the page it named, and the picture. It
    /// waits no longer, whichever page arrived.
    pub(crate) fn take_waiting_icon(&mut self, web_view: WebViewId) -> Option<(String, Vec<u8>)> {
        self.tab_of_mut(web_view)?.icon_waiting.take()
    }

    /// An engine has the icon of the page that owns a web view (046): whose
    /// it is to be kept as, the login set and the host. `None` when it is
    /// not to be kept: the web view is no tab's; no page has arrived in the
    /// tab (one that failed never did); the page is not one whose icon is
    /// taken (it did not come over `https` or from this device, or its
    /// certificate was gone on past, 026); or the page was heard about its
    /// icon less than a minute ago. (That the icon is this page's, and not
    /// another's, is asked first: `icon_page_arrived`.)
    pub(crate) fn icon_taker(
        &mut self,
        web_view: WebViewId,
        now: Timestamp,
    ) -> Option<(LoginSetId, String)> {
        let (login_set, host, _) = self.icon_page(web_view)?;
        let lately = self
            .tab_of(web_view)?
            .icon_heard
            .is_some_and(|heard| now.0.saturating_sub(heard.0) < ICON_EVERY_MILLIS);
        if lately {
            return None;
        }
        self.tab_of_mut(web_view)?.icon_heard = Some(now);
        Some((login_set, host))
    }

    /// The page that owns a web view, when it is one whose icon is taken
    /// (046): its login set, its host, and its address. `None` when the web
    /// view is no tab's, no page has arrived, the page did not come over
    /// `https` or from this device, or its certificate was gone on past.
    fn icon_page(&self, web_view: WebViewId) -> Option<(LoginSetId, String, Address)> {
        let tab = self.tab_of(web_view)?;
        let page = tab
            .committed
            .as_ref()
            .filter(|page| page.is_trustworthy())?;
        let host = page.host()?.to_owned();
        let excepted = page
            .origin()
            .is_some_and(|origin| self.exceptions.contains(&(tab.login_set, origin)));
        (!excepted).then(|| (tab.login_set, host, page.clone()))
    }

    /// A page names its icons (046 §5a): the address of the one to fetch for
    /// it. `None` when none is to be fetched: the page that names them is
    /// not the one the tab shows, or is one whose icon is not taken; it has
    /// no icon that will do and no origin to ask; the same address was asked
    /// for already in this run, for this host in this login set; or as many
    /// were asked for as a host may have.
    pub(crate) fn icon_to_fetch(
        &mut self,
        web_view: WebViewId,
        named: &IconNamed,
    ) -> Option<Address> {
        if self.icon_page_arrived(web_view, &named.page_url) != Some(true) {
            return None;
        }
        let (login_set, host, page) = self.icon_page(web_view)?;
        let chosen = chosen_icon(&page, &named.icons)?;
        self.icons
            .fetch_is_new(login_set, &host, chosen.as_str())
            .then_some(chosen)
    }

    /// A host has an icon in a login set (046): the one the store had, or
    /// with `changed` another picture. When that is news it has a number of
    /// its own from now on, and the windows that have a tab of that host
    /// there are told.
    pub(crate) fn icon_kept(&mut self, login_set: LoginSetId, host: &str, changed: bool) {
        if !changed && self.icons.has(login_set, host) {
            return;
        }
        self.icons.give(login_set, host);
        let windows: Vec<WindowId> = self
            .tabs
            .values()
            .filter(|tab| tab.login_set == login_set && tab.icon_host() == Some(host))
            .map(|tab| tab.window)
            .collect();
        self.dirty.extend(windows);
    }

    /// Moves a tab to another place in its row (045). Moved to another part
    /// of the row it becomes of that part, as by the command that makes it
    /// so, and is refused as that command is, before anything is moved;
    /// within its part it is only put in its place. By a step it goes one
    /// place among the tabs of its own part, and at the part's end it stays.
    /// No page is touched, and the tab in front stays in front. The code to
    /// refuse with.
    pub(crate) fn move_tab(&mut self, tab_id: TabId, to: MoveTo) -> Result<(), &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let (window, space) = (tab.window, tab.space);
        let row = self
            .windows
            .get(&window)
            .and_then(|found| found.rows.get(&space))
            .ok_or("tab.unknown")?;
        let was = part_of(&self.tabs, row, tab_id);
        // The part it is to be of, the Group when that is one's, and the tab
        // it is put before; none for the part's end.
        let (part, before) = match to {
            MoveTo::Back | MoveTo::Forward => {
                self.step_in_part(window, space, tab_id, to == MoveTo::Forward);
                return Ok(());
            }
            MoveTo::Before(other) if other == tab_id => return Ok(()),
            MoveTo::Before(other) => {
                if !row.tabs.contains(&other) {
                    return Err("move.other_row");
                }
                (part_of(&self.tabs, row, other), Some(other))
            }
            MoveTo::EndOfFavourites => (Part::Favourites, None),
            MoveTo::EndOfSites => (Part::Sites, None),
            MoveTo::EndOfTabs => (Part::Tabs, None),
            MoveTo::EndOfGroup(group) => {
                let place = row
                    .groups
                    .iter()
                    .position(|one| one.id == group)
                    .ok_or("group.unknown")?;
                (Part::Group(place), None)
            }
        };
        let group = match part {
            Part::Group(place) => row.groups.get(place).map(|one| one.id),
            _ => None,
        };
        // It becomes of that part: each of these refuses before it changes
        // anything, and a tab that is refused is where it was.
        if was != part {
            match part {
                Part::Favourites => self.set_favourite(tab_id, true)?,
                Part::Sites => {
                    self.keep_tab(tab_id)?;
                    if let Some(tab) = self.tabs.get_mut(&tab_id) {
                        tab.group = None;
                        tab.favourite = false;
                    }
                }
                Part::Group(_) => self.move_to_group(tab_id, group)?,
                Part::Tabs => {
                    self.let_go_site(tab_id);
                }
            }
        }
        // And is put in its place: before the tab named, or last, which in a
        // row's order is the end of its part.
        if let Some(row) = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
        {
            row.tabs.retain(|id| *id != tab_id);
            match before.and_then(|other| row.tabs.iter().position(|id| *id == other)) {
                Some(place) => row.tabs.insert(place, tab_id),
                None => row.tabs.push(tab_id),
            }
        }
        self.arrange_row(window, space);
        Ok(())
    }

    /// Moves a tab one place among the tabs of its own part of the row
    /// (045): it changes places with the one before it, or the one after.
    /// At the end of its part it stays.
    fn step_in_part(&mut self, window: WindowId, space: SpaceId, tab_id: TabId, forward: bool) {
        let Some(row) = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
        else {
            return;
        };
        let part = part_of(&self.tabs, row, tab_id);
        // A part's tabs are together in a row: the neighbour is of the part,
        // or the part ends here.
        let Some(at) = row.tabs.iter().position(|id| *id == tab_id) else {
            return;
        };
        let other = if forward {
            at.checked_add(1)
        } else {
            at.checked_sub(1)
        };
        let Some(other) = other.filter(|place| {
            row.tabs
                .get(*place)
                .is_some_and(|id| part_of(&self.tabs, row, *id) == part)
        }) else {
            return;
        };
        row.tabs.swap(at, other);
        self.dirty.insert(window);
    }

    /// Moves a Group among its row's Groups (045): before another, or after
    /// the last. Its Sites go with it. The code to refuse with.
    pub(crate) fn move_group(
        &mut self,
        group: GroupId,
        before: Option<GroupId>,
    ) -> Result<(), &'static str> {
        let (window, space) = self.row_of_group(group).ok_or("group.unknown")?;
        let row = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
            .ok_or("group.unknown")?;
        if before == Some(group) {
            return Ok(());
        }
        if let Some(before) = before
            && !row.groups.iter().any(|one| one.id == before)
        {
            return Err("group.unknown");
        }
        let Some(at) = row.groups.iter().position(|one| one.id == group) else {
            return Err("group.unknown");
        };
        let moved = row.groups.remove(at);
        let place = before
            .and_then(|before| row.groups.iter().position(|one| one.id == before))
            .unwrap_or(row.groups.len());
        row.groups.insert(place, moved);
        // Its Sites go with it: the row is in a row's order again.
        self.arrange_row(window, space);
        Ok(())
    }

    /// Where a Site is to be sent to be home again (039): its home, when it
    /// is away from it. `Ok(None)` for a tab that is no Site or is not away:
    /// there is nothing to do. `Err` for a tab there is not.
    pub(crate) fn home_to_go_to(&self, tab_id: TabId) -> Result<Option<Address>, &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        Ok(tab.away_from().cloned())
    }

    /// Lets a Site go (039): it is a tab like any other again, the first of
    /// its row's other tabs, as it is. Whether there is such a tab; one that
    /// is no Site stays where it is.
    pub(crate) fn let_go_site(&mut self, tab_id: TabId) -> bool {
        let Some(tab) = self.tabs.get_mut(&tab_id) else {
            return false;
        };
        if tab.site.take().is_some() {
            // No Site is in a Group (041) and no Favourite (042). Among the
            // Sites it was before every other tab: in a row's order it is
            // the first of those.
            tab.group = None;
            tab.favourite = false;
            let (window, space) = (tab.window, tab.space);
            self.arrange_row(window, space);
        }
        true
    }

    /// The next key a Site is given (113): one more than the largest a Site
    /// has had. It saturates rather than wraps: 2^64 Sites outlive the app.
    fn give_site_key(&mut self) -> u64 {
        self.last_site_key = self.last_site_key.saturating_add(1);
        self.last_site_key
    }

    /// Gives each Site of a row that is to be written a key (113), as a tab
    /// kept is given one: those of an imported file (085).
    pub(crate) fn give_site_keys(&mut self, row: &mut [SavedTab]) {
        for saved in row
            .iter_mut()
            .filter(|saved| saved.site_key == 0 && web_home(&saved.home))
        {
            saved.site_key = i64::try_from(self.give_site_key()).unwrap_or(0);
        }
    }

    /// Every Site (113), as the core lists them for the system's search: of
    /// each kept window, open or waiting for one (096), in their order, the
    /// Sites of each Space in the Spaces' order, a Space put away (061)
    /// among them, each Space's in its row's order. Where nothing is kept
    /// (fake mode), of each window open, and then of each Space an import
    /// made that no window has shown (085). A private window keeps nothing,
    /// and its row is of no Space; a Quick window and a Preview have none.
    pub(crate) fn sites(&self) -> Vec<SiteEntry> {
        let mut listed = Vec::new();
        if let Some(kept) = &self.kept {
            for one in kept {
                let open = one.window.and_then(|id| self.windows.get(&id));
                for space in &self.spaces {
                    match open.and_then(|window| window.rows.get(&space.id)) {
                        Some(row) => self.list_row(row, space.id, &mut listed),
                        None => {
                            if let Some(saved) = one.rows.get(&space.id) {
                                list_saved(saved, space.id, &mut listed);
                            }
                        }
                    }
                }
            }
            return listed;
        }
        for window in self.windows.values() {
            for space in &self.spaces {
                if let Some(row) = window.rows.get(&space.id) {
                    self.list_row(row, space.id, &mut listed);
                }
            }
        }
        for space in &self.spaces {
            if let Some((saved, _)) = self.unshown.get(&space.id) {
                list_saved(saved, space.id, &mut listed);
            }
        }
        listed
    }

    /// The Sites of a row the model has, in its order (113).
    fn list_row(&self, row: &Row, space: SpaceId, listed: &mut Vec<SiteEntry>) {
        for site in row
            .tabs
            .iter()
            .filter_map(|id| self.tabs.get(id))
            .filter_map(|tab| tab.site.as_ref())
            .filter(|site| site.key != 0)
        {
            listed.push(SiteEntry {
                site_key: site.key,
                name: site.name.clone(),
                home: site.home.as_str().to_owned(),
                space_id: space.get(),
            });
        }
    }

    /// Where a Site is (113): the window to show it in, and its Space. In
    /// the row of a window open; in what an open window keeps of a Space
    /// put away (061), which that window shows again; or, where nothing is
    /// kept (fake mode), in a Space an import made that no window has shown
    /// (085), which the first window open that is neither private nor Quick
    /// shows. `None` for a key no Site has, and for one of a kept window
    /// that no window is yet (096).
    pub(crate) fn place_of_site(&self, key: u64) -> Option<(WindowId, SpaceId)> {
        if key == 0 {
            return None;
        }
        if let Some(tab) = self.tab_of_site(key).and_then(|id| self.tabs.get(&id)) {
            return Some((tab.window, tab.space));
        }
        let has = |saved: &[SavedTab]| {
            saved.iter().any(|one| {
                u64::try_from(one.site_key).is_ok_and(|one_key| one_key == key)
                    && web_home(&one.home)
            })
        };
        if let Some(kept) = &self.kept {
            return kept.iter().find_map(|one| {
                let id = one.window?;
                let window = self.windows.get(&id)?;
                one.rows
                    .iter()
                    .find(|(space, saved)| {
                        !window.rows.contains_key(space)
                            && self.logins_of_space(**space).is_some()
                            && has(saved)
                    })
                    .map(|(space, _)| (id, *space))
            });
        }
        let space = self
            .unshown
            .iter()
            .find(|(_, (saved, _))| has(saved))
            .map(|(space, _)| *space)?;
        let window = self
            .windows
            .iter()
            .find(|(_, window)| window.quick.is_none() && !self.is_private_space(window.space))
            .map(|(id, _)| *id)?;
        Some((window, space))
    }

    /// The tab that is a Site (113), in the rows the model has. `None` for a
    /// key of none, and for nought.
    pub(crate) fn tab_of_site(&self, key: u64) -> Option<TabId> {
        if key == 0 {
            return None;
        }
        self.windows
            .values()
            .flat_map(|window| window.rows.values())
            .flat_map(|row| row.tabs.iter())
            .copied()
            .find(|id| {
                self.tabs
                    .get(id)
                    .and_then(|tab| tab.site.as_ref())
                    .is_some_and(|site| site.key == key)
            })
    }

    /// Puts a row's tabs in a row's order again (041), after a tab became a
    /// Site, stopped being one, or changed its Group.
    fn arrange_row(&mut self, window: WindowId, space: SpaceId) {
        if let Some(row) = self
            .windows
            .get_mut(&window)
            .and_then(|window| window.rows.get_mut(&space))
        {
            arrange(&self.tabs, row);
        }
        self.dirty.insert(window);
    }

    /// Makes a split (084) of a tab and another of its row, which is drawn
    /// after it: `beside`, or an empty tab opened after the tab, among the
    /// tabs that are no Sites. A tab of a split of two gives its split a
    /// third page so (093), drawn after the tab, and the split is shared
    /// evenly anew. The split's number, and the tab that is in front: the
    /// tab, when another was put beside it; the empty one, when one was
    /// opened. Or the code to refuse with: for a tab there is none of, a tab
    /// beside itself, two tabs of different rows, a tab of a split of three
    /// (three are the most, 093 D1), and a tab to be put beside that is of a
    /// split already. What is refused opens no tab.
    pub(crate) fn split_tab(
        &mut self,
        tab_id: TabId,
        beside: Option<TabId>,
    ) -> Result<(u64, TabId), &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let (window, space, login_set) = (tab.window, tab.space, tab.login_set);
        if let Some(beside) = beside {
            if beside == tab_id {
                return Err("split.same_tab");
            }
            let other = self.tabs.get(&beside).ok_or("tab.unknown")?;
            if (other.window, other.space) != (window, space) {
                return Err("split.another_row");
            }
        }
        let row = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
            .ok_or("tab.unknown")?;
        // A split of two may be given a third page (093): three are the
        // most, and a tab put beside one is of no split.
        let joined = row
            .splits
            .iter()
            .position(|split| split.tabs.contains(&tab_id));
        if joined
            .and_then(|place| row.splits.get(place))
            .is_some_and(|split| split.tabs.len() >= MOST_SHOWN_TOGETHER)
        {
            return Err("split.full");
        }
        if beside.is_some_and(|beside| split_of(row, beside).is_some()) {
            return Err("split.already");
        }
        let (beside, front) = match beside {
            Some(beside) => (beside, tab_id),
            None => {
                let fresh = TabId(self.ids.mint());
                let place = row
                    .tabs
                    .iter()
                    .position(|id| *id == tab_id)
                    .map_or(row.tabs.len(), |index| index + 1)
                    .max(sites_in(&self.tabs, row));
                row.tabs.insert(place, fresh);
                self.tabs.insert(
                    fresh,
                    Box::new(Tab::new(window, space, self.engine, login_set)),
                );
                (fresh, fresh)
            }
        };
        let id = match joined.and_then(|place| row.splits.get_mut(place)) {
            // After the tab, and the split shared evenly anew (093 D2, D3):
            // the split it was.
            Some(split) => {
                let after = split
                    .tabs
                    .iter()
                    .position(|id| *id == tab_id)
                    .map_or(split.tabs.len(), |at| at + 1);
                split.tabs.insert(after, beside);
                split.shares = even_shares(split.tabs.len());
                split.id
            }
            None => {
                let id = self.ids.mint();
                row.splits.push(Split {
                    id,
                    tabs: vec![tab_id, beside],
                    // Half and half (092).
                    shares: even_shares(2),
                });
                id
            }
        };
        row.front = front;
        self.dirty.insert(window);
        Ok((id, front))
    }

    /// Puts a tab beside the pages a tab is shown with (095), first or last
    /// of them. Of no split, the two are made one, half and half; of a split
    /// of two, the tab is its third page, and the split is shared evenly
    /// anew (093 D3). The tab put beside is in front. The split's number,
    /// and the tab in front; or the code to refuse with, as for a split made
    /// with a tab named: for the tab in front itself, two tabs of different
    /// rows, a split of three (093 D1), and a tab to be put beside that is
    /// of a split already.
    pub(crate) fn put_beside(
        &mut self,
        tab_id: TabId,
        front_id: TabId,
        first: bool,
    ) -> Result<(u64, TabId), &'static str> {
        if tab_id == front_id {
            return Err("split.same_tab");
        }
        let front = self.tabs.get(&front_id).ok_or("tab.unknown")?;
        let (window, space) = (front.window, front.space);
        let put = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        if (put.window, put.space) != (window, space) {
            return Err("split.another_row");
        }
        let row = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
            .ok_or("tab.unknown")?;
        let joined = row
            .splits
            .iter()
            .position(|split| split.tabs.contains(&front_id));
        if joined
            .and_then(|place| row.splits.get(place))
            .is_some_and(|split| split.tabs.len() >= MOST_SHOWN_TOGETHER)
        {
            return Err("split.full");
        }
        if split_of(row, tab_id).is_some() {
            return Err("split.already");
        }
        let id = match joined.and_then(|place| row.splits.get_mut(place)) {
            // First or last, and the split shared evenly anew: the split it
            // was.
            Some(split) => {
                let at = if first { 0 } else { split.tabs.len() };
                split.tabs.insert(at, tab_id);
                split.shares = even_shares(split.tabs.len());
                split.id
            }
            None => {
                let id = self.ids.mint();
                let tabs = if first {
                    vec![tab_id, front_id]
                } else {
                    vec![front_id, tab_id]
                };
                row.splits.push(Split {
                    id,
                    tabs,
                    // Half and half (092).
                    shares: even_shares(2),
                });
                id
            }
        };
        row.front = tab_id;
        self.dirty.insert(window);
        Ok((id, tab_id))
    }

    /// Ends the split a tab is of (084): its tabs stay in the row, each by
    /// itself, and the tab in front stays in front. The code to refuse
    /// with: for a tab there is none of, and one that is of no split.
    pub(crate) fn end_split(&mut self, tab_id: TabId) -> Result<(), &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let window = tab.window;
        let row = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&tab.space))
            .ok_or("tab.unknown")?;
        let place = row
            .splits
            .iter()
            .position(|split| split.tabs.contains(&tab_id))
            .ok_or("split.none")?;
        row.splits.remove(place);
        self.dirty.insert(window);
        Ok(())
    }

    /// Sets how the width is shared between the pages of the split a tab is
    /// of (092): the shares asked for, one for each page in the order they
    /// are drawn, in any unit, made a thousand between them and each at
    /// least the least share. The code to refuse with: for a tab there is
    /// none of, one that is of no split, and shares that are not one for
    /// each page or are none above nought. Refused, nothing changes.
    pub(crate) fn set_split_shares(
        &mut self,
        tab_id: TabId,
        asked: &[u32],
    ) -> Result<(), &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        let (window, space) = (tab.window, tab.space);
        let row = self
            .windows
            .get_mut(&window)
            .and_then(|found| found.rows.get_mut(&space))
            .ok_or("tab.unknown")?;
        let split = row
            .splits
            .iter_mut()
            .find(|split| split.tabs.contains(&tab_id))
            .ok_or("split.none")?;
        if asked.len() != split.tabs.len() {
            return Err("split.shares");
        }
        let shares = shares_of(asked).ok_or("split.shares")?;
        if split.shares != shares {
            split.shares = shares;
            self.dirty.insert(window);
        }
        Ok(())
    }

    /// A tab takes another's place in the split that one is of (084): a tab
    /// chosen while typing in the empty tab of a split, which was opened to
    /// become a page beside the other, and is to go. Nothing, when the one
    /// that leaves is of no split, and when the one that would take its
    /// place is of a split already, that one or another. (The two are of
    /// one row: the one that leaves is the tab in front of the other's.)
    pub(crate) fn take_place_in_split(&mut self, leaving: TabId, taking: TabId) {
        let Some(tab) = self.tabs.get(&leaving) else {
            return;
        };
        let Some(row) = self
            .windows
            .get_mut(&tab.window)
            .and_then(|found| found.rows.get_mut(&tab.space))
        else {
            return;
        };
        if split_of(row, taking).is_some() {
            return;
        }
        if let Some(place) = row
            .splits
            .iter_mut()
            .flat_map(|split| split.tabs.iter_mut())
            .find(|one| **one == leaving)
        {
            *place = taking;
        }
    }

    /// Brings a tab in front in its row: among its Space's tabs in its
    /// window. Whether there is such a tab.
    pub(crate) fn activate_tab(&mut self, tab_id: TabId) -> bool {
        let Some(tab) = self.tabs.get(&tab_id) else {
            return false;
        };
        let row = self
            .windows
            .get_mut(&tab.window)
            .and_then(|window| window.rows.get_mut(&tab.space));
        if let Some(row) = row
            && row.front != tab_id
        {
            row.front = tab_id;
            self.dirty.insert(tab.window);
        }
        true
    }

    /// The person paused what a tab's page plays, from a window (110): it is
    /// paused at once. The web view whose engine is to be asked; `None` for
    /// a tab paused already, of which nothing more is asked.
    pub(crate) fn pause_sound(&mut self, tab_id: TabId) -> Result<Option<WebViewId>, &'static str> {
        let tab = self.tabs.get_mut(&tab_id).ok_or("tab.unknown")?;
        if !tab.may_be_playing() {
            return Err("sound.none");
        }
        if tab.sound_asked == SoundAsked::Paused {
            return Ok(None);
        }
        let web_view = tab.web_view.ok_or("sound.none")?;
        tab.sound_asked = SoundAsked::Paused;
        self.dirty.insert(tab.window);
        Ok(Some(web_view))
    }

    /// The person asked a tab they paused to play again (110): it is asked
    /// to, until its page next says what it does. The web view whose engine
    /// is to be asked.
    pub(crate) fn play_sound(&mut self, tab_id: TabId) -> Result<WebViewId, &'static str> {
        let tab = self.tabs.get_mut(&tab_id).ok_or("tab.unknown")?;
        if tab.sound_asked != SoundAsked::Paused {
            return Err("sound.none");
        }
        let web_view = tab.web_view.ok_or("sound.none")?;
        tab.sound_asked = SoundAsked::Play;
        self.dirty.insert(tab.window);
        Ok(web_view)
    }

    /// The engine did not pause a tab's page, or play it again (110): what
    /// the person asked is taken back, unless the page has said something
    /// of its sound since.
    pub(crate) fn sound_refused(&mut self, tab_id: TabId, pause: bool) {
        let Some(tab) = self.tabs.get_mut(&tab_id) else {
            return;
        };
        let (asked, before) = if pause {
            (SoundAsked::Paused, SoundAsked::Nothing)
        } else {
            (SoundAsked::Play, SoundAsked::Paused)
        };
        if tab.sound_asked == asked {
            tab.sound_asked = before;
            self.dirty.insert(tab.window);
        }
    }

    /// What a window says is playing (110): of the tabs in its rows, any of
    /// its Spaces', that may be, the one whose sound began last. Neither a
    /// Preview's tab nor a Quick window's is in a row.
    fn playing_view(&self, window_id: WindowId) -> Option<PlayingView> {
        let window = self.windows.get(&window_id)?;
        let (tab_id, tab) = window
            .rows
            .values()
            .flat_map(|row| row.tabs.iter())
            .filter_map(|id| self.tabs.get(id).map(|tab| (*id, tab)))
            .filter(|(_, tab)| tab.may_be_playing())
            .max_by_key(|(_, tab)| tab.sound_began)?;
        let mut summary = tab.summary(tab_id);
        summary.icon_id = tab
            .icon_host()
            .map_or(0, |host| self.icons.number(tab.login_set, host));
        Some(PlayingView {
            tab: Some(summary),
            space_id: tab.space.get(),
            paused: tab.sound_asked == SoundAsked::Paused,
        })
    }

    /// What a window says is full screen (112): of its tabs in sight, those
    /// whose page is, the one that went full screen last; with the host of
    /// its page, which has committed.
    fn full_screen_view(&self, window_id: WindowId) -> Option<FullScreenView> {
        let window = self.windows.get(&window_id)?;
        let (tab_id, tab) = in_sight_in(window)
            .into_iter()
            .filter_map(|id| self.tabs.get(&id).map(|tab| (id, tab)))
            .filter(|(_, tab)| tab.activity.full_screen)
            .max_by_key(|(_, tab)| tab.full_screen_began)?;
        Some(FullScreenView {
            tab_id: tab_id.get(),
            host: tab
                .committed
                .as_ref()
                .and_then(Address::host)
                .unwrap_or_default()
                .to_owned(),
        })
    }

    /// The tabs the windows show in their rows (111): each one's tab in
    /// front, and those shown beside it (084). Neither a Preview's tab nor a
    /// Quick window's is in a row.
    fn shown_in_rows(&self) -> BTreeSet<TabId> {
        self.windows
            .values()
            .filter_map(Window::shown)
            .flat_map(shown_together)
            .collect()
    }

    /// What a window's command bar offers of picture in picture (111 D4):
    /// the video of the page it shows, where the page plays one or has one
    /// there, and whether it has; none where its engine has no picture in
    /// picture of its own (D9). (A Quick window's snapshot, made apart,
    /// offers none.)
    fn picture_view(&self, window_id: WindowId) -> Option<PictureView> {
        let tab_id = self.page_shown(window_id)?;
        let tab = self.tabs.get(&tab_id)?;
        let offered = self.picture_engines.contains(&tab.engine);
        (offered && (tab.activity.video || tab.activity.picture)).then(|| PictureView {
            tab_id: tab_id.get(),
            shown: tab.activity.picture,
        })
    }

    /// Whether the system is to put the app in picture in picture if it is
    /// left now (111 D3, Android): the page a window shows has a video full
    /// screen that plays. (A Quick window's snapshot, made apart, never says
    /// so.)
    fn picture_on_leave(&self, window_id: WindowId) -> bool {
        self.page_shown(window_id)
            .and_then(|tab_id| self.tabs.get(&tab_id))
            .is_some_and(|tab| tab.activity.full_screen && tab.activity.video)
    }

    /// The asks of picture in picture the core makes by itself now (111),
    /// each with the web view to ask and whether into picture in picture. Of
    /// each tab a window showed in a row at the last look and shows no more,
    /// whose page plays a video that is not there, and is heard: into it
    /// (D1), unless the person brought it back while the tab was shown (D5),
    /// which this leaving forgets. (A video that plays without sound, as a
    /// page's moving background does, is left where it is.) Of each tab a
    /// window shows in a row whose video the core put there: back (D2). Each
    /// once until its page next says what it does. Neither a Preview's tab
    /// nor a Quick window's is in a row: none is asked.
    pub(crate) fn pictures_to_ask(&mut self) -> Vec<(WebViewId, bool)> {
        let now = self.shown_in_rows();
        let before = std::mem::replace(&mut self.was_shown, now.clone());
        let mut asks = Vec::new();
        for (id, tab) in &mut self.tabs {
            // An engine with no picture in picture of its own is asked
            // nothing (D9).
            let Some(web_view) = tab
                .web_view
                .filter(|_| self.picture_engines.contains(&tab.engine))
            else {
                continue;
            };
            if now.contains(id) {
                if tab.activity.picture && tab.picture_by_core && tab.picture_asked != Some(false) {
                    tab.picture_asked = Some(false);
                    asks.push((web_view, false));
                }
            } else if before.contains(id) {
                let kept_back = std::mem::take(&mut tab.picture_kept_back);
                if tab.activity.video
                    && tab.activity.sound
                    && !tab.activity.picture
                    && !kept_back
                    && tab.picture_asked.is_none()
                {
                    tab.picture_asked = Some(true);
                    asks.push((web_view, true));
                }
            }
        }
        asks
    }

    /// The person asked for the video a tab's page plays to go into picture
    /// in picture (`enter`), or to come back (111 D4): the web view whose
    /// engine is to be asked, or `None` for a video there already, of which
    /// nothing is asked. Nothing is taken as done: the page says what came
    /// of it.
    pub(crate) fn picture_asked_by_person(
        &self,
        tab_id: TabId,
        enter: bool,
    ) -> Result<Option<WebViewId>, &'static str> {
        let tab = self.tabs.get(&tab_id).ok_or("tab.unknown")?;
        if enter && tab.activity.picture {
            return Ok(None);
        }
        let can = if enter {
            tab.activity.video
        } else {
            tab.activity.picture
        };
        if !can {
            return Err("video.none");
        }
        tab.web_view.map(Some).ok_or("video.none")
    }

    /// The web views whose pages are to leave full screen now (112 D3): of
    /// tabs whose page is full screen and that are in sight no longer, and
    /// not yet asked since the page last said what it does. Each is taken as
    /// asked.
    pub(crate) fn full_screen_to_leave(&mut self) -> Vec<WebViewId> {
        let in_sight = self.in_sight();
        self.tabs
            .iter_mut()
            .filter(|(id, tab)| {
                tab.activity.full_screen && !tab.leave_asked && !in_sight.contains(*id)
            })
            .filter_map(|(_, tab)| {
                let web_view = tab.web_view?;
                tab.leave_asked = true;
                Some(web_view)
            })
            .collect()
    }

    /// The tab a choice made while typing leaves behind, when it is to go
    /// (038): the tab in front of the row of `chosen`, when that is another
    /// tab and an empty one. Empty as a row's stand-in is (033): it shows no
    /// address and has no web view. It was opened to go somewhere, and the
    /// person has gone to a tab that was open. `None` otherwise.
    pub(crate) fn empty_tab_left_for(&self, chosen: TabId) -> Option<TabId> {
        let tab = self.tabs.get(&chosen)?;
        let row = self.windows.get(&tab.window)?.rows.get(&tab.space)?;
        let front = self.tabs.get(&row.front)?;
        (row.front != chosen && front.shown().is_none() && front.web_view.is_none())
            .then_some(row.front)
    }

    /// The tab a step along the row leads to (035), in the row the window
    /// shows: the tab in front itself when the step leads nowhere (one tab,
    /// a place the row does not reach). `None` when there is no such
    /// window.
    pub(crate) fn tab_at_step(&self, window_id: WindowId, step: Step) -> Option<TabId> {
        let window = self.windows.get(&window_id)?;
        let row = window.rows.get(&window.space)?;
        // Among the tabs that are shown: a step does not go into a Group that
        // is shut (041).
        let shown = shown_tabs(&self.tabs, row);
        let last = shown.len().checked_sub(1)?;
        let front = shown.iter().position(|tab| *tab == row.front)?;
        let to = match step {
            Step::Next if front == last => 0,
            Step::Next => front + 1,
            Step::Previous if front == 0 => last,
            Step::Previous => front - 1,
            Step::Last => last,
            // Places are counted from one; there is no place nought.
            Step::Place(place) => match usize::try_from(place).ok()?.checked_sub(1) {
                Some(at) if at <= last => at,
                _ => front,
            },
        };
        shown.get(to).copied()
    }

    /// The secure address to try before `address`, for a load in a tab
    /// (075): where the address is one that has such (in the clear, at a
    /// name of the public web, with no port written), and the person has
    /// not gone on to its host in the clear, in the tab's login set, since
    /// the app started. `None` for an address that is loaded as it is
    /// written.
    pub(crate) fn secure_first(&self, tab: TabId, address: &Address) -> Option<Address> {
        let tab = self.tabs.get(&tab)?;
        let secure = address.secure_first().or_else(|| {
            // Fake mode, for a suite: the test site, by one name it has.
            let named = address.host() == Some(crate::HTTPS_FIRST_FAKE_HOST);
            (self.https_first_fake_host && named)
                .then(|| address.secured())
                .flatten()
        })?;
        let chosen = (tab.login_set, address.host()?.to_owned());
        (!self.in_the_clear.contains(&chosen)).then_some(secure)
    }

    /// A page's own navigation to an address in the clear, which the shell
    /// refused on the core's word to have it tried securely first (077).
    /// The tab it was in, and whether the tab now offers the address in the
    /// clear in place of anything being loaded; `None` when no tab has the
    /// web view.
    ///
    /// It is offered where it is the secure address itself that sent the
    /// tab back to the clear: a secure address that is on its way in place
    /// of one in the clear at this host; or the page that came of one,
    /// with nobody pressing anything. Tried securely again, such a site
    /// would send the tab back again, without end: it has no secure page to
    /// offer, and the tab says so, as it does when the secure address
    /// cannot be reached (075).
    pub(crate) fn secure_first_requested(
        &mut self,
        web_view: WebViewId,
        to: &Address,
        pressed: bool,
    ) -> Option<(TabId, bool)> {
        let tab_id = *self.web_views.get(&web_view)?;
        let tab = self.tabs.get_mut(&tab_id)?;
        let host = to.host()?;
        let on_its_way = tab
            .upgraded
            .as_ref()
            .is_some_and(|plain| plain.address.host() == Some(host));
        let came_of_it = !pressed && tab.came_secured.as_deref() == Some(host);
        if !on_its_way && !came_of_it {
            return Some((tab_id, false));
        }
        // What is offered is where the person was going in the clear: the
        // address the secure one stood in for, or, from a page that has
        // come, the one it sends the tab to.
        let plain = tab.upgraded.take().unwrap_or(InTheClear {
            address: to.clone(),
            whose: Whose::Link { elsewhere: true },
        });
        tab.own_load = false;
        tab.fail("net.https_unavailable");
        tab.fallback = Some(plain);
        tab.refused_at = Some(to.clone());
        let window = tab.window;
        self.dirty.insert(window);
        Some((tab_id, true))
    }

    /// The person stops what a tab is loading: whatever the engine says has
    /// ended from here is the tab's own load, at whatever address it was.
    pub(crate) fn stopping(&mut self, tab: TabId) {
        if let Some(tab) = self.tabs.get_mut(&tab) {
            tab.asked = None;
        }
    }

    /// The person goes on in the clear in a tab that offers it (075): the
    /// address to load, and whose load it is. Its host is loaded in the
    /// clear, in the tab's login set, from now. `Err(false)` for no such
    /// tab; `Err(true)` for a tab that offers nothing of the kind.
    pub(crate) fn go_on_in_the_clear(&mut self, tab: TabId) -> Result<InTheClear, bool> {
        let tab = self.tabs.get_mut(&tab).ok_or(false)?;
        let plain = tab.fallback.take().ok_or(true)?;
        if let Some(host) = plain.address.host() {
            self.in_the_clear.insert((tab.login_set, host.to_owned()));
        }
        Ok(plain)
    }

    /// What a tab offers to load in the clear (075), taken from it: for a
    /// load that is begun again from there. `None` for a tab that offers
    /// nothing.
    pub(crate) fn offered_in_the_clear(&mut self, tab: TabId) -> Option<InTheClear> {
        self.tabs.get_mut(&tab)?.fallback.take()
    }

    /// A tab is sent to an address: by the user, or (with no address of
    /// the user's) where a page's link leads. Says which web view loads it
    /// and whether that web view is new, or `None` when there is no such
    /// tab.
    ///
    /// With `plain`, the address is the secure one that is tried first in
    /// place of an address in the clear (075), and that is the one.
    ///
    /// `asked` is the address the shell is to be asked for, whoever's load
    /// it is: the tab holds it until the engine says that load is under way.
    pub(crate) fn begin_load(
        &mut self,
        tab_id: TabId,
        asked: &Address,
        users: Option<Address>,
        plain: Option<InTheClear>,
    ) -> Option<LoadTarget> {
        let tab = self.tabs.get_mut(&tab_id)?;
        tab.asked = Some(asked.clone());
        tab.refused_at = None;
        // A tab that is sent somewhere is shown as going there: the state it
        // had is of where it was, and is its no longer (051). (A tab that is
        // waking has had its state taken for it already.)
        let stale = if users.is_some() {
            tab.kept.take()
        } else {
            None
        };
        match users {
            Some(address) => {
                tab.begin_user_load(address, plain.as_ref().map(|plain| &plain.address));
            }
            None => tab.begin_link_load(),
        }
        tab.upgraded = plain;
        let (web_view, create) = match tab.web_view {
            Some(web_view) => (web_view, false),
            None => {
                let web_view = WebViewId(self.ids.mint());
                tab.web_view = Some(web_view);
                self.web_views.insert(web_view, tab_id);
                (web_view, true)
            }
        };
        self.dirty.insert(tab.window);
        let target = LoadTarget {
            web_view,
            create,
            engine: tab.engine,
            login_set: tab.login_set,
        };
        self.states_to_drop.extend(stale);
        Some(target)
    }

    /// The shell could not create `web_view`: the tab has none after all.
    pub(crate) fn web_view_failed(&mut self, web_view: WebViewId, code: &str) {
        let Some(tab_id) = self.web_views.remove(&web_view) else {
            return;
        };
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.web_view = None;
            tab.fail(code);
            self.dirty.insert(tab.window);
        }
    }

    /// The shell could not start a load in `web_view`.
    pub(crate) fn load_failed(&mut self, web_view: WebViewId, code: &str) {
        if let Some(tab) = self
            .web_views
            .get(&web_view)
            .and_then(|tab_id| self.tabs.get_mut(tab_id))
        {
            tab.fail(code);
            self.dirty.insert(tab.window);
        }
    }

    /// Text is looked for in a tab's page (010), or with empty text the
    /// find stops. The web view to ask, as [`State::web_view_of`] says it.
    pub(crate) fn find(&mut self, tab_id: TabId, text: &str) -> Result<WebViewId, bool> {
        let tab = self.tabs.get_mut(&tab_id).ok_or(false)?;
        let web_view = tab.web_view.ok_or(true)?;
        let before = tab.find.clone();
        if text.is_empty() {
            tab.find = None;
        } else if tab.find.as_ref().is_none_or(|find| find.text != text) {
            // Other text: nothing is known of it yet. The same text again
            // goes to another match, and what is known still holds.
            tab.find = Some(FindView {
                text: text.to_owned(),
                ..FindView::default()
            });
        }
        if tab.find != before {
            self.dirty.insert(tab.window);
        }
        Ok(web_view)
    }

    /// The login set of the tab a web view is in (013): whose download one
    /// that its page asks for is. `None` for a web view no tab has.
    pub(crate) fn login_set_of(&self, web_view: WebViewId) -> Option<LoginSetId> {
        self.tab_of(web_view).map(|tab| tab.login_set)
    }

    /// Who a web view's page is to a request for permission (014 §3).
    /// `None` when it may not ask at all: the web view is no tab's, the tab
    /// has no page, the page has no origin of the web's, or what arrives
    /// from it cannot be taken to be its own.
    pub(crate) fn asker(&self, web_view: WebViewId) -> Option<Asker> {
        let tab = self.tab_of(web_view)?;
        let page = tab
            .committed
            .as_ref()
            .filter(|page| page.is_trustworthy())?;
        let origin = page.origin()?;
        // The origin as an address field shows it: the host, and the scheme
        // when it is not `https`.
        let site = Address::parse(&origin).map_or_else(|_| origin.clone(), |named| named.display());
        Some(Asker {
            login_set: tab.login_set,
            origin,
            site,
        })
    }

    /// Who asks for a download in a web view, of the file at `url` (015
    /// §3). `None` for a web view no tab has. Said once: if the person asked
    /// for it themselves, that is used up by saying so.
    pub(crate) fn downloader(&mut self, web_view: WebViewId, url: &str) -> Option<Downloader> {
        let tab = self.tab_of_mut(web_view)?;
        let own = std::mem::take(&mut tab.own_load);
        // The page that asks, wherever the file comes from; with no page,
        // where the file comes from.
        let from = Address::parse(url).ok();
        let named = tab
            .committed
            .as_ref()
            .filter(|page| page.origin().is_some())
            .or(from.as_ref());
        let origin = named.and_then(Address::origin);
        let site = match &origin {
            Some(origin) => {
                Address::parse(origin).map_or_else(|_| origin.clone(), |site| site.display())
            }
            // A page that is not the web's, with a file that is not either:
            // named by what kind of address it is, and no more.
            None => named.map_or_else(String::new, |address| address.scheme().to_owned()),
        };
        Some(Downloader {
            login_set: tab.login_set,
            origin,
            site,
            own,
        })
    }

    /// Who says something in a web view's page (016 §3). `None` when the
    /// web view is no tab's, or its tab has no page of the web's.
    pub(crate) fn speaker(&self, web_view: WebViewId) -> Option<Speaker> {
        let tab = self.tab_of(web_view)?;
        let origin = tab.committed.as_ref()?.origin()?;
        let site = Address::parse(&origin).map_or_else(|_| origin.clone(), |named| named.display());
        Some(Speaker {
            login_set: tab.login_set,
            origin,
            site,
            silenced: tab.silenced,
            spoke_before: tab.spoke,
        })
    }

    /// The server that asks who is there in a web view (017 §3), when it is
    /// the tab's own: the one its load is heading for, or its page's. By
    /// its origin where the engine names one, and by its host where it
    /// names no more: the server is then taken to be at the scheme and port
    /// of the address that matched.
    pub(crate) fn server(
        &self,
        web_view: WebViewId,
        host: &str,
        origin: &str,
        heading: &str,
    ) -> Option<Asker> {
        let tab = self.tab_of(web_view)?;
        let heading = Address::parse(heading).ok();
        let named = Address::parse(origin)
            .ok()
            .and_then(|server| server.origin());
        // No origin named: the host alone. (An origin that cannot be read is
        // no server at all, whatever host is beside it.)
        let by_host = origin.is_empty();
        let origin = [heading.as_ref(), tab.committed.as_ref()]
            .into_iter()
            .flatten()
            .find_map(|own| {
                let theirs = own.origin()?;
                let same = match &named {
                    Some(named) => *named == theirs,
                    None => by_host && own.host().is_some_and(|own| own.eq_ignore_ascii_case(host)),
                };
                same.then_some(theirs)
            })?;
        let site = Address::parse(&origin).map_or_else(|_| origin.clone(), |named| named.display());
        Some(Asker {
            login_set: tab.login_set,
            origin,
            site,
        })
    }

    /// A server's question has its answer: every other of the same server
    /// and realm that waits in the login set is taken away, in whatever
    /// tab (017 §3). The shell's names for them.
    pub(crate) fn settle_signed_in(
        &mut self,
        login_set: LoginSetId,
        origin: &str,
        realm: &str,
    ) -> Vec<Settled> {
        let mut settled = Vec::new();
        for tab in self.tabs.values_mut() {
            if tab.login_set != login_set {
                continue;
            }
            let before = tab.prompts.len();
            tab.prompts.retain(|asking| {
                let same = asking.origin == origin && asking.sign_in() == Some(realm);
                if same {
                    settled.push(asking.settled());
                }
                !same
            });
            if tab.prompts.len() != before {
                self.dirty.insert(tab.window);
            }
        }
        settled
    }

    /// A web view's load is over, or another began: the servers that asked
    /// who is there in it wait no more. The shell's names for their
    /// questions.
    pub(crate) fn end_sign_ins(&mut self, web_view: WebViewId) -> Vec<Settled> {
        let Some(tab) = self.tab_of_mut(web_view) else {
            return Vec::new();
        };
        let mut ended = Vec::new();
        tab.prompts.retain(|asking| {
            let asked = asking.waited() == Waited::SignIn;
            if asked {
                ended.push(asking.settled());
            }
            !asked
        });
        if !ended.is_empty() {
            let window = tab.window;
            self.dirty.insert(window);
        }
        ended
    }

    /// A web view's page has now said something: its next can be stopped.
    pub(crate) fn spoke(&mut self, web_view: WebViewId) {
        if let Some(tab) = self.tab_of_mut(web_view) {
            tab.spoke = true;
        }
    }

    /// The person stopped a tab's page's messages: it says no more until
    /// another page, and what it was saying that waited is taken away. The
    /// shell's names for those.
    pub(crate) fn silence(&mut self, tab_id: TabId) -> Vec<Settled> {
        let Some(tab) = self.tabs.get_mut(&tab_id) else {
            return Vec::new();
        };
        tab.silenced = true;
        let mut settled = Vec::new();
        tab.prompts.retain(|asking| {
            let said = asking.waited() == Waited::Dialog;
            if said {
                settled.push(asking.settled());
            }
            !said
        });
        settled
    }

    /// Whether a request by that name of the shell's, among its kind, waits
    /// in some tab.
    pub(crate) fn is_asking(&self, request: u64, waited: Waited) -> bool {
        self.tabs.values().any(|tab| {
            tab.prompts
                .iter()
                .any(|asking| asking.request == request && asking.waited() == waited)
        })
    }

    /// Whether the person would not let the web view's page use one of
    /// these already.
    pub(crate) fn refused_here(&self, web_view: WebViewId, kinds: &[PermissionKind]) -> bool {
        self.tab_of(web_view)
            .is_some_and(|tab| kinds.iter().any(|kind| tab.refused.contains(kind)))
    }

    /// Puts something before the person: the tab's prompt, or behind the
    /// ones it has. False when the tab has as many as it may.
    pub(crate) fn ask(
        &mut self,
        web_view: WebViewId,
        request: u64,
        asker: Asker,
        kinds: Vec<PermissionKind>,
        what: AskedFor,
    ) -> bool {
        let prompt = self.ids.mint();
        let Some(tab) = self.tab_of_mut(web_view) else {
            return false;
        };
        if tab.prompts.len() >= MOST_PROMPTS {
            return false;
        }
        tab.prompts.push_back(Asking {
            prompt,
            request,
            origin: asker.origin,
            site: asker.site,
            kinds,
            what,
        });
        let window = tab.window;
        self.dirty.insert(window);
        true
    }

    /// The page no longer waits for an answer to a request of its web
    /// view's: it is asked about no more.
    pub(crate) fn withdraw(&mut self, web_view: WebViewId, request: u64) {
        let Some(tab) = self.tab_of_mut(web_view) else {
            return;
        };
        let before = tab.prompts.len();
        tab.prompts
            .retain(|asking| asking.request != request || asking.waited() != Waited::Permission);
        if tab.prompts.len() != before {
            let window = tab.window;
            self.dirty.insert(window);
        }
    }

    /// The window a tab is in. `None` for no such tab.
    pub(crate) fn window_of(&self, tab_id: TabId) -> Option<WindowId> {
        self.tabs.get(&tab_id).map(|tab| tab.window)
    }

    /// The person answered the prompt a tab shows: it is taken away, and
    /// given back with the tab's login set. `Err(false)` for no such tab,
    /// `Err(true)` when the tab does not show that prompt. A refusal is
    /// kept against the page.
    pub(crate) fn answer_prompt(
        &mut self,
        tab_id: TabId,
        prompt: u64,
        allow: bool,
    ) -> Result<(LoginSetId, Asking), bool> {
        let tab = self.tabs.get_mut(&tab_id).ok_or(false)?;
        if tab.prompts.front().map(|asking| asking.prompt) != Some(prompt) {
            return Err(true);
        }
        let asking = tab.prompts.pop_front().ok_or(true)?;
        if !allow {
            for kind in &asking.kinds {
                if !tab.refused.contains(kind) {
                    tab.refused.push(*kind);
                }
            }
        }
        let window = tab.window;
        self.dirty.insert(window);
        Ok((tab.login_set, asking))
    }

    /// An origin may now use `allowed` in a login set: every request of
    /// its pages that waited for no more than that is taken away, in
    /// whatever tab. The shell's names for them.
    pub(crate) fn settle_allowed(
        &mut self,
        login_set: LoginSetId,
        origin: &str,
        allowed: &[PermissionKind],
    ) -> Vec<Settled> {
        let mut settled = Vec::new();
        for tab in self.tabs.values_mut() {
            if tab.login_set != login_set {
                continue;
            }
            let before = tab.prompts.len();
            tab.prompts.retain(|asking| {
                // What a page says wants nothing that can be allowed: it
                // waits for its own answer.
                let all = asking.origin == origin
                    && !asking.kinds.is_empty()
                    && asking.kinds.iter().all(|kind| allowed.contains(kind));
                if all {
                    settled.push(asking.settled());
                }
                !all
            });
            if tab.prompts.len() != before {
                self.dirty.insert(tab.window);
            }
        }
        settled
    }

    /// What a tab's page was just refused, it is refused wherever else it
    /// waits in that tab. The shell's names for those requests.
    pub(crate) fn settle_refused(&mut self, tab_id: TabId) -> Vec<Settled> {
        let Some(tab) = self.tabs.get_mut(&tab_id) else {
            return Vec::new();
        };
        let mut settled = Vec::new();
        let refused = tab.refused.clone();
        tab.prompts.retain(|asking| {
            let any = asking.kinds.iter().any(|kind| refused.contains(kind));
            if any {
                settled.push(asking.settled());
            }
            !any
        });
        settled
    }

    /// The page a web view showed is gone: whatever it was asking is over.
    /// The shell's names for the requests that waited.
    pub(crate) fn end_prompts(&mut self, web_view: WebViewId) -> Vec<Settled> {
        let Some(tab) = self.tab_of_mut(web_view) else {
            return Vec::new();
        };
        if tab.prompts.is_empty() {
            return Vec::new();
        }
        let ended = tab
            .prompts
            .drain(..)
            .map(|asking| asking.settled())
            .collect();
        let window = tab.window;
        self.dirty.insert(window);
        ended
    }

    /// The journal has so many closed tabs of a Space now (033): the
    /// snapshots of the windows that show it say whether there is one to
    /// bring back.
    pub(crate) fn set_closed_tabs(&mut self, space: SpaceId, count: usize) {
        let before = self.closed_tabs.insert(space, count).unwrap_or(0);
        if (before == 0) != (count == 0) {
            let showing: Vec<WindowId> = self
                .windows
                .iter()
                .filter(|(_, window)| window.space == space)
                .map(|(window, _)| *window)
                .collect();
            self.dirty.extend(showing);
        }
    }

    /// The Space a window shows.
    pub(crate) fn space_shown(&self, window: WindowId) -> Option<SpaceId> {
        self.windows.get(&window).map(|window| window.space)
    }

    /// The Spaces whose logins are `login_set`.
    pub(crate) fn spaces_of(&self, login_set: LoginSetId) -> Vec<SpaceId> {
        self.spaces
            .iter()
            .filter(|space| space.login_set == login_set)
            .map(|space| space.id)
            .collect()
    }

    /// What the journal is to keep of a tab the person is closing (033):
    /// its Space, its place in the row, and its address and title as the
    /// session keeps them (009). `None` for a tab there is not, and for one
    /// with no address of the web's: an empty tab is nothing to bring back.
    pub(crate) fn closing(&mut self, tab_id: TabId) -> Option<(SpaceId, u32, SavedTab)> {
        let (window, space) = self.tabs.get(&tab_id).map(|tab| (tab.window, tab.space))?;
        // Nothing of a private window is written (037): its closed tab is
        // not journalled, and is not brought back.
        if self.is_private_space(space) {
            return None;
        }
        // A Site that is closed is asleep, and still there (039): there is
        // nothing to bring back.
        if self.tabs.get(&tab_id)?.site.is_some() {
            return None;
        }
        let saved = self.tabs.get_mut(&tab_id)?.saved(false);
        if saved.url.is_empty() {
            return None;
        }
        let row = self.windows.get(&window)?.rows.get(&space)?;
        let place = row.tabs.iter().position(|id| *id == tab_id)?;
        Some((space, u32::try_from(place).ok()?, saved))
    }

    /// Brings a closed tab back into the row of the Space a window shows
    /// (033): at the place it had, or at the end when the row is shorter
    /// now; in front; asleep at its address, with the title it had, as a
    /// tab of the session comes back (009), so that waking it loads it.
    /// When the row's only tab is the empty one that was put there when the
    /// row's last tab was closed, the tab takes its place. An empty tab the
    /// person opened stays. `None` when there is no such window.
    pub(crate) fn reopen(
        &mut self,
        window_id: WindowId,
        place: u32,
        saved: &SavedTab,
    ) -> Option<TabId> {
        let window = self.windows.get_mut(&window_id)?;
        let space = window.space;
        let login_set = self.spaces.iter().find(|s| s.id == space)?.login_set;
        let row = window.rows.get_mut(&space)?;
        if only_a_stand_in(&self.tabs, row) {
            for gone in row.tabs.drain(..) {
                self.tabs.remove(&gone);
            }
        }
        let tab = TabId(self.ids.mint());
        let place = usize::try_from(place)
            .map_or(row.tabs.len(), |place| place.min(row.tabs.len()))
            .max(sites_in(&self.tabs, row));
        row.tabs.insert(place, tab);
        row.front = tab;
        self.tabs.insert(
            tab,
            Box::new(Tab::restored(
                window_id,
                space,
                self.engine,
                login_set,
                saved,
            )),
        );
        self.dirty.insert(window_id);
        Some(tab)
    }

    /// These web views have a download coming, each one that it started
    /// (052): their tabs are kept awake by it, and the others by none. (The
    /// windows are told by the count of their login set's downloads, which
    /// changes whenever this does.)
    pub(crate) fn set_downloading(&mut self, web_views: &[WebViewId]) {
        for tab in self.tabs.values_mut() {
            tab.downloading = tab
                .web_view
                .is_some_and(|web_view| web_views.contains(&web_view));
        }
    }

    /// So many downloads of a login set are coming now: the snapshots of
    /// the windows that show a Space of it say so.
    pub(crate) fn set_downloads_active(&mut self, login_set: LoginSetId, coming: u32) {
        let before = self.downloads_active.insert(login_set, coming).unwrap_or(0);
        if before != coming {
            let showing: Vec<WindowId> = self
                .windows
                .iter()
                .filter(|(_, window)| self.login_set_shown(window) == Some(login_set))
                .map(|(window, _)| *window)
                .collect();
            self.dirty.extend(showing);
        }
    }

    /// The login set of the Space a window shows.
    fn login_set_shown(&self, window: &Window) -> Option<LoginSetId> {
        self.space(window.space).map(|space| space.login_set)
    }

    /// The site of a tab's page, in its login set, and the zoom its web
    /// view was last told (012). `Err(false)` for no such tab, `Err(true)`
    /// for a tab with no page, or a page with no site.
    pub(crate) fn zoom_of(&self, tab: TabId) -> Result<(LoginSetId, String, u32), bool> {
        let tab = self.tabs.get(&tab).ok_or(false)?;
        tab.web_view.ok_or(true)?;
        let site = tab.site().ok_or(true)?;
        Ok((tab.login_set, site.to_owned(), tab.zoom))
    }

    /// A site was given a zoom in a login set: every tab there whose page
    /// is of the site has it. The web views to tell, in the order their
    /// tabs were opened; one that was told that zoom already is not told
    /// again.
    pub(crate) fn set_zoom(
        &mut self,
        login_set: LoginSetId,
        site: &str,
        percent: u32,
    ) -> Vec<WebViewId> {
        let mut to_tell = Vec::new();
        for tab in self.tabs.values_mut() {
            let Some(web_view) = tab.web_view else {
                continue;
            };
            if tab.login_set != login_set || tab.site() != Some(site) || tab.zoom == percent {
                continue;
            }
            tab.zoom = percent;
            self.dirty.insert(tab.window);
            to_tell.push(web_view);
        }
        to_tell
    }

    /// The page a web view now shows, for its zoom: its login set, its site
    /// when it has one, and the zoom the web view was last told.
    pub(crate) fn zoom_at(&self, web_view: WebViewId) -> Option<(LoginSetId, Option<String>, u32)> {
        let tab = self.tab_of(web_view)?;
        Some((tab.login_set, tab.site().map(str::to_owned), tab.zoom))
    }

    /// A web view is told a zoom.
    pub(crate) fn zoomed(&mut self, web_view: WebViewId, percent: u32) {
        let Some(tab) = self.tab_of_mut(web_view) else {
            return;
        };
        tab.zoom = percent;
        let window = tab.window;
        self.dirty.insert(window);
    }

    /// The web view of a tab: `Err(false)` for no such tab, `Err(true)` for
    /// a tab that has no web view yet.
    pub(crate) fn web_view_of(&self, tab: TabId) -> Result<WebViewId, bool> {
        self.tabs.get(&tab).ok_or(false)?.web_view.ok_or(true)
    }

    /// Guard's switches as they stand, with which web view is whose (067):
    /// what whoever answers the fast path is told. A web view's Space and
    /// logins are its tab's.
    pub(crate) fn guard_switches(&self) -> wt_core::GuardSwitches {
        let mut switches = self.guard.clone();
        switches.web_views = self
            .web_views
            .iter()
            .filter_map(|(web_view, tab)| {
                let tab = self.tabs.get(tab)?;
                Some((*web_view, (tab.space, tab.login_set)))
            })
            .collect();
        // And what is under no switch (077): the hosts gone on to in the
        // clear, and fake mode's host that is tried securely first.
        for (login_set, host) in &self.in_the_clear {
            switches
                .in_the_clear
                .entry(*login_set)
                .or_default()
                .insert(host.clone());
        }
        switches.secure_first_host = self
            .https_first_fake_host
            .then(|| crate::HTTPS_FIRST_FAKE_HOST.to_owned());
        // And which web view is a Site's, and which a Preview's (100), for
        // what is asked about a link pressed in either.
        let previews: BTreeMap<TabId, &Preview> = self
            .windows
            .values()
            .filter_map(|window| window.preview.as_ref())
            .map(|preview| (preview.tab, preview))
            .collect();
        switches.previews = self
            .web_views
            .iter()
            .filter_map(|(web_view, id)| {
                if let Some(preview) = previews.get(id) {
                    let role = PreviewRole::Preview {
                        scheme: preview.scheme.clone(),
                        site: preview.site.clone(),
                    };
                    return Some((*web_view, role));
                }
                let tab = self.tabs.get(id)?;
                tab.site.is_some().then_some((*web_view, PreviewRole::Site))
            })
            .collect();
        switches
    }

    /// Whose site's switch a tab would set (067): its logins, the site of
    /// the page it shows, and the tab's web view if it has one. `Err(false)`
    /// for a tab there is not, `Err(true)` for one that shows no page of a
    /// site.
    pub(crate) fn guard_site_of(
        &self,
        tab: TabId,
    ) -> Result<(LoginSetId, String, Option<WebViewId>), bool> {
        let tab = self.tabs.get(&tab).ok_or(false)?;
        let site = tab.site().ok_or(true)?;
        Ok((tab.login_set, site.to_owned(), tab.web_view))
    }

    /// Whether Guard is on for the page a tab shows, and which switch said
    /// so (067). `None` for a tab there is not.
    pub(crate) fn guard_for(&self, tab: TabId) -> Option<(bool, wt_core::SaidBy)> {
        let tab = self.tabs.get(&tab)?;
        Some(self.guard.for_page(tab.space, tab.login_set, tab.site()))
    }

    /// Whether an address handed in from outside the browser is cleaned
    /// (068) when it is opened in a window: under the switches of the Space
    /// the window shows, and everywhere's. It comes from no page, so no
    /// site's switch is its.
    pub(crate) fn cleans_from_outside(&self, window: WindowId) -> bool {
        let front = self
            .windows
            .get(&window)
            .and_then(Window::shown)
            .and_then(|row| self.tabs.get(&row.front));
        front.is_some_and(|tab| self.guard.for_page(tab.space, tab.login_set, None).0)
    }

    /// Whether a link of the page in a web view is cleaned (068) when it is
    /// opened in a tab of its own: when it leads to another site than the
    /// page's, and Guard is on for the page. Within one site nothing is
    /// cleaned.
    pub(crate) fn cleans_link_from(&self, web_view: WebViewId, to: &Address) -> bool {
        let Some(tab) = self
            .web_views
            .get(&web_view)
            .and_then(|id| self.tabs.get(id))
        else {
            return false;
        };
        tab.site() != to.site() && self.guard.for_page(tab.space, tab.login_set, tab.site()).0
    }

    /// Sets everywhere's switch for Guard (067). Every window is told.
    pub(crate) fn set_guard_everywhere(&mut self, on: bool) {
        self.guard.off_everywhere = !on;
        self.every_window_is_dirty();
    }

    /// Sets a Space's switch for Guard (067): on, off, or nothing said.
    /// Whether there is such a Space; a private window's is none.
    pub(crate) fn set_guard_space(&mut self, space: SpaceId, says: Option<bool>) -> bool {
        if !self.spaces.iter().any(|one| one.id == space) {
            return false;
        }
        match says {
            Some(on) => self.guard.spaces.insert(space, on),
            None => self.guard.spaces.remove(&space),
        };
        self.every_window_is_dirty();
        true
    }

    /// Sets a site's switch for Guard in a login set (067): on, off, or
    /// nothing said.
    pub(crate) fn set_guard_site(&mut self, login_set: LoginSetId, site: &str, says: Option<bool>) {
        let sites = self.guard.sites.entry(login_set).or_default();
        match says {
            Some(on) => sites.insert(site.to_owned(), on),
            None => sites.remove(site),
        };
        if sites.is_empty() {
            self.guard.sites.remove(&login_set);
        }
        self.every_window_is_dirty();
    }

    /// What every window is told may have changed.
    pub(crate) fn every_window_is_dirty(&mut self) {
        self.dirty.extend(self.windows.keys().copied());
    }

    /// The person asked for a link of a web view's page in a new tab (018).
    /// One is opened in the window of the tab that has the link, in its
    /// Space and login set, remembering where it was opened from: after that tab and
    /// whatever it opened before that still follows it, so that links
    /// opened one after another stand in that order; behind, or in front.
    /// The new tab, or `None` when the web view is no tab's.
    pub(crate) fn open_link_tab(&mut self, asking: WebViewId, background: bool) -> Option<TabId> {
        let opener_id = *self.web_views.get(&asking)?;
        let opener = self.tabs.get(&opener_id)?;
        let window_id = opener.window;
        let space = opener.space;
        let mut tab = Tab::new(window_id, space, opener.engine, opener.login_set);
        tab.opener = Some(opener_id);
        let place = self.place_after(window_id, space, opener_id)?;
        let row = self.windows.get_mut(&window_id)?.rows.get_mut(&space)?;
        let tab_id = TabId(self.ids.mint());
        row.tabs.insert(place, tab_id);
        if !background {
            row.front = tab_id;
        }
        self.tabs.insert(tab_id, Box::new(tab));
        self.dirty.insert(window_id);
        Some(tab_id)
    }

    /// Where a tab opened from `opener`'s page goes in a row (018): after
    /// it, and after whatever it opened before that still follows it, so
    /// that links opened one after another stand in that order; and never
    /// among the row's Sites. `None` for a row there is not.
    fn place_after(&self, window_id: WindowId, space: SpaceId, opener: TabId) -> Option<usize> {
        let row = self.windows.get(&window_id)?.rows.get(&space)?;
        let mut place = row
            .tabs
            .iter()
            .position(|id| *id == opener)
            .map_or(row.tabs.len(), |index| index + 1);
        while row
            .tabs
            .get(place)
            .and_then(|id| self.tabs.get(id))
            .is_some_and(|next| next.opener == Some(opener))
        {
            place += 1;
        }
        Some(place.max(sites_in(&self.tabs, row)))
    }

    /// A link pressed in a web view's page opens in a Preview over its tab
    /// (100): where the tab is a Site (a Favourite is one), in front of the
    /// row its window shows, sent nowhere by the person, with no Preview over
    /// it already, and its page is of a site the link leads away from (073).
    /// A tab of the core's own is made for it, in no row, with the tab's
    /// logins, and the window says it. The new tab, which is then to load
    /// the link; or `None` where there is to be no Preview.
    pub(crate) fn open_preview(&mut self, asking: WebViewId, link: &Address) -> Option<TabId> {
        let from_id = *self.web_views.get(&asking)?;
        let from = self.tabs.get(&from_id)?;
        if from.site.is_none() || from.pending.is_some() {
            return None;
        }
        let page = from.committed.as_ref()?;
        if !leads_elsewhere(page, link) {
            return None;
        }
        let site = page.site()?.to_owned();
        let scheme = page.scheme().to_owned();
        let user_loads = from.user_loads;
        let window_id = from.window;
        let tab = Tab::new(window_id, from.space, from.engine, from.login_set);
        let window = self.windows.get_mut(&window_id)?;
        if window.shown()?.front != from_id || window.preview.is_some() {
            return None;
        }
        let tab_id = TabId(self.ids.mint());
        window.preview = Some(Preview {
            tab: tab_id,
            from: from_id,
            scheme,
            site,
            user_loads,
        });
        self.tabs.insert(tab_id, Box::new(tab));
        self.dirty.insert(window_id);
        Some(tab_id)
    }

    /// Keeps a window's Preview as a tab of its row (100): where a link of
    /// the tab it came from, opened in a tab of its own, would go (018), and
    /// in front, with its web view, its page and its history. `None` for a
    /// window there is not; `Some(false)` where it has no Preview.
    pub(crate) fn keep_preview(&mut self, window_id: WindowId) -> Option<bool> {
        let window = self.windows.get(&window_id)?;
        let Some(preview) = window.preview.clone() else {
            return Some(false);
        };
        let space = window.space;
        let place = self.place_after(window_id, space, preview.from)?;
        let row = self.windows.get_mut(&window_id)?.rows.get_mut(&space)?;
        row.tabs.insert(place, preview.tab);
        row.front = preview.tab;
        if let Some(window) = self.windows.get_mut(&window_id) {
            window.preview = None;
        }
        if let Some(tab) = self.tabs.get_mut(&preview.tab) {
            tab.opener = Some(preview.from);
        }
        self.dirty.insert(window_id);
        Some(true)
    }

    /// Closes a window's Preview (100): its tab goes, and its web view is
    /// given back to be destroyed. `None` for a window there is not;
    /// `Some(None)` where it has no Preview, or one that had no web view yet.
    pub(crate) fn close_preview(&mut self, window_id: WindowId) -> Option<Option<WebViewId>> {
        let window = self.windows.get_mut(&window_id)?;
        let Some(preview) = window.preview.take() else {
            return Some(None);
        };
        self.dirty.insert(window_id);
        Some(self.drop_preview_tab(preview.tab))
    }

    /// Closes the Preview over a tab (100), where there is one: its web
    /// view, to be destroyed.
    pub(crate) fn close_preview_over(&mut self, from: TabId) -> Option<WebViewId> {
        let window_id = self
            .windows
            .iter()
            .find(|(_, window)| {
                window
                    .preview
                    .as_ref()
                    .is_some_and(|preview| preview.from == from)
            })
            .map(|(id, _)| *id)?;
        self.close_preview(window_id).flatten()
    }

    /// The window whose Preview a tab is (100), if it is one.
    fn window_of_preview(&self, tab_id: TabId) -> Option<WindowId> {
        self.windows
            .iter()
            .find(|(_, window)| {
                window
                    .preview
                    .as_ref()
                    .is_some_and(|preview| preview.tab == tab_id)
            })
            .map(|(id, _)| *id)
    }

    /// A Preview's tab goes (100). It was in no row, and nothing of it goes
    /// in the journal of closed tabs; what was kept of its state goes with
    /// it. Its web view, to be destroyed.
    fn drop_preview_tab(&mut self, tab_id: TabId) -> Option<WebViewId> {
        let tab = self.tabs.remove(&tab_id)?;
        self.states_to_drop.extend(tab.kept);
        let web_view = tab.web_view?;
        self.web_views.remove(&web_view);
        Some(web_view)
    }

    /// Opens a Quick window (101) from `from`: the window an address from
    /// outside was handed to, or a Quick window whose page opened another. A
    /// window of the core's with one tab, in no row and kept nowhere, in the
    /// logins of `space`. The window and its tab, which is then to load what
    /// it was opened for; `None` for a Space there is not, and a private
    /// one.
    pub(crate) fn open_quick_window(
        &mut self,
        from: WindowId,
        space: SpaceId,
    ) -> Option<(WindowId, TabId)> {
        if self.is_private_space(space) {
            return None;
        }
        let login_set = self.logins_of_space(space)?;
        let window = WindowId(self.ids.mint());
        let tab = TabId(self.ids.mint());
        self.tabs.insert(
            tab,
            Box::new(Tab::new(window, space, self.engine, login_set)),
        );
        let layout = self.layout;
        self.windows.insert(
            window,
            Window {
                space,
                rows: BTreeMap::new(),
                layout,
                preview: None,
                printing: None,
                quick: Some(Quick {
                    tab,
                    from,
                    opened: Vec::new(),
                }),
            },
        );
        self.dirty.insert(window);
        Some((window, tab))
    }

    /// The Quick window a tab is the one tab of (101), where it is one's.
    pub(crate) fn quick_window_of_tab(&self, tab_id: TabId) -> Option<WindowId> {
        let window = self.tabs.get(&tab_id)?.window;
        self.windows
            .get(&window)?
            .quick
            .as_ref()
            .filter(|quick| quick.tab == tab_id)
            .map(|_| window)
    }

    /// A Quick window's Space and the window it was opened from (101);
    /// `None` for a window there is not, and one that is no Quick window.
    pub(crate) fn quick_window(&self, window_id: WindowId) -> Option<(SpaceId, WindowId)> {
        let window = self.windows.get(&window_id)?;
        let quick = window.quick.as_ref()?;
        Some((window.space, quick.from))
    }

    /// Whether a window is a Quick window (101).
    pub(crate) fn is_quick_window(&self, window_id: WindowId) -> bool {
        self.windows
            .get(&window_id)
            .is_some_and(|window| window.quick.is_some())
    }

    /// Whether a window is open, and is neither private nor a Quick window:
    /// one a Quick window's tab can go into (101).
    pub(crate) fn is_ordinary_window(&self, window_id: WindowId) -> bool {
        self.windows
            .get(&window_id)
            .is_some_and(|window| window.quick.is_none() && !self.is_private_space(window.space))
    }

    /// A Quick window's page opened another (101): it is said in the
    /// opener's snapshot until a shell subscribes to it.
    pub(crate) fn quick_window_opened(&mut self, opener: WindowId, opened: WindowId) {
        if let Some(quick) = self
            .windows
            .get_mut(&opener)
            .and_then(|window| window.quick.as_mut())
        {
            quick.opened.push(opened);
            self.dirty.insert(opener);
        }
    }

    /// A shell has subscribed to a window: where a Quick window's page
    /// opened it (101), that window says it no more.
    pub(crate) fn subscribed_to(&mut self, window_id: WindowId) {
        let openers: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(_, window)| {
                window
                    .quick
                    .as_ref()
                    .is_some_and(|quick| quick.opened.contains(&window_id))
            })
            .map(|(id, _)| *id)
            .collect();
        for opener in openers {
            if let Some(quick) = self
                .windows
                .get_mut(&opener)
                .and_then(|window| window.quick.as_mut())
            {
                quick.opened.retain(|opened| *opened != window_id);
            }
            self.dirty.insert(opener);
        }
    }

    /// Moves a Quick window's tab into its Space (101), in `to`, a window
    /// that is open, is not private, and shows that Space: after the tab in
    /// front, where a link of that tab opened in a tab of its own would go
    /// (018), and in front. Its web view, its page and its history go with
    /// it: the logins are the Space's already. The Quick window is then
    /// closed by the core. The web views to destroy (of the Quick windows
    /// its page opened that no shell has drawn); `None`, with nothing
    /// changed, for a window that is no Quick window, and a `to` that does
    /// not show its Space.
    pub(crate) fn move_quick_tab(
        &mut self,
        quick_id: WindowId,
        to: WindowId,
    ) -> Option<Vec<WebViewId>> {
        let (space, _) = self.quick_window(quick_id)?;
        let tab_id = self.windows.get(&quick_id)?.quick.as_ref()?.tab;
        if !self.is_ordinary_window(to) || self.space_shown(to) != Some(space) {
            return None;
        }
        let front = self.front_tab(to)?;
        let place = self.place_after(to, space, front)?;
        let row = self.windows.get_mut(&to)?.rows.get_mut(&space)?;
        row.tabs.insert(place.min(row.tabs.len()), tab_id);
        row.front = tab_id;
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.window = to;
            // Its time out of sight (049) begins in the row it is now in.
            tab.shown_at = None;
        }
        self.dirty.insert(to);
        Some(self.end_quick_window(quick_id))
    }

    /// Ends a Quick window the core closes itself (101): its tab has gone
    /// into its Space, or is to go. Its tab, where it is its own still, goes
    /// with it; so do the Quick windows its page opened that no shell has
    /// drawn. Its subscribers are told it is closed. The web views to
    /// destroy.
    pub(crate) fn end_quick_window(&mut self, window_id: WindowId) -> Vec<WebViewId> {
        let Some(window) = self.windows.remove(&window_id) else {
            return Vec::new();
        };
        let mut web_views = Vec::new();
        if let Some(quick) = window.quick {
            if self
                .tabs
                .get(&quick.tab)
                .is_some_and(|tab| tab.window == window_id)
            {
                web_views.extend(self.drop_preview_tab(quick.tab));
            }
            for opened in quick.opened {
                web_views.extend(self.close_window(opened).into_iter().flatten());
            }
        }
        self.dirty.remove(&window_id);
        self.closed.push(window_id);
        self.ended.push(window_id);
        web_views
    }

    /// A Quick window's page opened another (101), a link asked for in a tab
    /// of its own or, with `web_view`, a window its script opened: a Quick
    /// window of its own, from the window the opener was opened from, in the
    /// same logins, said in the opener's snapshot until a shell subscribes
    /// to it. The new window and its tab; `None` where `opener` is no Quick
    /// window's tab, or `web_view` is one a tab has already.
    pub(crate) fn open_quick_window_from(
        &mut self,
        opener: TabId,
        web_view: Option<WebViewId>,
    ) -> Option<(WindowId, TabId)> {
        if web_view.is_some_and(|new| self.web_views.contains_key(&new)) {
            return None;
        }
        let opener_window = self.quick_window_of_tab(opener)?;
        let (space, from) = self.quick_window(opener_window)?;
        let (window, tab_id) = self.open_quick_window(from, space)?;
        if let Some(tab) = self.tabs.get_mut(&tab_id) {
            tab.opener = Some(opener);
            // A window a page opened is the page's to close (006); a link
            // the person asked for is not.
            tab.opened_by_page = web_view.is_some();
            tab.web_view = web_view;
        }
        if let Some(new) = web_view {
            self.web_views.insert(new, tab_id);
        }
        self.quick_window_opened(opener_window, window);
        Some((window, tab_id))
    }

    /// Ends each Quick window whose tab is its own no more (101): closed by
    /// its page or with its Space, or moved to a window's row; and each whose
    /// Space is gone. Done before the windows are told of what changed. The
    /// web views to destroy.
    pub(crate) fn settle_quick_windows(&mut self) -> Vec<WebViewId> {
        let ended: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(id, window)| {
                window.quick.as_ref().is_some_and(|quick| {
                    self.space(window.space).is_none()
                        || self
                            .tabs
                            .get(&quick.tab)
                            .is_none_or(|tab| tab.window != **id)
                })
            })
            .map(|(id, _)| *id)
            .collect();
        ended
            .into_iter()
            .flat_map(|window| self.end_quick_window(window))
            .collect()
    }

    /// A Preview's page went back to the site its link was pressed in
    /// (100): the Preview closes. The tab it came from, which is to load
    /// the address, with the Preview's web view to destroy; `None` where
    /// `web_view` is no Preview's.
    pub(crate) fn preview_came_back(
        &mut self,
        web_view: WebViewId,
    ) -> Option<(TabId, Option<WebViewId>)> {
        let tab_id = *self.web_views.get(&web_view)?;
        let window_id = self.window_of_preview(tab_id)?;
        let preview = self.windows.get_mut(&window_id)?.preview.take()?;
        self.dirty.insert(window_id);
        let destroy = self.drop_preview_tab(preview.tab);
        Some((preview.from, destroy))
    }

    /// Closes each Preview that is a look no longer (100 D6): its tab is
    /// gone, is not in front of the row its window shows, sleeps, or was
    /// sent somewhere by the person. The web views to destroy.
    pub(crate) fn settle_previews(&mut self) -> Vec<WebViewId> {
        let ending: Vec<WindowId> = self
            .windows
            .iter()
            .filter_map(|(id, window)| {
                let preview = window.preview.as_ref()?;
                let in_front = window.shown().is_some_and(|row| row.front == preview.from);
                // Awake, and sent nowhere by the person since, if only for a
                // moment: a load the engine has ended by now has been begun
                // all the same. (A tab has a load of the person's pending
                // only once one is begun, which is counted.)
                let looked_over = self.tabs.get(&preview.from).is_some_and(|from| {
                    from.web_view.is_some() && from.user_loads == preview.user_loads
                });
                (!(in_front && looked_over)).then_some(*id)
            })
            .collect();
        ending
            .into_iter()
            .filter_map(|window| self.close_preview(window).flatten())
            .collect()
    }

    /// A page asked for a new window, and the shell made `new` for it (006).
    /// With a gesture, from a tab that is here, the web view is adopted: a
    /// new tab has it, after the tab that asked and in front. Otherwise it
    /// is refused, and this returns it to be destroyed. An id the shell had
    /// no right to choose is not acted on at all.
    fn new_window(
        &mut self,
        asking: WebViewId,
        new: WebViewId,
        user_gesture: bool,
    ) -> Option<WebViewId> {
        if !new.is_the_shells() || self.web_views.contains_key(&new) {
            return None;
        }
        let refused = Some(new);
        if !user_gesture {
            return refused;
        }
        let Some(opener_id) = self.web_views.get(&asking).copied() else {
            return refused;
        };
        let Some(opener) = self.tabs.get(&opener_id) else {
            return refused;
        };
        let window_id = opener.window;
        let space = opener.space;
        // A Quick window's page opens a Quick window of its own (101).
        if self.quick_window_of_tab(opener_id).is_some() {
            return match self.open_quick_window_from(opener_id, Some(new)) {
                Some(_) => None,
                None => refused,
            };
        }
        let mut tab = Tab::new(window_id, space, opener.engine, opener.login_set);
        tab.web_view = Some(new);
        tab.opener = Some(opener_id);
        tab.opened_by_page = true;
        let row = self
            .windows
            .get_mut(&window_id)
            .and_then(|window| window.rows.get_mut(&space));
        let Some(row) = row else {
            return refused;
        };
        let tab_id = TabId(self.ids.mint());
        let place = row
            .tabs
            .iter()
            .position(|id| *id == opener_id)
            .map_or(row.tabs.len(), |index| index + 1)
            .max(sites_in(&self.tabs, row));
        row.tabs.insert(place, tab_id);
        row.front = tab_id;
        self.tabs.insert(tab_id, Box::new(tab));
        self.web_views.insert(new, tab_id);
        self.dirty.insert(window_id);
        None
    }

    /// A page asked for its own window to be closed. A tab a page opened is
    /// closed, and its web view is returned to be destroyed; a tab the user
    /// opened is not a page's to close.
    fn close_requested(&mut self, web_view: WebViewId) -> Option<WebViewId> {
        let tab_id = *self.web_views.get(&web_view)?;
        let tab = self.tabs.get(&tab_id)?;
        if !tab.opened_by_page {
            return None;
        }
        // A page that is being printed, or saved as a PDF (105 §3.4), is
        // closed when that ends: `print(); close();` would otherwise close
        // it from under its print. Wherever it is printed: its tab may have
        // gone to another window since (097).
        if let Some(printing) = self
            .windows
            .values_mut()
            .filter_map(|window| window.printing.as_mut())
            .find(|printing| printing.web_view == web_view)
        {
            printing.close_held = true;
            return None;
        }
        self.close_tab(tab_id).flatten()
    }

    /// Whether a web view is a window a page opened that has nothing to show
    /// and nowhere to go: no page has ever owned it, and the user has sent
    /// its tab nowhere.
    fn has_nothing_to_show(&self, web_view: WebViewId) -> bool {
        self.web_views
            .get(&web_view)
            .and_then(|tab_id| self.tabs.get(tab_id))
            .is_some_and(|tab| tab.opened_by_page && !tab.had_page && tab.pending.is_none())
    }

    /// The tab a web view is the web view of.
    pub(crate) fn tab_id_of(&self, web_view: WebViewId) -> Option<TabId> {
        self.web_views.get(&web_view).copied()
    }

    fn tab_of(&self, web_view: WebViewId) -> Option<&Tab> {
        self.web_views
            .get(&web_view)
            .and_then(|tab_id| self.tabs.get(tab_id))
            .map(|tab| &**tab)
    }

    fn tab_of_mut(&mut self, web_view: WebViewId) -> Option<&mut Tab> {
        self.web_views
            .get(&web_view)
            .and_then(|tab_id| self.tabs.get_mut(tab_id))
            .map(|tab| &mut **tab)
    }

    /// Where a tab's failed load may be gone on to (026 §3): its web view,
    /// the address that failed, and the tab's login set. `Err(false)` for no
    /// such tab; `Err(true)` for a tab whose failed load is not one that may
    /// be gone on with.
    pub(crate) fn passable(&self, tab: TabId) -> Result<(WebViewId, Address, LoginSetId), bool> {
        let tab = self.tabs.get(&tab).ok_or(false)?;
        let address = tab.passable.clone().ok_or(true)?;
        let web_view = tab.web_view.ok_or(true)?;
        Ok((web_view, address, tab.login_set))
    }

    /// A person went on past the certificate of `origin` in a login set
    /// (026): its pages are marked not secure from now, in every window.
    pub(crate) fn except(&mut self, login_set: LoginSetId, origin: String) {
        if self.exceptions.insert((login_set, origin)) {
            self.dirty.extend(self.windows.keys().copied());
        }
    }

    /// There is no such exception after all: the adapter held nothing to
    /// let through.
    pub(crate) fn unexcept(&mut self, login_set: LoginSetId, origin: &str) {
        if self.exceptions.remove(&(login_set, origin.to_owned())) {
            self.dirty.extend(self.windows.keys().copied());
        }
    }

    /// The login set a window's history is: that of the Space it shows.
    pub(crate) fn history_of(&self, window: WindowId) -> Option<LoginSetId> {
        self.login_set_shown(self.windows.get(&window)?)
    }

    /// The open tabs to offer for what is typed in a window's address field
    /// (038): those of the row the window shows whose page has every word
    /// typed in its title or its address, in the row's order, at most
    /// `limit`. Never the tab in front, which is where the person is; nor a
    /// tab that shows no page of the web's, which has nothing to find. Each
    /// with its page's address and title. `None` when there is no such
    /// window.
    pub(crate) fn tabs_offered(
        &self,
        window: WindowId,
        text: &str,
        limit: usize,
    ) -> Option<Vec<(TabId, Address, String)>> {
        let window = self.windows.get(&window)?;
        let typed = typed_words(text);
        let Some(row) = window.rows.get(&window.space) else {
            return Some(Vec::new());
        };
        let offered = row
            .tabs
            .iter()
            .filter(|id| **id != row.front)
            .filter_map(|id| {
                let tab = self.tabs.get(id)?;
                let address = tab.page()?;
                (matches!(address.scheme(), "http" | "https")
                    && all_found(&typed, &[&tab.title, address.as_str()]))
                .then(|| (*id, address.clone(), tab.title.clone()))
            })
            .take(limit)
            .collect();
        Some(offered)
    }

    /// A Space's time (049), in seconds; nought for never.
    pub(crate) fn tidy_time(&self, space: SpaceId) -> u32 {
        self.tidy_after.get(&space).copied().unwrap_or(0)
    }

    /// Gives a Space its time, in seconds; nought for never.
    pub(crate) fn set_tidy_time(&mut self, space: SpaceId, seconds: u32) {
        if seconds == 0 {
            self.tidy_after.remove(&space);
        } else {
            self.tidy_after.insert(space, seconds);
        }
    }

    /// Some Space is tidied: there is something to look for.
    pub(crate) fn tidies(&self) -> bool {
        !self.tidy_after.is_empty()
    }

    /// Looks for tabs to tidy (049): each a tab that is no Site, shows a page
    /// of the web's, is not in front of its row nor shown beside the tab
    /// that is (084), and was last in front its Space's time ago or longer. What the Archive is to list of each. None
    /// is taken out of its row here: a tab goes once the Archive has it.
    ///
    /// A tab's time is counted from when it was last seen in front: a tab
    /// that has left the front since the last look, and one that has not
    /// been looked at before, start theirs now. Nothing in a Space with no
    /// time, and nothing of a private window (037), is looked at.
    pub(crate) fn tidy(&mut self, now: Timestamp) -> Vec<Tidied> {
        let mut in_front = Vec::new();
        let mut starting = Vec::new();
        let mut due = Vec::new();
        for window in self.windows.values() {
            for (space, row) in &window.rows {
                let Some(after) = self.tidy_after.get(space) else {
                    continue;
                };
                if self.is_private_space(*space) {
                    continue;
                }
                let limit = i64::from(*after).saturating_mul(1_000);
                let together = shown_together(row);
                for id in &row.tabs {
                    let Some(tab) = self.tabs.get(id) else {
                        continue;
                    };
                    if together.contains(id) {
                        in_front.push(*id);
                        continue;
                    }
                    match tab.shown_at {
                        Some(at) if !tab.fronted => {
                            let web = tab.shown().is_some_and(|address| {
                                matches!(address.scheme(), "http" | "https")
                            });
                            if tab.site.is_none() && web && now.0.saturating_sub(at.0) >= limit {
                                due.push(*id);
                            }
                        }
                        _ => starting.push(*id),
                    }
                }
            }
        }
        for id in in_front {
            if let Some(tab) = self.tabs.get_mut(&id) {
                tab.fronted = true;
            }
        }
        for id in starting {
            if let Some(tab) = self.tabs.get_mut(&id) {
                tab.fronted = false;
                tab.shown_at = Some(now);
            }
        }
        due.into_iter()
            .filter_map(|id| {
                let tab = self.tabs.get_mut(&id)?;
                let space = tab.space;
                let saved = tab.saved(false);
                Some(Tidied {
                    tab: id,
                    space,
                    url: saved.url,
                    title: saved.title,
                })
            })
            .collect()
    }

    /// The Space a window shows, when it is one whose Archive is kept: not
    /// a private window's (037). `None` when there is no such window; `Some(None)`
    /// for a private one.
    pub(crate) fn archive_of(&self, window: WindowId) -> Option<Option<SpaceId>> {
        let window = self.windows.get(&window)?;
        // A Quick window has no row to bring a tab back to (101).
        if window.quick.is_some() {
            return None;
        }
        let space = window.space;
        Some((!self.is_private_space(space)).then_some(space))
    }

    /// The Spaces to offer for what is typed in a window's address field
    /// (048): those whose names have every word typed, in the Spaces' order,
    /// at most `limit`. Never the Space the window shows, which is where the
    /// person is; nor the Space the app made itself, which has no name of
    /// its own (its word is the shell's); and none to a private window,
    /// which has no Space (037). Each with its name.
    pub(crate) fn spaces_offered(
        &self,
        window: WindowId,
        text: &str,
        limit: usize,
    ) -> Vec<(SpaceId, String)> {
        let Some(shown) = self.windows.get(&window).map(|window| window.space) else {
            return Vec::new();
        };
        if self.is_private_space(shown) {
            return Vec::new();
        }
        let typed = typed_words(text);
        self.spaces
            .iter()
            .filter(|space| space.id != shown && all_found(&typed, &[&space.name]))
            .take(limit)
            .map(|space| (space.id, space.name.clone()))
            .collect()
    }

    /// The visit to write for the page a web view now shows (008): its login
    /// set and address. `None` when the page is not a visit: it has no
    /// address of the web's, or it is the visit the tab is already at (the
    /// same address again, straight after).
    pub(crate) fn visit_to_record(&self, web_view: WebViewId) -> Option<(LoginSetId, String)> {
        let tab = self.tab_of(web_view)?;
        // Nothing a private window visits is written (037).
        if self.is_private(tab.login_set) {
            return None;
        }
        let address = tab.committed.as_ref()?;
        if !matches!(address.scheme(), "http" | "https") {
            return None;
        }
        let url = address.as_str();
        if tab.visit.as_ref().is_some_and(|visit| visit.url == url) {
            return None;
        }
        Some((tab.login_set, url.to_owned()))
    }

    /// The store has written the page a web view shows as the visit `id`.
    pub(crate) fn visit_recorded(&mut self, web_view: WebViewId, id: i64, url: String) {
        if let Some(tab) = self.tab_of_mut(web_view) {
            tab.visit = Some(TabVisit {
                id,
                url,
                title: String::new(),
                titled: false,
                latest: String::new(),
            });
        }
    }

    /// The title to write for a web view's visit, and the visit: when the
    /// page has said its first title since the visit was written, or, with
    /// `leaving`, when the tab goes on and the last title the page said is
    /// no longer the one written. A page that changes its title all the time
    /// costs the store two writes. No title is never written.
    pub(crate) fn title_to_write(
        &mut self,
        web_view: WebViewId,
        leaving: bool,
    ) -> Option<(i64, String)> {
        let tab = self.tab_of_mut(web_view)?;
        let said = tab.title.clone();
        let visit = tab.visit.as_mut()?;
        if !said.is_empty() {
            visit.latest = said;
        }
        if visit.latest.is_empty() || visit.title == visit.latest || (visit.titled && !leaving) {
            return None;
        }
        visit.title.clone_from(&visit.latest);
        visit.titled = true;
        Some((visit.id, visit.latest.clone()))
    }

    /// Every tab forgets which visit its page is: history was forgotten, and
    /// a title must not be written to a visit that is gone, nor a reload be
    /// taken for a visit that is no longer there.
    ///
    /// And the tabs of the login set whose history it was lose their kept
    /// states (051): a state holds the list a tab goes back through, which
    /// is what was visited. One that has a web view is asked for no other
    /// until it has another web view: the one it has still holds that list.
    pub(crate) fn visits_forgotten(&mut self, login_set: LoginSetId) {
        for tab in self.tabs.values_mut() {
            tab.visit = None;
            if tab.login_set == login_set {
                self.states_to_drop.extend(tab.kept.take());
                tab.withheld = tab.web_view;
                // Nor is a picture of a page that was visited shown (059).
                if tab.waking.take().is_some() {
                    self.dirty.insert(tab.window);
                }
            }
        }
    }

    /// Whether an address a web view's page asked for may be handed to the
    /// system (007), as far as who asked goes: the web view must be a tab's,
    /// and a person must have asked. A window a page opened exists only
    /// because somebody clicked, so the first address of one that has had no
    /// page counts as asked for, once.
    pub(crate) fn may_open_outside(&mut self, web_view: WebViewId, user_gesture: bool) -> bool {
        let carried = self.has_nothing_to_show(web_view);
        let Some(tab) = self
            .web_views
            .get(&web_view)
            .and_then(|tab_id| self.tabs.get_mut(tab_id))
        else {
            return false;
        };
        if user_gesture {
            return true;
        }
        if carried && !tab.click_spent {
            tab.click_spent = true;
            return true;
        }
        false
    }

    /// A shell's report about a web view. One the model no longer has (its
    /// window closed while the report was on its way) is ignored. Returns a
    /// web view the shell must now be told to destroy, when the report
    /// leaves one that no tab has.
    pub(crate) fn apply(
        &mut self,
        web_view: WebViewId,
        event: engine_event::Kind,
    ) -> Option<WebViewId> {
        match event {
            engine_event::Kind::NewWindowRequested(asked) => {
                return self.new_window(
                    web_view,
                    WebViewId(asked.new_web_view_id),
                    asked.user_gesture,
                );
            }
            engine_event::Kind::CloseRequested(_) => return self.close_requested(web_view),
            // The only place a window a page opened was going was refused,
            // and nothing else is loading in it: its tab is closed, as if
            // the window had not been opened. (A load that was stopped or
            // replaced ends as cancelled too, and closes nothing. Nor does
            // a navigation refused to be tried securely first, 077: the
            // window is on its way to the secure address.)
            engine_event::Kind::NavigationFailed(ref failed)
                if failed.refused
                    && self.has_nothing_to_show(web_view)
                    && !self
                        .tab_of(web_view)
                        .is_some_and(|tab| tab.is_anothers_end(&failed.url)) =>
            {
                let tab_id = *self.web_views.get(&web_view)?;
                return self.close_tab(tab_id).flatten();
            }
            _ => {}
        }
        // A web view no tab has: nothing changes, and nothing is destroyed.
        let tab_id = *self.web_views.get(&web_view)?;
        // The page's word of what it does, and whether a window shows its tab
        // in a row as it says it (111).
        let said = matches!(event, engine_event::Kind::PageActivityChanged(_));
        let shown = said && self.shown_in_rows().contains(&tab_id);
        let tab = self.tabs.get_mut(&tab_id)?;
        let before = tab.clone();
        tab.apply(event);
        // A sound that begins is the one that began last (110).
        if tab.activity.sound && !before.activity.sound {
            self.sound_turns += 1;
            tab.sound_began = self.sound_turns;
        }
        // And so is a page that goes full screen (112).
        if tab.activity.full_screen && !before.activity.full_screen {
            self.full_screen_turns += 1;
            tab.full_screen_began = self.full_screen_turns;
        }
        // A video that goes into picture in picture while its tab is shown in
        // no row, or after the core asked and before its page said anything
        // else, the core put there: the tab shown again brings it back (111
        // D2), and so does a person who came straight back before it went.
        // One that goes there while its tab is shown, unasked, is the
        // person's or the page's. One that comes back while its tab is shown,
        // and not as the core asked, the person brought back: the tab's next
        // leaving does not send it there again (D5). (A video that went with
        // its page, as another commits or its renderer goes, was not shown as
        // the page said anything: nobody brought it back.)
        if tab.activity.picture && !before.activity.picture {
            tab.picture_by_core = !shown || before.picture_asked == Some(true);
        }
        if before.activity.picture && !tab.activity.picture {
            tab.picture_kept_back = shown && before.picture_asked != Some(false);
        }
        // A state is of the page the tab was on when it was asked (051): a
        // tab that has gone on to another page has none, until it is asked
        // again.
        let stale = if tab.commits == before.commits {
            None
        } else {
            tab.kept.take()
        };
        if *tab != before {
            self.dirty.insert(tab.window);
        }
        self.states_to_drop.extend(stale);
        None
    }

    /// The web view of the page a tab shows, where Guard is on for that
    /// page (083): whose refused requests there are to count. None for a tab
    /// there is none of, one with no web view (asleep, or never loaded), one
    /// that shows no page yet, and a page Guard is off for.
    pub(crate) fn web_view_under_guard(&self, tab: TabId) -> Option<WebViewId> {
        let tab = self.tabs.get(&tab)?;
        tab.committed.as_ref()?;
        let (on, _) = self.guard.for_page(tab.space, tab.login_set, tab.site());
        if on { tab.web_view } else { None }
    }

    /// Guard, for the page a tab shows (067): by the nearest switch that
    /// says; and what each of the three says, with the name the page's site
    /// goes by, for a panel that is drawn from it (078).
    fn guard_view(&self, tab: &Tab) -> wt_proto::v1::GuardView {
        use wt_proto::v1::{GuardLevel, GuardSwitch};
        let switch = |says: Option<bool>| match says {
            Some(true) => GuardSwitch::On,
            Some(false) => GuardSwitch::Off,
            None => GuardSwitch::Unspecified,
        };
        let site = tab.site();
        let (on, said_by) = self.guard.for_page(tab.space, tab.login_set, site);
        let says = self.guard.each(tab.space, tab.login_set, site);
        wt_proto::v1::GuardView {
            on,
            said_by: match said_by {
                wt_core::SaidBy::Everywhere => GuardLevel::Everywhere,
                wt_core::SaidBy::Space => GuardLevel::Space,
                wt_core::SaidBy::Site => GuardLevel::Site,
            } as i32,
            site: switch(says.site) as i32,
            space: switch(says.space) as i32,
            everywhere_on: says.everywhere,
            site_name: site.unwrap_or_default().to_owned(),
        }
    }

    /// A tab as a window is told of it when it shows the tab's page: its
    /// view, with a page whose certificate the person went on past never
    /// shown as secure (026 §3), whatever its address says.
    fn page_view(&self, id: TabId, tab: &Tab) -> TabView {
        let mut view = tab.view(id);
        let excepted = tab
            .shown()
            .and_then(Address::origin)
            .is_some_and(|origin| self.exceptions.contains(&(tab.login_set, origin)));
        if excepted && let Some(address) = &mut view.address {
            address.security = address_view::Security::Insecure as i32;
        }
        view
    }

    pub(crate) fn window_snapshot(&self, window_id: WindowId) -> Option<WindowSnapshot> {
        let window = self.windows.get(&window_id)?;
        if let Some(quick) = &window.quick {
            return self.quick_window_snapshot(window_id, window, quick);
        }
        let space = self.space(window.space)?;
        let private = self.is_private_space(space.id);
        let row = window.shown()?;
        let front = self.tabs.get(&row.front)?;
        let mut view = self.page_view(row.front, front);
        view.guard = Some(self.guard_view(front));
        // The pages shown side by side (084), when the tab in front is of a
        // split: each as the window would say it were it the one in use.
        let together = shown_together(row);
        // And each one's share of the width (092).
        let shares = split_of(row, row.front).map_or_else(Vec::new, |split| split.shares.clone());
        let panes: Vec<Pane> = if together.len() > 1 {
            together
                .iter()
                .zip(shares.into_iter().chain(std::iter::repeat(0)))
                .filter_map(|(id, share)| {
                    let shown = self.page_view(*id, self.tabs.get(id)?);
                    Some(Pane {
                        tab_id: shown.tab_id,
                        web_view_id: shown.web_view_id,
                        address: shown.address,
                        title: shown.title,
                        load_state: shown.load_state,
                        share,
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        // The split each tab is of: gone over once, and not for every tab.
        let splits: BTreeMap<TabId, u64> = row
            .splits
            .iter()
            .flat_map(|split| split.tabs.iter().map(move |tab| (*tab, split.id)))
            .collect();
        // How many Sites each Group holds, and how many Favourites the row has: counted
        // in one pass over the row. (Counted Group by Group, a row of thousands was gone
        // over once for every Group, each time the window was told anything: 043 §8a.)
        let mut held: BTreeMap<GroupId, u32> = BTreeMap::new();
        let mut favourites = 0_usize;
        for tab in row.tabs.iter().filter_map(|id| self.tabs.get(id)) {
            if let Some(group) = tab.group {
                let count = held.entry(group).or_default();
                *count = count.saturating_add(1);
            }
            if tab.favourite {
                favourites += 1;
            }
        }
        let parts: Vec<Part> = row
            .tabs
            .iter()
            .map(|id| part_of(&self.tabs, row, *id))
            .collect();
        Some(WindowSnapshot {
            window_id: window_id.get(),
            tab: Some(view),
            tabs: row
                .tabs
                .iter()
                .enumerate()
                .filter(|(_, id)| !is_hidden(&self.tabs, row, **id))
                .filter_map(|(place, id)| {
                    let tab = self.tabs.get(id)?;
                    let mut summary = tab.summary(*id);
                    // The number of its icon (046): of its host, in its
                    // login set.
                    summary.icon_id = tab
                        .icon_host()
                        .map_or(0, |host| self.icons.number(tab.login_set, host));
                    // A step moves a tab among those of its part (045): it
                    // has somewhere to go when the tab beside it is of it.
                    let part = parts.get(place);
                    let beside = |other: Option<usize>| {
                        part.is_some() && other.and_then(|other| parts.get(other)) == part
                    };
                    summary.steps_back = beside(place.checked_sub(1));
                    summary.steps_forward = beside(place.checked_add(1));
                    summary.split_id = splits.get(id).copied().unwrap_or(0);
                    Some(summary)
                })
                .collect(),
            groups: row
                .groups
                .iter()
                .map(|group| GroupSummary {
                    group_id: group.id.get(),
                    name: group.name.clone(),
                    colour: group.colour.clone(),
                    shut: group.shut,
                    sites: held.get(&group.id).copied().unwrap_or(0),
                })
                .collect(),
            layout: window.layout as i32,
            undo_arrangement: row
                .arrangements
                .last()
                .map_or_else(String::new, |was| was.kind.to_owned()),
            row_tabs: u32::try_from(row.tabs.len()).unwrap_or(u32::MAX),
            favourites_full: favourites >= MOST_FAVOURITES,
            downloads_active: self
                .downloads_active
                .get(&space.login_set)
                .copied()
                .unwrap_or(0),
            // A private window shows no Space (037): none is named.
            space_id: if private { 0 } else { space.id.get() },
            space_name: space.name.clone(),
            space_colour: space.colour.clone(),
            space_icon: space.icon.clone(),
            // What an undo would undo here (033): a closed tab, or nothing.
            undo: if self.closed_tabs.get(&space.id).copied().unwrap_or(0) > 0 {
                UNDO_CLOSED_TAB.to_owned()
            } else {
                String::new()
            },
            private_window: private,
            panes,
            preview: window.preview.as_ref().and_then(|preview| {
                let tab = self.tabs.get(&preview.tab)?;
                Some(self.page_view(preview.tab, tab))
            }),
            quick_window: false,
            closed: false,
            opened_windows: Vec::new(),
            printable: self
                .page_shown(window_id)
                .is_some_and(|tab| self.may_print(tab).is_ok()),
            share: self.share_view(window_id),
            // What it says of the default browser is the whole app's: the app says it (109).
            default_browser: None,
            playing: self.playing_view(window_id),
            full_screen: self.full_screen_view(window_id),
            picture: self.picture_view(window_id),
            picture_on_leave: self.picture_on_leave(window_id),
        })
    }

    /// A Quick window as its subscribers see it (101): its one tab, whole
    /// and in its list, and the Space whose logins it has, by name. Nothing
    /// of a row: it has none.
    fn quick_window_snapshot(
        &self,
        window_id: WindowId,
        window: &Window,
        quick: &Quick,
    ) -> Option<WindowSnapshot> {
        let space = self.space(window.space)?;
        let tab = self.tabs.get(&quick.tab)?;
        let mut view = self.page_view(quick.tab, tab);
        view.guard = Some(self.guard_view(tab));
        let mut summary = tab.summary(quick.tab);
        summary.icon_id = tab
            .icon_host()
            .map_or(0, |host| self.icons.number(tab.login_set, host));
        Some(WindowSnapshot {
            window_id: window_id.get(),
            tab: Some(view),
            tabs: vec![summary],
            layout: window.layout as i32,
            row_tabs: 1,
            downloads_active: self
                .downloads_active
                .get(&space.login_set)
                .copied()
                .unwrap_or(0),
            space_id: space.id.get(),
            space_name: space.name.clone(),
            space_colour: space.colour.clone(),
            space_icon: space.icon.clone(),
            quick_window: true,
            opened_windows: quick.opened.iter().map(|opened| opened.get()).collect(),
            printable: self
                .page_shown(window_id)
                .is_some_and(|tab| self.may_print(tab).is_ok()),
            share: self.share_view(window_id),
            full_screen: self.full_screen_view(window_id),
            ..WindowSnapshot::default()
        })
    }

    pub(crate) fn take_dirty(&mut self) -> BTreeSet<WindowId> {
        std::mem::take(&mut self.dirty)
    }

    pub(crate) fn take_closed(&mut self) -> Vec<WindowId> {
        std::mem::take(&mut self.closed)
    }

    /// The Quick windows the core has closed itself since it was last asked
    /// (101): each one's subscribers are told so, last.
    pub(crate) fn take_ended(&mut self) -> Vec<WindowId> {
        std::mem::take(&mut self.ended)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shares of more pages than a split shows now (084 D2): what is
    /// short of a thousand after rounding is given to the pages from the last,
    /// and what is over taken; none has less than the least share.
    #[test]
    fn the_shares_of_more_pages_come_to_a_thousand_too() {
        assert_eq!(shares_of(&[1, 1, 1]), Some(vec![333, 333, 334]));
        assert_eq!(even_shares(3), [333, 333, 334]);
        assert_eq!(shares_of(&[1, 1, 1, 1]), Some(vec![250, 250, 250, 250]));
        // Of three, one asked for nearly all: the others have the least.
        assert_eq!(shares_of(&[98, 1, 1]), Some(vec![600, 200, 200]));
        // So many pages that a fifth each is more than there is: as much
        // each as there is.
        assert_eq!(even_shares(6).iter().sum::<u32>(), 1000);
        assert!(even_shares(6).iter().all(|share| *share >= 166));
        assert_eq!(shares_of(&[]), None);
        assert_eq!(shares_of(&[0, 0, 0]), None);
    }
}
