/*
 * WebTiger Core: the C ABI every shell links (docs/features/000-master-plan.md §5.5).
 *
 * The Apple shell imports it as the module WebTigerCore and links the static
 * library; the Windows shell includes it from C++ and links webtiger_core.dll.
 * Android doesn't include it: its JNI glue is Rust inside the same library
 * (src/android.rs, the `jni` feature), over these functions. It is written by
 * hand and kept honest by Core/crates/wt-ffi/tests/abi.rs, which checks every
 * declaration and constant here against the Rust exports.
 *
 * Messages are protobuf bytes of the contract in Core/proto/webtiger/core/v1:
 * an Envelope (envelope.proto) both ways, a CoreConfig (config.proto) to
 * start. Rules: nothing panics or throws across this boundary; changes within
 * a contract major only add; no address, title or typed text ever appears in a
 * log or an error.
 *
 * This Source Code Form is subject to the terms of the Mozilla Public License,
 * v. 2.0. If a copy of the MPL was not distributed with this file, You can
 * obtain one at https://mozilla.org/MPL/2.0/.
 */
#ifndef WEBTIGER_CORE_H
#define WEBTIGER_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The contract this header goes with. wt_core_version() returns the library's
 * as (major << 16) | minor; a shell refuses to start on a major mismatch, and
 * puts its own in CoreConfig. */
#define WT_CONTRACT_MAJOR 1u
#define WT_CONTRACT_MINOR 93u

/* What wt_core_send, wt_core_stop and the fast path return. */
#define WT_OK 0
/* No running core has this handle: never started, or already stopped. */
#define WT_UNKNOWN_CORE 1
/* A NULL pointer where bytes or a structure were required. */
#define WT_NULL_ARGUMENT 2
/* A message longer than WT_MAX_MESSAGE_LEN. It was not read. */
#define WT_TOO_LARGE 3
/* The bytes are not an Envelope. */
#define WT_MALFORMED 4
/* wt_core_stop called from inside the sink: it would wait for itself. */
#define WT_WRONG_THREAD 5
/* A panic was caught inside the library. Nothing unwound into the caller. */
#define WT_PANIC 6
/* A fast-path argument that is not what it must be (an address that is not
 * UTF-8). The verdict written is the safe one. */
#define WT_BAD_ARGUMENT 7

/* The longest message either way: 4 MiB. */
#define WT_MAX_MESSAGE_LEN 4194304u

/* How many cores may run at once in one process. A shell runs one. */
#define WT_MAX_CORES 64u

/* Receives every envelope the core sends: Responses, Events and HostRequests.
 * Called on the core's own thread, one call at a time, in order. The bytes are
 * valid only during the call: copy them, hand them to your own thread, and
 * return. Do not call wt_core_stop from inside it. */
typedef void (*wt_sink)(void *context, const uint8_t *envelope, size_t len);

/* The contract the library implements: (major << 16) | minor. */
uint32_t wt_core_version(void);

/* Starts a core from an encoded CoreConfig and returns its handle, never 0.
 * On a refusal it returns 0, after delivering one Event to the sink:
 * CoreStatus STATE_FATAL with a code ("start.bad_config",
 * "start.contract_major", "start.no_engine", "start.data_dir", "store.open",
 * "store.newer", "start.too_many_cores"). On success the first envelope the
 * sink receives is CoreStatus STATE_READY. `sink` and `context` must stay
 * valid until wt_core_stop returns for the handle. */
uint64_t wt_core_start(const uint8_t *config, size_t len, wt_sink sink, void *context);

/* Hands the core an encoded Envelope: a Request or a HostResponse. Returns at
 * once; the answer arrives at the sink. Callable from any thread. */
int32_t wt_core_send(uint64_t core, const uint8_t *envelope, size_t len);

/* Stops a core and waits for its thread to end. The sink is not called after
 * this returns. Requests still waiting on the shell are dropped unanswered. */
int32_t wt_core_stop(uint64_t core);

/*
 * The fast path (000 §5.5): synchronous, and callable from any thread,
 * including an engine's own network and navigation threads. No call queues
 * behind the core's own thread, waits for the store, or waits for a shell:
 * each answers from what the core holds for it. The navigation check neither
 * locks nor allocates. Guard's check (064) parses the two addresses and looks
 * rules up: it allocates, and decisions are made one at a time behind a lock
 * of the blocker's own, held for the fraction of a microsecond one takes. The
 * storage check (071) parses its three addresses: it allocates, and locks
 * nothing.
 */

/* What a request is for, as far as the engine says. */
#define WT_RESOURCE_OTHER 0u
#define WT_RESOURCE_DOCUMENT 1u
#define WT_RESOURCE_SUBDOCUMENT 2u
#define WT_RESOURCE_SCRIPT 3u
#define WT_RESOURCE_STYLESHEET 4u
#define WT_RESOURCE_IMAGE 5u
#define WT_RESOURCE_FONT 6u
#define WT_RESOURCE_MEDIA 7u
#define WT_RESOURCE_XHR 8u
#define WT_RESOURCE_WEBSOCKET 9u
#define WT_RESOURCE_PING 10u

