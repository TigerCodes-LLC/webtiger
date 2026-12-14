// What a page is doing that would keep its tab awake (052): that it plays sound, holds the
// camera or the microphone, and was typed into; and that it plays a film (111). The System
// WebView tells an app none of it. The adapter knows of the camera and the microphone by having
// handed them over; of sound, of typing and of films it hears from a script of its own in the
// page, which says yes or no and never what: not what was played, and nothing of what was typed.
package com.tigercodes.webtiger.webview

import com.tigercodes.webtiger.core.v1.PageActivityChanged

/**
 * What the adapter knows of one page that would keep its tab awake: which of its frames are
 * playing sound, which are playing a film (111), whether it was typed into, whether it was given
 * the camera or the microphone, whether it is full screen (112), and what the core was last told. It is of the page: a
 * commit starts it again. It has no Android in it, so its rules are tested on the JVM;
 * [WebViewPage] forwards what it hears.
 */
internal class PageDoing {
    /** The frames that are playing something that can be heard, by the names they gave themselves. */
    private val playing = HashSet<String>()

    /**
     * The frames that are playing a film (111): a video with a picture, which picture in picture
     * could take, and not one the page keeps from it. By the names they gave themselves.
     */
    private val filming = HashSet<String>()

    /** The person typed into a field of the page, in whichever frame. */
    private var typedInto = false

    /** The page was given the camera or the microphone. The WebView does not say when a page lets go of one: it is held until the page goes. */
    private var captures = false

    /**
     * An element of the page, or a film of its own, is full screen (112): the WebView handed
     * over its view of it, and has not taken it back. Its own word, which no script makes up.
     */
    private var full = false

    /** What the core was last told. A page that has just committed has none of it, as the core takes it (engine.proto). */
    private var reported = PageActivityChanged()

    /** How to speak to each frame that has said anything, by its name: the WebView's way back to its script (110). */
    private val frames = HashMap<String, (String) -> Unit>()

    /** The frames whose sound the person paused from a window, until they are asked to play again (110). */
    private val paused = LinkedHashSet<String>()

    /**
     * The core waits to hear what the page plays once it was asked to play again (110): the next
     * word is sent, even where it is what the core was last told.
     */
    private var owed = false

    /**
     * The adapter cannot listen in this WebView's pages: it is too old to be given a script, or
     * an ear for one. Nothing is then known of typing, and no page is to lose a draft because
     * the browser guessed (052 D1): every page is taken to have been typed into.
     */
    var deaf = false

    /** A frame said what it is doing, all of it as it now is; `back` speaks to it (110). */
    fun heard(said: Said, back: (String) -> Unit) {
        frames[said.frame] = back
        if (said.sound) playing.add(said.frame) else playing.remove(said.frame)
        if (said.video) filming.add(said.frame) else filming.remove(said.frame)
        // What was typed stays typed for as long as the page is the tab's (052 D1).
        typedInto = typedInto || said.typed
    }

    /** The page was given the camera or the microphone. */
    fun granted() {
        captures = true
    }

    /** The WebView handed over its view of the page full screen, or took it back (112). */
    fun fullScreen(shown: Boolean) {
        full = shown
    }

    /**
     * The person paused what the page plays, from a window (110): each frame that plays is told
     * to pause, and kept in mind. Each then says that it plays nothing, as its players stop.
     */
    fun pause() {
        for (frame in playing) {
            paused += frame
            frames[frame]?.invoke(PAUSE)
        }
    }

    /**
     * The person asked the page to play again what was paused (110): each frame that was paused
     * is told to play, and says what it then plays once its players have started or would not.
     * The core waits for that word, and is sent the next even where it is what it was told
     * before. False where no frame was told: nobody will say, and the page is to be told of now.
     */
    fun play(): Boolean {
        owed = true
        val told = paused.mapNotNull { frames[it] }
        paused.clear()
        told.forEach { it(PLAY) }
        return told.isNotEmpty()
    }

    /** Another page has committed: it is doing none of it yet. */
    fun committed() {
        playing.clear()
        filming.clear()
        typedInto = false
        captures = false
        full = false
        reported = PageActivityChanged()
        // Its frames went with it, and what was paused in them, and the core forgets its ask.
        frames.clear()
        paused.clear()
        owed = false
    }

    /** What there is to tell the core now: null when it is what the core was last told, unless the core waits to be told (110). */
    fun news(): PageActivityChanged? {
        val doing =
            PageActivityChanged(
                plays_sound = playing.isNotEmpty(),
                captures = captures,
                typed_into = typedInto || deaf,
                full_screen = full,
                plays_video = filming.isNotEmpty(),
            )
        if (doing == reported && !owed) return null
        owed = false
        reported = doing
        return doing
    }

    /** What a frame said: its own name for itself, whether it plays sound, was typed into, and plays a film (111). */
    data class Said(val frame: String, val sound: Boolean, val typed: Boolean, val video: Boolean)

