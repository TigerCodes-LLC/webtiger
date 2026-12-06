//! The fast path (000 §5.5): the questions an engine asks on its own
//! threads and waits for. Synchronous: none queues behind the core's own
//! thread, waits for the store, or waits for a shell.
//!
//! - [`wt_nav_check`]: may this web view make this navigation? Android's
//!   `shouldOverrideUrlLoading` must answer before it returns. Lock-free and
//!   allocation-free: the policy is `wt-core`'s, and depends on the address
//!   alone.
//! - [`wt_guard_check`]: may this page make this request? Asked for every
//!   request on the engines that have a request callback, and answered by
//!   the core's blocker (064), which is made as the core starts. It parses
//!   the two addresses and looks rules up: it allocates, and the blocker
//!   makes its decisions one at a time behind a lock of its own.
//! - [`wt_storage_check`]: has this frame its site's own storage, in this
//!   page? Asked as a frame's document starts, on the engines that do not
//!   keep a third party's storage apart themselves (071), and answered from
//!   the core's rule for sites and Guard's switches. It parses the three
//!   addresses: it allocates, and locks nothing.
//! - [`wt_nav_secure_first`]: is this navigation to be tried at its secure
//!   address first? Asked of a page's own navigations in the main frame, once
//!   [`wt_nav_check`] has allowed one (077), and answered from the hosts the
//!   person has gone on to in the clear. It parses the address where that is
//!   in the clear, and then allocates; and locks nothing.
//! - [`wt_guard_on`]: is Guard on for this page, in this web view? Asked as
//!   a web view is about to go to a page, on the engines that hold requests
//!   against Guard's rules by themselves (076), and answered from Guard's
//!   switches. It parses the address where some site has a switch: it may
//!   allocate, and locks nothing.

use std::panic::{AssertUnwindSafe, catch_unwind};

use wt_core::{Navigation, NavigationAction, PreviewVerdict, check_navigation};
use wt_guard::{Kind, Verdict};

use crate::{Status, registry};

/// `wt_request`: a request a page is about to make.
#[repr(C)]
pub struct WtRequest {
    pub url: *const u8,
    pub url_len: usize,
    pub source_url: *const u8,
    pub source_url_len: usize,
    pub web_view_id: u64,
    pub resource_type: u32,
}

/// `wt_verdict`.
#[repr(C)]
pub struct WtVerdict {
    pub action: u32,
}

pub const WT_VERDICT_ALLOW: u32 = 0;
pub const WT_VERDICT_BLOCK: u32 = 1;

/// `wt_navigation`: a navigation a web view is about to make.
#[repr(C)]
pub struct WtNavigation {
    pub url: *const u8,
    pub url_len: usize,
    pub web_view_id: u64,
    pub flags: u32,
}

pub const WT_NAV_MAIN_FRAME: u32 = 1;
pub const WT_NAV_USER_GESTURE: u32 = 2;
pub const WT_NAV_LINK: u32 = 4;

/// `wt_nav_verdict`.
#[repr(C)]
pub struct WtNavVerdict {
    pub action: u32,
}

pub const WT_NAV_ALLOW: u32 = 0;
pub const WT_NAV_CANCEL: u32 = 1;
pub const WT_NAV_EXTERNAL: u32 = 2;

/// `wt_frame`: a frame whose document is starting.
#[repr(C)]
pub struct WtFrame {
    pub origin: *const u8,
    pub origin_len: usize,
    pub top_origin: *const u8,
    pub top_origin_len: usize,
    pub page_url: *const u8,
    pub page_url_len: usize,
    pub web_view_id: u64,
}

/// `wt_storage_verdict`.
#[repr(C)]
pub struct WtStorageVerdict {
    pub action: u32,
}

pub const WT_STORAGE_OWN: u32 = 0;
pub const WT_STORAGE_APART: u32 = 1;

pub const WT_GUARD_OFF: u32 = 0;
pub const WT_GUARD_ON: u32 = 1;

pub const WT_SECURE_FIRST_NO: u32 = 0;
pub const WT_SECURE_FIRST_YES: u32 = 1;

pub const WT_PREVIEW_NONE: u32 = 0;
pub const WT_PREVIEW_OPEN: u32 = 1;
pub const WT_PREVIEW_BACK: u32 = 2;

