// What a rule hides (080, 082). WebKit is handed a list that says what is hidden; the System
// WebView has no such list. The adapter puts a script in every frame, before any of the
// page's own: it asks the adapter what is hidden in this page, and waits for the answer (the
// adapter asks the core); and it puts those selectors in a style sheet of the document's
// own, one at a time, so that one the WebView will not take is left out alone. What is
// hidden is in the sheet before the page has drawn anything, and is never shown first.
//
// That is a person's own rules, and a list's for the page's site. A list's rules for every
// site are tens of thousands, of which a page has a handful: they are found by the classes
// and ids a document has (082). So the script goes on watching the document: as elements
// arrive, or an element's class or id changes, it gathers the names it has not asked about
// before; and as a frame is about to be drawn it asks what those names hide, and puts the
// answer in the same sheet. What a page has when it is drawn has been asked about first.
//
// A rule is for the page a tab shows, in the frames within it too. So the script says whose
// page it is in: the origin of the top frame, which a frame's own document knows of every
// frame above it. (The adapter's own word for the page is of the page whose commit it has
// heard of; a document that starts may be the first of the next page, of which nothing has
// been heard yet.)
//
// It is not a wall. The sheet is the document's own, as a page's sheets are: a page whose
// style says more loudly that a thing is to be drawn has it drawn, and a page's script can
// take the sheet away (it is put back when there is next something to put in it). It hides
// what a page does not fight to show. And when nobody answers, nothing is hidden: a
// protection that fails must not break the page.
//
// Nothing of what a page has is kept: the names go to the core in a call, and are looked up
// and forgotten there; the script keeps, for as long as its document lives, which it has
// asked about.
package com.tigercodes.webtiger.webview

import android.annotation.SuppressLint
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

internal object HiddenParts {
    /** The name the question has in a frame, for as long as it takes the script to take it away. */
    const val NAME = "webtigerHides"

    /** The longest origin that is asked about. A longer one is nobody's, and nothing is hidden in its pages. */
    const val LONGEST_ORIGIN = 2048

    /** The longest name of a class or an id that is asked about (082 D5): a list's are short, and a page's can be anything. */
    const val LONGEST_NAME = 256

    /** The longest question about names, in letters; a document with more to ask asks again. */
    const val LONGEST_QUESTION = 16 * 1024

    /** The most names a document asks about. A page past that has what it was given until then. */
    const val MOST_NAMES = 20_000

    /**
     * The questions a document's script asks. Called on a thread of the WebView's own, so
     * nothing of the web view is touched. What arrives is a page's to say for the moment
     * before the script has taken the name away: it is taken for text and nothing else. Each
     * answer is selectors, a selector to a line, or nothing: for what is not text, too long,
     * or not answered, nothing is hidden.
     */
    class Question(private val says: (page: String) -> String, private val saysHaving: (page: String, names: String) -> String) {
        /** As a document starts, and waited for: what is hidden in the page of this origin, whatever it has in it? */
        @JavascriptInterface
        fun hidden(page: String?): String {
            if (page.isNullOrEmpty() || page.length > LONGEST_ORIGIN) return ""
            return try {
                says(page)
            } catch (_: RuntimeException) {
                ""
            }
        }

        /** As the document comes to have its elements: what is hidden in the page of this origin by these names, a name to a line? */
        @JavascriptInterface
        fun having(page: String?, names: String?): String {
            if (page.isNullOrEmpty() || page.length > LONGEST_ORIGIN) return ""
            if (names.isNullOrEmpty() || names.length > LONGEST_QUESTION) return ""
            return try {
                saysHaving(page, names)
            } catch (_: RuntimeException) {
                ""
            }
        }
    }

