// A pressed link, cleaned (074). A link somebody presses in a page, which takes the page to
// another site, is followed by the System WebView itself: the core does not load it, and what
// its address has to follow the click would go with it. The WebView asks an app about such a
// navigation only after it has asked the page whether it may be left, says nothing of what the
// link was to carry, and does not tell a link from a script's own doing: to refuse the
// navigation there and send the page on would ask the page twice, and guess the rest.
//
// So the link is put right at the click itself. The adapter's script, in the page's own
// document, hears a click on a link before the WebView acts on it, asks the adapter where the
// link is to lead instead, and waits for the answer; the adapter asks the core. When the core
// says, the link is given that address for the click, and then says again what the page
// wrote. The WebView follows the link as the link it is, with all it says of itself: the visit
// is the click's own, to an address without its tail.
//
// When nobody answers, the link is as the page wrote it: a protection that fails must not
// break the page. And the script shares the page's world: a page can keep it from hearing,
// and then its links go as written.
package com.tigercodes.webtiger.webview

import android.annotation.SuppressLint
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

internal object CleanLinks {
    /** The name the question has in a page, for as long as it takes the script to take it away. */
    const val NAME = "webtigerClean"

    /** The longest link that is asked about. A longer one is as the page wrote it. */
    const val LONGEST = 8192

    /**
     * The question the page's script asks at a click, and waits for: where is this link to
     * lead instead? Called on a thread of the WebView's own, so nothing of the web view is
     * touched. What arrives is a page's to say for the moment before the script has taken the
     * name away: it is taken for text and nothing else. The answer is an address of the web,
     * or nothing: for what is not text, too long, or not answered, the link is as written.
     */
    class Question(private val says: (link: String) -> String?) {
        @JavascriptInterface
        fun instead(link: String?): String {
            if (link.isNullOrEmpty() || link.length > LONGEST) return ""
            return try {
                says(link)?.takeIf(::isOfTheWeb).orEmpty()
            } catch (_: RuntimeException) {
                ""
            }
        }
    }

    /**
     * Puts the script, and its question, in every page of a web view, where the WebView can be
     * given a script that runs before a page's own. One that cannot is left as it is: its
     * links go as their pages wrote them.
     */
    @SuppressLint("JavascriptInterface", "AddJavascriptInterface") // One method, which answers with an address or nothing; the script takes the name out of the page.
    fun clean(view: WebView, instead: (link: String) -> String?) {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) return
        view.addJavascriptInterface(Question(instead), NAME)
        WebViewCompat.addDocumentStartJavaScript(view, SCRIPT, setOf("*"))
    }

    /**
     * The script, put in every page and every frame as its document starts. It takes the
     * question for itself and takes its name out of the page, before any script of the page's
     * runs. A frame asks nothing: only the page's own document does.
     *
     * It hears a click the engine made (not one a script did), after the page's own listeners
     * have: one of them that stopped the click has taken it for its own, and nothing is
     * asked. Asked about: a link of the web, pressed with the first button and no key held,
     * that takes this window somewhere and does not say it is a download. Answered with an
     * address of the web, the link has it for this click, and what the page wrote again
     * straight after.
     */
    val SCRIPT =
        """
        (function () {
            'use strict';
            var ask = window.$NAME;
            try { delete window.$NAME; } catch (ignored) {}
            if (!ask || window !== window.top) { return; }
            var web = /^https?:/i;
            window.addEventListener('click', function (event) {
                if (!event.isTrusted || event.defaultPrevented || event.button !== 0) { return; }
                if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) { return; }
                var link = null;
                var path = event.composedPath();
                for (var i = 0; i < path.length && !link; i += 1) {
                    var node = path[i];
                    if (node && node.nodeType === 1 && (node.localName === 'a' || node.localName === 'area') && typeof node.href === 'string') {
                        link = node;
                    }
                }
                if (!link || link.hasAttribute('download')) { return; }
                var target = String(link.target || '').toLowerCase();
                if (target && target !== '_self' && target !== '_top') { return; }
                var address = link.href;
                if (address.length > $LONGEST || !web.test(address)) { return; }
                var instead = ask.instead(address);
                if (typeof instead !== 'string' || !web.test(instead)) { return; }
                var written = link.getAttribute('href');
                link.href = instead;
                var cleaned = link.href;
                setTimeout(function () {
                    if (written !== null && link.href === cleaned) { link.setAttribute('href', written); }
                }, 0);
            }, false);
        }());
        """.trimIndent()
}