/* A request a page is about to make. Addresses are UTF-8, not NUL-terminated,
 * and borrowed for the call. */
typedef struct wt_request {
    const uint8_t *url;
    size_t url_len;
    /* The address of the page (the top frame) that asks. */
    const uint8_t *source_url;
    size_t source_url_len;
    uint64_t web_view_id;
    uint32_t resource_type;
} wt_request;

#define WT_VERDICT_ALLOW 0u
#define WT_VERDICT_BLOCK 1u

typedef struct wt_verdict {
    uint32_t action;
} wt_verdict;

/* Guard's decision for one request (064): by the core's rules, may the page
 * at `source_url` fetch `url`? With no rules every request is allowed, as is
 * the top frame's own document whatever the rules. On any error the verdict
 * written is ALLOW: a blocker that fails must not break the page. */
int32_t wt_guard_check(uint64_t core, const wt_request *request, wt_verdict *out);

#define WT_NAV_MAIN_FRAME 1u
#define WT_NAV_USER_GESTURE 2u
/* A link was pressed: the engine says so of the navigation, and not that a
 * form was sent or a script ran. An engine that does not tell them apart
 * says so of any navigation a press set off (100). Since 1.88. */
#define WT_NAV_LINK 4u

/* A navigation a web view is about to make. */
typedef struct wt_navigation {
    const uint8_t *url;
    size_t url_len;
    uint64_t web_view_id;
    /* WT_NAV_* flags, or'ed. */
    uint32_t flags;
} wt_navigation;

/* Let the web view load it. */
#define WT_NAV_ALLOW 0u
/* Refuse it. */
#define WT_NAV_CANCEL 1u
/* Not a page: refuse it in the web view and hand the address to the system. */
#define WT_NAV_EXTERNAL 2u

typedef struct wt_nav_verdict {
    uint32_t action;
} wt_nav_verdict;

/* Whether a web view may make a navigation. On any error the verdict written
 * is CANCEL. */
int32_t wt_nav_check(uint64_t core, const wt_navigation *navigation, wt_nav_verdict *out);

/* Where a link a person pressed is to lead instead (074): its address without
 * what is there to follow a click from one site to another. `navigation` is
 * the link's own: only one that takes the whole page somewhere and that a
 * person pressed (WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE) is ever answered.
 * `page_url` is the address of the page the link is in: UTF-8, not
 * NUL-terminated, borrowed for the call. The clean address is written to
 * `out`, which has room for `out_cap` bytes, and its length to `*out_len`:
 * 0 when the link is to be followed as it is written, and 0 when the clean
 * address does not fit. On any error 0 is written: a protection that fails
 * must not break the page. Since 1.61. */
int32_t wt_nav_clean(uint64_t core, const wt_navigation *navigation, const uint8_t *page_url, size_t page_url_len, uint8_t *out, size_t out_cap, size_t *out_len);

/* A frame whose document is starting, in a page. Origins and the address are
 * UTF-8, not NUL-terminated, and borrowed for the call. */
typedef struct wt_frame {
    /* The frame's origin, as its own document has it ("https://example.com";
     * "null" for one that is nobody's). */
    const uint8_t *origin;
    size_t origin_len;
    /* The origin of the top frame above it, as the frame's document has it. */
    const uint8_t *top_origin;
    size_t top_origin_len;
    /* The address of the page (the top frame), as the shell knows it. */
    const uint8_t *page_url;
    size_t page_url_len;
    uint64_t web_view_id;
} wt_frame;

/* The frame has its site's own storage. */
#define WT_STORAGE_OWN 0u
/* The frame is kept from its site's storage: what it keeps goes with its
 * document. */
#define WT_STORAGE_APART 1u

typedef struct wt_storage_verdict {
    uint32_t action;
} wt_storage_verdict;

/* Whether a frame has its site's own storage (071): for an engine that does
 * not keep a third party's storage apart by itself, asked as the frame's
 * document starts. OWN for a frame of the page's own site, and for any frame
 * where Guard is off for the page (067). APART for a frame of another site;
 * and for any frame whose top frame is not of the origin of the page the
 * shell knows, since a shell learns of a new page a moment after its engine
 * has it. On any error the verdict written is APART: a third party is let at
 * its storage on the core's word alone. */
int32_t wt_storage_check(uint64_t core, const wt_frame *frame, wt_storage_verdict *out);

/* Guard is off for the page: the engine holds its requests against no
 * rules. */
#define WT_GUARD_OFF 0u
/* Guard is on for the page. */
#define WT_GUARD_ON 1u

