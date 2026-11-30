// What a rule hides (080). WebKit is handed a list that says what is hidden; the System
// WebView has no such list. The adapter puts a script in every frame, before any of the
// page's own: it asks the adapter what is hidden in this page, and waits for the answer (the
// adapter asks the core); and it puts those selectors in a style sheet of the document's
// own, one at a time, so that one the WebView will not take is left out alone. What is
// hidden is in the sheet before the page has drawn anything, and is never shown first.
//
// A rule is for the page a tab shows, in the frames within it too. So the script says whose
// page it is in: the origin of the top frame, which a frame's own document knows of every
// frame above it. (The adapter's own word for the page is of the page whose commit it has
// heard of; a document that starts may be the first of the next page, of which nothing has
// been heard yet.)
//
// It is not a wall. The sheet is the document's own, as a page's sheets are: a page whose
// style says more loudly that a thing is to be drawn has it drawn, and a page's script can
// take the sheet away. It hides what a page does not fight to show. And when nobody answers,
// nothing is hidden: a protection that fails must not break the page.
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

    /**
     * The question a document's script asks as it starts, and waits for: what is hidden in
     * the page of this origin? Called on a thread of the WebView's own, so nothing of the web
     * view is touched. What arrives is a page's to say for the moment before the script has
     * taken the name away: it is taken for text and nothing else. The answer is selectors, a
     * selector to a line, or nothing: for what is not text, too long, or not answered,
     * nothing is hidden.
     */
    class Question(private val says: (page: String) -> String) {
        @JavascriptInterface
        fun hidden(page: String?): String {
            if (page.isNullOrEmpty() || page.length > LONGEST_ORIGIN) return ""
            return try {
                says(page)
            } catch (_: RuntimeException) {
                ""
            }
        }
    }

    /**
     * Puts the script, and its question, in every frame of a web view, where the WebView can
     * be given a script that runs before a page's own. One that cannot is left as it is:
     * nothing is hidden in its pages.
     */
    @SuppressLint("JavascriptInterface", "AddJavascriptInterface") // One method, which answers with selectors or nothing; the script takes the name out of the page.
    fun hide(view: WebView, hidden: (page: String) -> String) {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) return
        view.addJavascriptInterface(Question(hidden), NAME)
        WebViewCompat.addDocumentStartJavaScript(view, SCRIPT, setOf("*"))
    }

    /**
     * The script, put in every page and every frame as its document starts. It takes the
     * question for itself and takes its name out of the page, before any script of the page's
     * runs. It asks with the origin of the page the tab shows: its own, in the top frame, and
     * in a frame the last of the origins above it. A page that is nobody's (a blank one, one
     * in a sandbox) asks nothing, and has nothing hidden.
     *
     * Each selector is put in the sheet by itself: one the WebView does not take for a
     * selector is refused there, alone, and so is anything that is more than one rule. What
     * hides is `display: none`, said as loudly as a style sheet can.
     */
    val SCRIPT =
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
            var hidden = '';
            try {
                var said = ask.hidden(page);
                if (typeof said === 'string') { hidden = said; }
            } catch (ignored) {}
            if (hidden === '') { return; }
            try {
                var sheet = new CSSStyleSheet();
                hidden.split('\n').forEach(function (selector) {
                    try { sheet.insertRule(selector + ' { display: none !important; }', sheet.cssRules.length); } catch (ignored) {}
                });
                document.adoptedStyleSheets = document.adoptedStyleSheets.concat(sheet);
            } catch (ignored) {}
        }());
        """.trimIndent()
}
