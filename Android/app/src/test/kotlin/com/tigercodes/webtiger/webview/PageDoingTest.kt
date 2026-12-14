// What the adapter knows of a page that would keep its tab awake (052), with no WebView: what
// its frames say, what it is told to the core, and when.
package com.tigercodes.webtiger.webview

import com.tigercodes.webtiger.core.v1.PageActivityChanged
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PageDoingTest {
    private fun said(frame: String, sound: Boolean = false, typed: Boolean = false, video: Boolean = false) = PageDoing.Said(frame, sound, typed, video)

    /** Hears a frame that nothing is said back to. */
    private fun PageDoing.hears(said: PageDoing.Said) = heard(said) {}

    /** What the adapter said back to each frame, in order, by the frame's name (110). */
    private class Backs {
        val said = LinkedHashMap<String, MutableList<String>>()

        fun to(frame: String): (String) -> Unit = { word -> said.getOrPut(frame) { mutableListOf() } += word }
    }

    @Test
    fun aPageThatDoesNothingHasNothingToTell() {
        val doing = PageDoing()
        assertNull(doing.news())
        doing.hears(said("a"))
        assertNull("a frame that says it does nothing changes nothing", doing.news())
    }

    @Test
    fun whatIsToldIsAllThatIsKnownAndOnlyWhenItChanges() {
        val doing = PageDoing()
        doing.hears(said("a", sound = true))
        assertEquals(PageActivityChanged(plays_sound = true), doing.news())
        assertNull("said once", doing.news())
        // Typed into as well: all of it, as it now is.
        doing.hears(said("a", sound = true, typed = true))
        assertEquals(PageActivityChanged(plays_sound = true, typed_into = true), doing.news())
        // The sound stops: what was typed is typed still, also when the frame says no more of it.
        doing.hears(said("a"))
        assertEquals(PageActivityChanged(typed_into = true), doing.news())
        assertNull(doing.news())
    }

    @Test
    fun oneFramesSoundIsThePagesAndTheLastToStopEndsIt() {
        val doing = PageDoing()
        doing.hears(said("a", sound = true))
        doing.hears(said("b", sound = true))
        assertEquals(PageActivityChanged(plays_sound = true), doing.news())
        doing.hears(said("a"))
        assertNull("the other frame plays on", doing.news())
        doing.hears(said("b"))
        assertEquals(PageActivityChanged(), doing.news())
    }

    @Test
    fun oneFramesFilmIsThePagesTheLastToStopEndsItAndACommitForgetsIt() {
        val doing = PageDoing()
        doing.hears(said("a", video = true))
        assertEquals(PageActivityChanged(plays_video = true), doing.news())
        // Another frame's film, which is heard: the page plays a film and a sound.
        doing.hears(said("b", sound = true, video = true))
        assertEquals(PageActivityChanged(plays_sound = true, plays_video = true), doing.news())
        doing.hears(said("b", video = true))
        assertEquals(PageActivityChanged(plays_video = true), doing.news())
        doing.hears(said("a"))
        assertNull("the other frame's film plays on", doing.news())
        doing.hears(said("b"))
        assertEquals(PageActivityChanged(), doing.news())
        // Full screen with a film (112): what the core puts the app in picture in picture by.
        doing.hears(said("a", video = true))
        doing.fullScreen(true)
        assertEquals(PageActivityChanged(full_screen = true, plays_video = true), doing.news())
        doing.committed()
        assertNull("the next page plays no film, as the core takes it", doing.news())
    }

    @Test
    fun aPageGivenTheCameraOrTheMicrophoneHoldsItUntilItGoes() {
        val doing = PageDoing()
        doing.granted()
        assertEquals(PageActivityChanged(captures = true), doing.news())
        doing.hears(said("a", typed = true))
        assertEquals(PageActivityChanged(captures = true, typed_into = true), doing.news())
        // Another page: none of it, and nothing to tell until something is so.
        doing.committed()
        assertNull(doing.news())
        doing.hears(said("a", typed = true))
        assertEquals("the page that follows is typed into in its turn", PageActivityChanged(typed_into = true), doing.news())
    }

    @Test
    fun aPageIsFullScreenWhileTheWebViewHasHandedItsViewOverAndACommitForgetsIt() {
        val doing = PageDoing()
        doing.fullScreen(true)
        assertEquals(PageActivityChanged(full_screen = true), doing.news())
        assertNull("said once", doing.news())
        doing.hears(said("a", sound = true))
        assertEquals("with all the rest", PageActivityChanged(plays_sound = true, full_screen = true), doing.news())
        doing.fullScreen(false)
        assertEquals(PageActivityChanged(plays_sound = true), doing.news())
        // Another page is not full screen, whatever the page before was.
        doing.fullScreen(true)
        doing.committed()
        assertNull(doing.news())
    }

    @Test
    fun anAdapterThatCannotListenTakesEveryPageToHaveBeenTypedInto() {
        val doing = PageDoing()
        doing.deaf = true
        assertEquals(PageActivityChanged(typed_into = true), doing.news())
        assertNull(doing.news())
        doing.committed()
        assertEquals("and the next page, and every one after", PageActivityChanged(typed_into = true), doing.news())
    }

    @Test
    fun aPauseIsSaidToEachFrameThatPlaysAndToNoOther() {
        val doing = PageDoing()
        val backs = Backs()
        doing.heard(said("a", sound = true), backs.to("a"))
        doing.heard(said("b", typed = true), backs.to("b"))
        doing.heard(said("c", sound = true), backs.to("c"))
        assertEquals(PageActivityChanged(plays_sound = true, typed_into = true), doing.news())
        doing.pause()
        assertEquals(mapOf("a" to listOf(PageDoing.PAUSE), "c" to listOf(PageDoing.PAUSE)), backs.said)
        // The frames say they play nothing now: the page plays nothing.
        doing.heard(said("a"), backs.to("a"))
        doing.heard(said("c"), backs.to("c"))
        assertEquals(PageActivityChanged(typed_into = true), doing.news())
    }

    @Test
    fun aPlayIsSaidToEachFrameThatWasPausedOnceAndTheWordAfterItIsSentWhateverItIs() {
        val doing = PageDoing()
        val backs = Backs()
        doing.heard(said("a", sound = true), backs.to("a"))
        doing.heard(said("b", sound = true), backs.to("b"))
        assertEquals(PageActivityChanged(plays_sound = true), doing.news())
        doing.pause()
        doing.heard(said("a"), backs.to("a"))
        doing.heard(said("b"), backs.to("b"))
        assertEquals(PageActivityChanged(), doing.news())
        assertTrue("frames were told", doing.play())
        assertEquals(mapOf("a" to listOf(PageDoing.PAUSE, PageDoing.PLAY), "b" to listOf(PageDoing.PAUSE, PageDoing.PLAY)), backs.said)
        // Neither would play: one says it plays nothing, which the core was told before, and is
        // told again, once.
        doing.heard(said("a"), backs.to("a"))
        assertEquals(PageActivityChanged(), doing.news())
        assertNull(doing.news())
        // Played again with nothing paused since: no frame is told, and the page is told of as it is.
        assertFalse(doing.play())
        assertEquals(listOf(PageDoing.PAUSE, PageDoing.PLAY), backs.said["a"])
        assertEquals(PageActivityChanged(), doing.news())
        assertNull(doing.news())
    }

    @Test
    fun aFrameThatPlaysAgainByItselfIsPlayingAndIsStillToldToPlay() {
        val doing = PageDoing()
        val backs = Backs()
        doing.heard(said("a", sound = true), backs.to("a"))
        doing.pause()
        doing.heard(said("a"), backs.to("a"))
        doing.heard(said("a", sound = true), backs.to("a"))
        assertEquals(PageActivityChanged(plays_sound = true), doing.news())
        // What it plays plays already: told to play, it says so again, and the core is told.
        assertTrue(doing.play())
        doing.heard(said("a", sound = true), backs.to("a"))
        assertEquals(PageActivityChanged(plays_sound = true), doing.news())
    }

    @Test
    fun aCommitForgetsTheFramesWhatWasPausedAndTheWordTheCoreWaitedFor() {
        val doing = PageDoing()
        val backs = Backs()
        doing.heard(said("a", sound = true), backs.to("a"))
        doing.pause()
        doing.committed()
        assertFalse("a frame of the page before is not told to play", doing.play())
        assertEquals(mapOf("a" to listOf(PageDoing.PAUSE)), backs.said)
        doing.committed()
        assertNull("and the new page owes the core nothing", doing.news())
    }

    @Test
    fun whatAFrameSaysIsReadAndAnythingElseIsNothing() {
        assertEquals(said("4821657382911", sound = true), PageDoing.parse("4821657382911|1|0|0"))
        assertEquals(said("7", typed = true), PageDoing.parse("7|0|1|0"))
        assertEquals(said("f2", video = true), PageDoing.parse("f2|0|0|1"))
        assertEquals(said("a1"), PageDoing.parse("a1|0|0|0"))
        for (other in listOf(
            "", "|1|0|0", "frame", "frame|1", "frame|1|0", "frame|1|0|0|0", "frame|2|0|0", "frame|0|0|2", "frame|yes|no|no",
            "fra me|1|0|0", "frame|1|0|", "x".repeat(65) + "|1|0|0", "{\"sound\":true}",
        )) {
            assertNull(other, PageDoing.parse(other))
        }
    }
}
