// Whose document a pressed link is in (073). The System WebView names a pressed link's address
// to an app, and not the frame the link is in. A script of the adapter's, in every page and
// every frame, says what a touch began on: the address of the link and of the picture under
// the finger, and no more. Whose document said so is the WebView's word, and not the script's:
// its origin, and whether it is the page's own or a frame's. A link opened in a tab of its own
// is held against that by the core; a link nothing was said of is nobody's, and is loaded as a
// visit another site sent (072).
package com.tigercodes.webtiger.webview

/**
 * Whose document a pressed link or picture is in, as the WebView said: its origin, as
 * `https://example.com`, and whether it is a frame's and not the page's own.
 */
data class InDocument(val origin: String, val framed: Boolean)

/**
 * What the adapter knows of the touch that is on a page now: what a document's script said it
 * began on, and whose document that was. It has no Android in it, so its rules are tested on
 * the JVM; [WebViewPage] forwards what it sees and hears.
 */
internal class PressedIn {
    /** What was last said, of the touch that is on the page. Null when nothing was. */
    private var said: Said? = null

    /**
     * A finger came down on the web view, as the adapter saw for itself. What was said before
     * was of another touch: it counts for nothing from now, whatever it was on.
     */
    fun touched() {
        said = null
    }

    /** A document's script said what a touch began on. The last to speak stands. */
    fun heard(said: Said) {
        this.said = said
    }

    /**
     * Whose document has what was pressed and held: the one that said, since the finger came
     * down, that the touch began on that very address. Null when none did: a frame whose
     * script was kept from speaking, an address the page gives its script otherwise than the
     * WebView gives it to the adapter, a WebView too old to be given a script. Not known is
     * never guessed to be the page's.
     *
     * A link is known by where it leads; a picture that is no link by its own address.
     */
    fun document(of: Pressed): InDocument? {
        val said = said ?: return null
        val same = if (of.link.isNotEmpty()) said.link == of.link else of.picture.isNotEmpty() && said.picture == of.picture
        return if (same) said.document else null
    }

    /** What a document's script said a touch began on, and whose document the WebView said it was. */
    data class Said(val link: String, val picture: String, val document: InDocument)

    companion object {
        /** The name the ear is given in a page, for as long as it takes the script to take it away. */
        const val NAME = "webtigerPressed"

        /** The longest address that is said. A longer one is said as none: its link is then nobody's. */
        const val LONGEST = 8192

        /**
         * What a document's script says, read: the link's address, a new line, the picture's
         * address; either may be empty. With whose document the WebView said it came from.
         * Null for anything else, and for a word that names neither.
         */
        fun parse(message: String, origin: String, mainFrame: Boolean): Said? {
            val parts = message.split('\n')
            if (parts.size != 2) return null
            val (link, picture) = parts
            if (link.length > LONGEST || picture.length > LONGEST) return null
            if (link.isEmpty() && picture.isEmpty()) return null
            return Said(link, picture, InDocument(origin = origin, framed = !mainFrame))
        }

        /**
         * The script, put in every page and every frame as its document starts. It takes the
         * ear for itself and takes its name out of the page, before any script of the page's
         * runs: the page cannot see it, call it, or say anything in its name. It hears a touch
         * begin (an event the engine made, not one a script did), before any listener of the
         * page's, and says the address of the link and of the picture it began on, when it
         * began on one. An address has no new line in it: the two are said a line each.
         */
        val SCRIPT =
            """
            (function () {
                'use strict';
                var tell = window.$NAME;
                try { delete window.$NAME; } catch (ignored) {}
                if (!tell) { return; }
                window.addEventListener('touchstart', function (event) {
                    if (!event.isTrusted) { return; }
                    var link = '', picture = '';
                    var path = event.composedPath();
                    for (var i = 0; i < path.length; i += 1) {
                        var node = path[i];
                        if (!node || node.nodeType !== 1) { continue; }
                        if (!picture && node.localName === 'img') {
                            var shown = node.currentSrc || node.src;
                            if (typeof shown === 'string') { picture = shown; }
                        }
                        if (!link && (node.localName === 'a' || node.localName === 'area') && typeof node.href === 'string') {
                            link = node.href;
                        }
                    }
                    if (link.length > $LONGEST || link.indexOf('\n') >= 0) { link = ''; }
                    if (picture.length > $LONGEST || picture.indexOf('\n') >= 0) { picture = ''; }
                    if (link || picture) { tell.postMessage(link + '\n' + picture); }
                }, { capture: true, passive: true });
            }());
            """.trimIndent()
    }
}