    /**
     * Puts the script, and its questions, in every frame of a web view, where the WebView can
     * be given a script that runs before a page's own. One that cannot is left as it is:
     * nothing is hidden in its pages.
     */
    @SuppressLint("JavascriptInterface", "AddJavascriptInterface") // Two methods, which answer with selectors or nothing; the script takes the name out of the page.
    fun hide(view: WebView, hidden: (page: String) -> String, having: (page: String, names: String) -> String, script: String = SCRIPT) {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) return
        view.addJavascriptInterface(Question(hidden, having), NAME)
        WebViewCompat.addDocumentStartJavaScript(view, script, setOf("*"))
    }

    /**
     * The script, put in every page and every frame as its document starts. It takes the
     * questions for itself and takes their name out of the page, before any script of the
     * page's runs. It asks with the origin of the page the tab shows: its own, in the top
     * frame, and in a frame the last of the origins above it. A page that is nobody's (a
     * blank one, one in a sandbox) asks nothing, and has nothing hidden.
     *
     * Each selector is put in the sheet by itself: one the WebView does not take for a
     * selector is refused there, alone, and so is anything that is more than one rule. What
     * hides is `display: none`, said as loudly as a style sheet can.
     *
     * Then it watches (082). Each element is looked at once, as the document says it has
     * arrived, wherever it was put: of what arrives together only the topmost is gone
     * through, with all that is in it; and an element whose class or id changes is looked at
     * again. A class attribute seen before is not read again. The names not asked about
     * before are asked about together as the next frame is about to be drawn, in questions
     * no longer than a question may be; a name longer than a name may be is not asked about,
     * and past [mostNames] the document stops watching. A document that draws no frames
     * (one nobody is looking at) asks when it next draws one: until then nothing of it is
     * seen.
     */
    fun script(mostNames: Int = MOST_NAMES, longestQuestion: Int = LONGEST_QUESTION, longestName: Int = LONGEST_NAME): String =
        """
        (function () {
            'use strict';
            var ask = window.$NAME;
            try { delete window.$NAME; } catch (ignored) {}
            var page = '';
            try {
                if (window.top === window) {
                    page = String(location.origin);
                } else {
                    var above = location.ancestorOrigins;
                    if (above && above.length) { page = String(above[above.length - 1]); }
                }
            } catch (ignored) {}
            if (page === '' || page === 'null') { return; }
            var sheet = null;
            function put(hidden) {
                if (typeof hidden !== 'string' || hidden === '') { return; }
                try {
                    if (sheet === null) { sheet = new CSSStyleSheet(); }
                    hidden.split('\n').forEach(function (selector) {
                        try { sheet.insertRule(selector + ' { display: none !important; }', sheet.cssRules.length); } catch (ignored) {}
                    });
                    if (document.adoptedStyleSheets.indexOf(sheet) < 0) {
                        document.adoptedStyleSheets = document.adoptedStyleSheets.concat(sheet);
                    }
                } catch (ignored) {}
            }
            try { put(ask.hidden(page)); } catch (ignored) {}

            var attribute = Element.prototype.getAttribute;
            var within = Element.prototype.querySelectorAll;
            var frame = window.requestAnimationFrame;
            var asked = new Set();
            var written = new Set();
            var fresh = [];
            var count = 0;
            var due = false;
            var watching = null;
            function name(one) {
                if (count >= $mostNames || one.length > ${longestName + 1} || asked.has(one)) { return; }
                asked.add(one);
                count += 1;
                fresh.push(one);
            }
            function note(element) {
                var id = attribute.call(element, 'id');
                if (id) { name('#' + id); }
                var classes = attribute.call(element, 'class');
                if (classes && !written.has(classes)) {
                    written.add(classes);
                    var each = classes.split(/\s+/);
                    for (var i = 0; i < each.length; i++) { if (each[i]) { name('.' + each[i]); } }
                }
            }
            function gather(node) {
                note(node);
                if (node.firstElementChild === null) { return; }
                var inside = within.call(node, '[class],[id]');
                for (var i = 0; i < inside.length; i++) { note(inside[i]); }
            }
            function askNow() {
                due = false;
                while (fresh.length) {
                    var end = 0;
                    var length = 0;
                    while (end < fresh.length && (end === 0 || length + fresh[end].length + 1 <= $longestQuestion)) {
                        length += fresh[end].length + 1;
                        end += 1;
                    }
                    var names = fresh.splice(0, end).join('\n');
                    var hidden = '';
                    try { hidden = ask.having(page, names); } catch (ignored) {}
                    put(hidden);
                }
                if (count >= $mostNames && watching !== null) { watching.disconnect(); watching = null; }
            }
            function soon() {
                if (due) { return; }
                due = true;
                frame.call(window, askNow);
            }
            function changed(records) {
                var batch = new Set();
                for (var r = 0; r < records.length; r++) {
                    var record = records[r];
                    if (record.type === 'attributes') { note(record.target); continue; }
                    var added = record.addedNodes;
                    for (var a = 0; a < added.length; a++) { if (added[a].nodeType === 1) { batch.add(added[a]); } }
                }
                batch.forEach(function (node) { if (!batch.has(node.parentNode)) { gather(node); } });
                if (fresh.length) { soon(); }
            }
            try {
                watching = new MutationObserver(changed);
                watching.observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ['class', 'id'] });
                // (What the document has already: its first element, where it has one.)
                if (document.documentElement) { gather(document.documentElement); if (fresh.length) { soon(); } }
            } catch (ignored) {}
        }());
        """.trimIndent()

    /** The script as the app has it. */
    val SCRIPT = script()
}