    companion object {
        /** The name the ear is given in a page, for as long as it takes the script to take it away. */
        const val NAME = "webtigerDoing"

        /** What the adapter says to a frame's script (110): pause what it plays. */
        const val PAUSE = "pause"

        /** And play again what it paused. */
        const val PLAY = "play"

        /** How long frames told to play again have to say what they then play, before the page is told of as it is (110). */
        const val PLAYED_SAID_WITHIN_MS = 2_000L

        /**
         * What a frame's script says, read: its name, a bar, 0 or 1 for sound, a bar, 0 or 1
         * for typing, a bar, 0 or 1 for a film (111). Null for anything else: the ear is in the page's own world for a moment,
         * and what arrives is taken for nothing it is not.
         */
        fun parse(message: String): Said? {
            val parts = message.split('|')
            if (parts.size != 4) return null
            val (frame, sound, typed, video) = parts
            if (frame.isEmpty() || frame.length > 64 || !frame.all { it.isLetterOrDigit() }) return null
            if (sound !in FLAGS || typed !in FLAGS || video !in FLAGS) return null
            return Said(frame, sound == "1", typed == "1", video == "1")
        }

        private val FLAGS = setOf("0", "1")

        /**
         * The script, put in every page and every frame as its document starts. It takes the
         * ear for itself and takes its name out of the page, before any script of the page's
         * runs: the page cannot see it, call it, or say anything in its name. It hears that a
         * key the person pressed went into a field (an event the engine made, not one a script
         * did), that an element of the page began or stopped playing something that can be
         * heard, and that a film of it began or stopped playing (111), and says so: each frame
         * for itself, with all it knows as it now is.
         */
        val SCRIPT =
            """
            (function () {
                'use strict';
                var tell = window.$NAME;
                try { delete window.$NAME; } catch (ignored) {}
                if (!tell) { return; }
                var frame = String(Math.random()).slice(2) + String(Date.now());
                var typed = false, sound = false, video = false;
                function say() { tell.postMessage(frame + '|' + (sound ? 1 : 0) + '|' + (typed ? 1 : 0) + '|' + (video ? 1 : 0)); }

                // Typing: what goes into a line, a larger field, or a part of the page that
                // can be edited. A box that is ticked, a slider and a button are not typing.
                var notText = { checkbox: 1, radio: 1, range: 1, color: 1, file: 1, button: 1, submit: 1, reset: 1, image: 1, hidden: 1 };
                window.addEventListener('input', function (event) {
                    if (typed || !event.isTrusted) { return; }
                    var path = event.composedPath();
                    var on = path.length ? path[0] : event.target;
                    if (!on || on.nodeType !== 1) { return; }
                    var field = on.localName === 'textarea' || (on.localName === 'input' && !notText[on.type]) || on.isContentEditable === true;
                    if (!field) { return; }
                    typed = true;
                    say();
                }, true);

                // Sound: the players of the page that are playing, with a sound that is not
                // turned off or all the way down.
                var playing = [];
                function heard(player) { return !player.paused && !player.ended && !player.muted && player.volume > 0; }
                function mind(event) {
                    var player = event.target;
                    if (!player || player.nodeType !== 1 || (player.localName !== 'audio' && player.localName !== 'video')) { return; }
                    var at = playing.indexOf(player);
                    if (heard(player)) {
                        if (at < 0) { playing.push(player); }
                    } else if (at >= 0) {
                        playing.splice(at, 1);
                    }
                    var now = playing.length > 0;
                    if (now !== sound) { sound = now; say(); }
                }
                ['play', 'playing', 'pause', 'ended', 'volumechange', 'emptied'].forEach(function (name) {
                    window.addEventListener(name, mind, true);
                });
                // The person's pause and play, from a window (110): what this frame plays is
                // paused, and kept in mind; asked to play again, what of it is still in the page
                // plays, and the frame says what it then plays, whatever became of it. Only the
                // app speaks to the ear; and the players' own pause and play are taken now,
                // before any script of the page's could stand in for them.
                var pauseIt = HTMLMediaElement.prototype.pause, playIt = HTMLMediaElement.prototype.play;
                var paused = [];
                tell.onmessage = function (event) {
                    if (event.data === '$PAUSE') {
                        playing.slice().forEach(function (player) {
                            if (paused.indexOf(player) < 0) { paused.push(player); }
                            pauseIt.call(player);
                        });
                    } else if (event.data === '$PLAY') {
                        var again = paused.filter(function (player) { return player.isConnected; });
                        paused = [];
                        Promise.all(again.map(function (player) {
                            return Promise.resolve(playIt.call(player)).catch(function () {});
                        })).then(say);
                    }
                };
                // A film (111): this frame's videos that play with a picture, which picture in
                // picture could take, and not one the page keeps from it. The app goes into
                // picture in picture with one of them full screen.
                var films = [];
                function takes(player) {
                    return !player.paused && player.videoWidth > 0 && player.videoHeight > 0 && !player.disablePictureInPicture;
                }
                function mindFilm(event) {
                    var player = event.target;
                    if (!player || player.nodeType !== 1 || player.localName !== 'video') { return; }
                    var at = films.indexOf(player);
                    if (takes(player)) {
                        // Its pause is heard on itself, wherever it is: a film taken out of the
                        // page stops where the window's events no longer reach.
                        if (at < 0) { films.push(player); player.addEventListener('pause', mindFilm); }
                    } else if (at >= 0) {
                        films.splice(at, 1);
                    }
                    var now = films.length > 0;
                    if (now !== video) { video = now; say(); }
                }
                ['play', 'playing', 'ended', 'emptied', 'loadedmetadata', 'resize'].forEach(function (name) {
                    window.addEventListener(name, mindFilm, true);
                });
                // A frame that goes takes its sound with it, and its films.
                window.addEventListener('pagehide', function () {
                    if (sound || video) { playing = []; sound = false; films = []; video = false; say(); }
                }, true);
            }());
            """.trimIndent()
    }
}