/// Guard's decision for one request; see webtiger_core.h.
///
/// # Safety
/// `request` must be NULL or point to a `wt_request` whose address pointers
/// each cover their length in readable bytes for the duration of the call.
/// `out` must be NULL or point to a writable `wt_verdict`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_guard_check(
    core: u64,
    request: *const WtRequest,
    out: *mut WtVerdict,
) -> i32 {
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    // A blocker that fails must not break the page: the verdict is ALLOW
    // unless Guard says otherwise.
    // SAFETY: `out` is non-NULL and, by the caller's contract, writable.
    unsafe { (*out).action = WT_VERDICT_ALLOW };
    if request.is_null() {
        return Status::NullArgument as i32;
    }
    let decided = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return (Status::UnknownCore, WT_VERDICT_ALLOW);
        }
        // SAFETY: `request` is non-NULL and, by the caller's contract, a
        // valid `wt_request` for this call.
        let request = unsafe { &*request };
        // SAFETY: the caller guarantees each pointer covers its length.
        let addresses = unsafe {
            (
                borrow_text(request.url, request.url_len),
                borrow_text(request.source_url, request.source_url_len),
            )
        };
        let (Some(url), Some(source_url)) = addresses else {
            return (Status::BadArgument, WT_VERDICT_ALLOW);
        };
        let kind = Kind::from_code(request.resource_type);
        match registry::decide(core, request.web_view_id, url, source_url, kind) {
            Some(Verdict::Block) => (Status::Ok, WT_VERDICT_BLOCK),
            Some(Verdict::Allow) => (Status::Ok, WT_VERDICT_ALLOW),
            // The core stopped between the two looks.
            None => (Status::UnknownCore, WT_VERDICT_ALLOW),
        }
    }));
    let (status, action) = decided.unwrap_or((Status::Panic, WT_VERDICT_ALLOW));
    // SAFETY: `out` is non-NULL and, by the caller's contract, writable.
    unsafe { (*out).action = action };
    status as i32
}