/* Whether Guard is on for a page in a web view, by the nearest switch that
 * says anything (067): for an engine that holds requests against Guard's
 * rules by itself (the host request GuardRuleList, 076), asked as a web view
 * is about to go to the page at `page_url`, so that the rules are attached
 * to it or taken away before the page loads. `page_url` is UTF-8, not
 * NUL-terminated, and borrowed for the call. Writes WT_GUARD_ON or
 * WT_GUARD_OFF to `*out`. A web view the core does not know (one a page
 * opened a moment ago) is under everywhere's switch. On any error OFF is
 * written: a protection that fails must not break the page. Since 1.63. */
int32_t wt_guard_on(uint64_t core, uint64_t web_view_id, const uint8_t *page_url, size_t page_url_len, uint32_t *out);

/* What is hidden in a page in a web view (080): the selectors that Guard's
 * rules name for pages of its site, for an engine that is given no list of
 * them and puts them in a style sheet of its own as each document starts.
 * `page_url` is the address of the page the web view shows (a frame within
 * it has the same answer): UTF-8, not NUL-terminated, borrowed for the
 * call. The selectors are text, a selector to a line ('\n' between them,
 * none after the last), in the order the rules were written, each once.
 * Their length in bytes is written to `*out_len`, and they are written to
 * `out` where `out_cap` has room for all of them: with too little room
 * nothing is written, and the length says how much room to ask again with.
 * Nothing is hidden, and 0 is written, where Guard is off for the page, in
 * a page that is nobody's site, and on any error: a protection that fails
 * must not break the page. Since 1.67. */
int32_t wt_guard_hides(uint64_t core, uint64_t web_view_id, const uint8_t *page_url, size_t page_url_len, uint8_t *out, size_t out_cap, size_t *out_len);

/* What is hidden in a page in a web view by what the page has in it (082):
 * of the lists a person added, the rules for every site are found by the
 * classes and ids a document has, and are asked for as it comes to have
 * them, by the same engine as wt_guard_hides asks. `names` is those the
 * document has not asked about before: UTF-8, a name to a line, a class
 * written `.name` and an id `#name`, capitals not minded; borrowed for the
 * call, and not kept. A line that is no name finds nothing. The answer is as
 * wt_guard_hides': the selectors of the rules found by one of the names, a
 * selector to a line, each once; their length in `*out_len`, written or
 * not. With wt_guard_hides' answer for the page, it is all that is hidden
 * in a document that has those names. Nothing, and 0, where Guard is off
 * for the page, in a page that is nobody's site, and on any error.
 * Since 1.70. */
int32_t wt_guard_hides_having(uint64_t core, uint64_t web_view_id, const uint8_t *page_url, size_t page_url_len, const uint8_t *names, size_t names_len, uint8_t *out, size_t out_cap, size_t *out_len);

/* The navigation is made as the page asked. */
#define WT_SECURE_FIRST_NO 0u
/* The navigation is to be tried at its secure address first: refuse it in the
 * web view, and report SecureFirstRequested with its address. */
#define WT_SECURE_FIRST_YES 1u

/* Whether a navigation a web view is about to make, to the address `url`, is
 * to be tried at its secure address first (077): asked of the main frame's
 * own new navigations that ask for a page (a link, a script's doing, a form
 * that asks, an address a server sends a load on to; not a step back or
 * forward, a reload, a state restored, or a form that sends what is in it),
 * once wt_nav_check has allowed one. YES for an address in the clear that
 * has a secure address to try (075), unless the person has gone on to its
 * host in the clear in the web view's logins since the app started. `url`
 * is UTF-8, not NUL-terminated, and borrowed for the call. Writes
 * WT_SECURE_FIRST_YES or WT_SECURE_FIRST_NO to `*out`. On any error NO is
 * written: a protection that fails must not break the page. Since 1.64. */
int32_t wt_nav_secure_first(uint64_t core, uint64_t web_view_id, const uint8_t *url, size_t url_len, uint32_t *out);

#define WT_PREVIEW_NONE 0u
#define WT_PREVIEW_OPEN 1u
#define WT_PREVIEW_BACK 2u

/* Whether a navigation of the whole page goes to a Preview, or back out of
 * one (100). Asked by a shell that draws a Preview, for each navigation of
 * the main frame that wt_nav_check has allowed. OPEN: a link a person
 * pressed (WT_NAV_MAIN_FRAME | WT_NAV_USER_GESTURE | WT_NAV_LINK) in a
 * Site's page, that leads to another site than the page's: refuse it, and
 * report PreviewRequested. BACK: in a Preview's page, a navigation to the
 * site its link was pressed in, by any means: refuse it, and report
 * PreviewCameBack. NONE: load it. `page_url` is the address of the page the
 * web view shows, as the engine has it: UTF-8, not NUL-terminated, borrowed
 * for the call. Writes WT_PREVIEW_* to `*out`. On any error NONE is
 * written: a Preview that fails must not stop a page. Since 1.88. */
int32_t wt_nav_preview(uint64_t core, const wt_navigation *navigation, const uint8_t *page_url, size_t page_url_len, uint32_t *out);

#ifdef __cplusplus
}
#endif

#endif