/// Whether a web view may make a navigation; see webtiger_core.h.
///
/// # Safety
/// `navigation` must be NULL or point to a `wt_navigation` whose `url`
/// covers `url_len` readable bytes for the duration of the call. `out` must
/// be NULL or point to a writable `wt_nav_verdict`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_nav_check(
    core: u64,
    navigation: *const WtNavigation,
    out: *mut WtNavVerdict,
) -> i32 {
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    // Refused unless the policy says otherwise.
    // SAFETY: `out` is non-NULL and, by the caller's contract, writable.
    unsafe { (*out).action = WT_NAV_CANCEL };
    if navigation.is_null() {
        return Status::NullArgument as i32;
    }
    let verdict = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: `navigation` is non-NULL and, by the caller's contract, a
        // valid `wt_navigation` for this call.
        let navigation = unsafe { &*navigation };
        // SAFETY: the caller guarantees `url` covers `url_len` bytes.
        let url = unsafe { borrow_text(navigation.url, navigation.url_len) }
            .ok_or(Status::BadArgument)?;
        let main_frame = navigation.flags & WT_NAV_MAIN_FRAME != 0;
        Ok(match check_navigation(url, main_frame) {
            NavigationAction::Allow => WT_NAV_ALLOW,
            NavigationAction::Cancel => WT_NAV_CANCEL,
            NavigationAction::External => WT_NAV_EXTERNAL,
        })
    }));
    match verdict {
        Ok(Ok(action)) => {
            // SAFETY: as above.
            unsafe { (*out).action = action };
            Status::Ok as i32
        }
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// Where a link a person pressed is to lead instead; see webtiger_core.h.
///
/// # Safety
/// `navigation` must be NULL or point to a `wt_navigation` whose `url`
/// covers `url_len` readable bytes for the duration of the call. `page_url`
/// must be NULL or cover `page_url_len` readable bytes for as long. `out`
/// must be NULL or point to `out_cap` writable bytes, and `out_len` must be
/// NULL or point to a writable `size_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_nav_clean(
    core: u64,
    navigation: *const WtNavigation,
    page_url: *const u8,
    page_url_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> i32 {
    if out_len.is_null() {
        return Status::NullArgument as i32;
    }
    // As it is written, unless the core says otherwise: a protection that
    // fails must not break the page.
    // SAFETY: `out_len` is non-NULL and, by the caller's contract, writable.
    unsafe { *out_len = 0 };
    if navigation.is_null() || out.is_null() {
        return Status::NullArgument as i32;
    }
    let cleaned = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: `navigation` is non-NULL and, by the caller's contract, a
        // valid `wt_navigation` for this call.
        let navigation = unsafe { &*navigation };
        // SAFETY: the caller guarantees each pointer covers its length.
        let texts = unsafe {
            (
                borrow_text(navigation.url, navigation.url_len),
                borrow_text(page_url, page_url_len),
            )
        };
        let (Some(url), Some(page_url)) = texts else {
            return Err(Status::BadArgument);
        };
        // Only a link that takes the whole page somewhere, and that a
        // person pressed.
        let pressed = WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE;
        if navigation.flags & pressed != pressed {
            return Ok(None);
        }
        // `None`: the core stopped between the two looks.
        registry::cleaned_link(core, navigation.web_view_id, url, page_url)
            .ok_or(Status::UnknownCore)
    }));
    match cleaned {
        Ok(Ok(Some(clean))) if clean.len() <= out_cap => {
            // SAFETY: `out` is non-NULL and, by the caller's contract,
            // covers `out_cap` writable bytes, of which `clean.len()` are
            // written; `clean` is the core's own and does not overlap it.
            unsafe { std::ptr::copy_nonoverlapping(clean.as_ptr(), out, clean.len()) };
            // SAFETY: as above.
            unsafe { *out_len = clean.len() };
            Status::Ok as i32
        }
        // As it is written; or clean, and too long for the room there is.
        Ok(Ok(_)) => Status::Ok as i32,
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// Whether a frame has its site's own storage; see webtiger_core.h.
///
/// # Safety
/// `frame` must be NULL or point to a `wt_frame` whose three pointers each
/// cover their length in readable bytes for the duration of the call. `out`
/// must be NULL or point to a writable `wt_storage_verdict`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_storage_check(
    core: u64,
    frame: *const WtFrame,
    out: *mut WtStorageVerdict,
) -> i32 {
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    // Kept apart unless the core says otherwise: a third party is let at
    // its storage on the core's word alone.
    // SAFETY: `out` is non-NULL and, by the caller's contract, writable.
    unsafe { (*out).action = WT_STORAGE_APART };
    if frame.is_null() {
        return Status::NullArgument as i32;
    }
    let verdict = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: `frame` is non-NULL and, by the caller's contract, a valid
        // `wt_frame` for this call.
        let frame = unsafe { &*frame };
        // SAFETY: the caller guarantees each pointer covers its length.
        let texts = unsafe {
            (
                borrow_text(frame.origin, frame.origin_len),
                borrow_text(frame.top_origin, frame.top_origin_len),
                borrow_text(frame.page_url, frame.page_url_len),
            )
        };
        let (Some(origin), Some(top_origin), Some(page_url)) = texts else {
            return Err(Status::BadArgument);
        };
        match registry::keeps_apart(core, frame.web_view_id, origin, top_origin, page_url) {
            Some(true) => Ok(WT_STORAGE_APART),
            Some(false) => Ok(WT_STORAGE_OWN),
            // The core stopped between the two looks.
            None => Err(Status::UnknownCore),
        }
    }));
    match verdict {
        Ok(Ok(action)) => {
            // SAFETY: as above.
            unsafe { (*out).action = action };
            Status::Ok as i32
        }
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// Whether Guard is on for a page; see webtiger_core.h.
///
/// # Safety
/// `page_url` must be NULL or cover `page_url_len` readable bytes for the
/// duration of the call. `out` must be NULL or point to a writable
/// `uint32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_guard_on(
    core: u64,
    web_view_id: u64,
    page_url: *const u8,
    page_url_len: usize,
    out: *mut u32,
) -> i32 {
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    // Off unless the core says otherwise: an engine that is told nothing
    // holds no request against the rules, and the page loads.
    // SAFETY: `out` is non-NULL and, by the caller's contract, writable.
    unsafe { *out = WT_GUARD_OFF };
    let answered = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: the caller guarantees `page_url` covers `page_url_len`.
        let page_url = unsafe { borrow_text(page_url, page_url_len) }.ok_or(Status::BadArgument)?;
        match registry::guard_on(core, web_view_id, page_url) {
            Some(true) => Ok(WT_GUARD_ON),
            Some(false) => Ok(WT_GUARD_OFF),
            // The core stopped between the two looks.
            None => Err(Status::UnknownCore),
        }
    }));
    match answered {
        Ok(Ok(on)) => {
            // SAFETY: as above.
            unsafe { *out = on };
            Status::Ok as i32
        }
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// What is hidden in a page; see webtiger_core.h.
///
/// # Safety
/// `page_url` must be NULL or cover `page_url_len` readable bytes for the
/// duration of the call. `out` must be NULL or point to `out_cap` writable
/// bytes, and `out_len` must be NULL or point to a writable `size_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_guard_hides(
    core: u64,
    web_view_id: u64,
    page_url: *const u8,
    page_url_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> i32 {
    if out_len.is_null() {
        return Status::NullArgument as i32;
    }
    // Nothing is hidden unless the core says otherwise: a protection that
    // fails must not break the page.
    // SAFETY: `out_len` is non-NULL and, by the caller's contract, writable.
    unsafe { *out_len = 0 };
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    let hidden = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: the caller guarantees `page_url` covers `page_url_len`.
        let page_url = unsafe { borrow_text(page_url, page_url_len) }.ok_or(Status::BadArgument)?;
        // `None`: the core stopped between the two looks.
        registry::hidden(core, web_view_id, page_url).ok_or(Status::UnknownCore)
    }));
    match hidden {
        Ok(Ok(selectors)) => {
            if selectors.len() <= out_cap {
                // SAFETY: `out` is non-NULL and, by the caller's contract,
                // covers `out_cap` writable bytes, of which
                // `selectors.len()` are written; `selectors` is the core's
                // own and does not overlap it.
                unsafe { std::ptr::copy_nonoverlapping(selectors.as_ptr(), out, selectors.len()) };
            }
            // How long they are, written or not: with too little room, the
            // room to ask again with.
            // SAFETY: `out_len` is non-NULL and writable, as above.
            unsafe { *out_len = selectors.len() };
            Status::Ok as i32
        }
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// What is hidden in a page by the names it has; see webtiger_core.h.
///
/// # Safety
/// `page_url` must be NULL or cover `page_url_len` readable bytes, and
/// `names` must be NULL or cover `names_len` readable bytes, for the
/// duration of the call. `out` must be NULL or point to `out_cap` writable
/// bytes, and `out_len` must be NULL or point to a writable `size_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_guard_hides_having(
    core: u64,
    web_view_id: u64,
    page_url: *const u8,
    page_url_len: usize,
    names: *const u8,
    names_len: usize,
    out: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> i32 {
    if out_len.is_null() {
        return Status::NullArgument as i32;
    }
    // Nothing is hidden unless the core says otherwise: a protection that
    // fails must not break the page.
    // SAFETY: `out_len` is non-NULL and, by the caller's contract, writable.
    unsafe { *out_len = 0 };
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    let hidden = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: the caller guarantees `page_url` covers `page_url_len`.
        let page_url = unsafe { borrow_text(page_url, page_url_len) }.ok_or(Status::BadArgument)?;
        // SAFETY: the caller guarantees `names` covers `names_len`.
        let names = unsafe { borrow_text(names, names_len) }.ok_or(Status::BadArgument)?;
        // `None`: the core stopped between the two looks.
        registry::hidden_having(core, web_view_id, page_url, names).ok_or(Status::UnknownCore)
    }));
    match hidden {
        Ok(Ok(selectors)) => {
            if selectors.len() <= out_cap {
                // SAFETY: `out` is non-NULL and, by the caller's contract,
                // covers `out_cap` writable bytes, of which
                // `selectors.len()` are written; `selectors` is the core's
                // own and does not overlap it.
                unsafe { std::ptr::copy_nonoverlapping(selectors.as_ptr(), out, selectors.len()) };
            }
            // How long they are, written or not: with too little room, the
            // room to ask again with.
            // SAFETY: `out_len` is non-NULL and writable, as above.
            unsafe { *out_len = selectors.len() };
            Status::Ok as i32
        }
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// Whether a navigation is to be tried securely first; see webtiger_core.h.
///
/// # Safety
/// `url` must be NULL or cover `url_len` readable bytes for the duration of
/// the call. `out` must be NULL or point to a writable `uint32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_nav_secure_first(
    core: u64,
    web_view_id: u64,
    url: *const u8,
    url_len: usize,
    out: *mut u32,
) -> i32 {
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    // As it is written unless the core says otherwise: a protection that
    // fails must not break the page.
    // SAFETY: `out` is non-NULL and, by the caller's contract, writable.
    unsafe { *out = WT_SECURE_FIRST_NO };
    let answered = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: the caller guarantees `url` covers `url_len`.
        let url = unsafe { borrow_text(url, url_len) }.ok_or(Status::BadArgument)?;
        match registry::secure_first(core, web_view_id, url) {
            Some(true) => Ok(WT_SECURE_FIRST_YES),
            Some(false) => Ok(WT_SECURE_FIRST_NO),
            // The core stopped between the two looks.
            None => Err(Status::UnknownCore),
        }
    }));
    match answered {
        Ok(Ok(first)) => {
            // SAFETY: as above.
            unsafe { *out = first };
            Status::Ok as i32
        }
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// Whether a navigation goes to a Preview, or back out of one; see
/// webtiger_core.h.
///
/// # Safety
/// `navigation` must be NULL or point to a `wt_navigation` whose `url`
/// covers `url_len` readable bytes for the duration of the call. `page_url`
/// must be NULL or cover `page_url_len` readable bytes for as long. `out`
/// must be NULL or point to a writable `uint32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_nav_preview(
    core: u64,
    navigation: *const WtNavigation,
    page_url: *const u8,
    page_url_len: usize,
    out: *mut u32,
) -> i32 {
    if out.is_null() {
        return Status::NullArgument as i32;
    }
    // Loaded as it is unless the core says otherwise: a Preview that fails
    // must not stop a page.
    // SAFETY: `out` is non-NULL and, by the caller's contract, writable.
    unsafe { *out = WT_PREVIEW_NONE };
    if navigation.is_null() {
        return Status::NullArgument as i32;
    }
    let answered = catch_unwind(AssertUnwindSafe(|| {
        if !registry::is_running(core) {
            return Err(Status::UnknownCore);
        }
        // SAFETY: `navigation` is non-NULL and, by the caller's contract, a
        // valid `wt_navigation` for this call.
        let navigation = unsafe { &*navigation };
        // SAFETY: the caller guarantees `url` covers `url_len` bytes.
        let url = unsafe { borrow_text(navigation.url, navigation.url_len) }
            .ok_or(Status::BadArgument)?;
        // SAFETY: the caller guarantees `page_url` covers `page_url_len`.
        let page_url = unsafe { borrow_text(page_url, page_url_len) }.ok_or(Status::BadArgument)?;
        let asked = Navigation {
            url,
            page_url,
            main_frame: navigation.flags & WT_NAV_MAIN_FRAME != 0,
            user_gesture: navigation.flags & WT_NAV_USER_GESTURE != 0,
            link: navigation.flags & WT_NAV_LINK != 0,
        };
        match registry::preview(core, navigation.web_view_id, &asked) {
            Some(PreviewVerdict::None) => Ok(WT_PREVIEW_NONE),
            Some(PreviewVerdict::Open) => Ok(WT_PREVIEW_OPEN),
            Some(PreviewVerdict::Back) => Ok(WT_PREVIEW_BACK),
            // The core stopped between the two looks.
            None => Err(Status::UnknownCore),
        }
    }));
    match answered {
        Ok(Ok(verdict)) => {
            // SAFETY: as above.
            unsafe { *out = verdict };
            Status::Ok as i32
        }
        Ok(Err(status)) => status as i32,
        Err(_) => Status::Panic as i32,
    }
}

/// Borrows a C string argument as text. `None` when it is NULL with a
/// length, longer than a message may be, or not UTF-8.
///
/// # Safety
/// When `pointer` is non-NULL it must point to `len` readable bytes that
/// stay valid and unchanged for `'a`.
unsafe fn borrow_text<'a>(pointer: *const u8, len: usize) -> Option<&'a str> {
    // SAFETY: the caller's contract is `borrow_bytes`'s.
    let bytes = unsafe { crate::borrow_bytes(pointer, len) }.ok()?;
    std::str::from_utf8(bytes).ok()
}
