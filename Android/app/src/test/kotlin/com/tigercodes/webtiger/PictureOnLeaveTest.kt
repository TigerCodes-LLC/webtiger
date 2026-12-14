// Picture in picture as the app is left (111 §3.5), on the JVM: the way by Android's version, and
// fake mode's; what the system is told beforehand, and when the window asks as it is left, by the
// core's word, and neither while a start of the window's own is under way. The system's window
// closed (D10), in either order of the system's word and the activity's stop, with the tab whose
// page it showed; brought back, nothing. That the system then puts the window there, and what it
// says as it is closed, is the device suite's (AppPictureTest).
package com.tigercodes.webtiger

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PictureOnLeaveTest {
    @Test
    fun androidTwelveAndLaterAreToldBeforehandAndTenAndElevenAsk() {
        assertTrue("Android 12", PictureOnLeave.byItself(31, asked = false))
        assertTrue("Android 16", PictureOnLeave.byItself(36, asked = false))
        assertFalse("Android 11", PictureOnLeave.byItself(30, asked = false))
        assertFalse("Android 10", PictureOnLeave.byItself(29, asked = false))
        // Fake mode's launch asks for the way of 10 and 11, whatever the Android.
        assertFalse(PictureOnLeave.byItself(36, asked = true))
        assertFalse(PictureOnLeave.byItself(29, asked = true))
    }

    @Test
    fun theSystemIsToldBeforehandWhereTheCoreSaysSoAndNotWhileAStartOfTheWindowsOwnIsUnderWay() {
        val leaving = PictureOnLeave(byItself = true)
        assertFalse("nothing said yet", leaving.toldBeforehand)
        leaving.said = true
        assertTrue(leaving.toldBeforehand)
        assertFalse("told, and never asked", leaving.asksAsItIsLeft)
        leaving.ownStart = true
        assertFalse("not during a start of its own", leaving.toldBeforehand)
        leaving.ownStart = false
        assertTrue("and again after it", leaving.toldBeforehand)
        leaving.said = false
        assertFalse("not once the core says no", leaving.toldBeforehand)
    }

    @Test
    fun theWindowAsksAsItIsLeftWhereTheCoreSaysSoAndNotForAStartOfItsOwn() {
        val leaving = PictureOnLeave(byItself = false)
        assertFalse("nothing said yet", leaving.asksAsItIsLeft)
        leaving.said = true
        assertTrue(leaving.asksAsItIsLeft)
        assertFalse("asked, and never told", leaving.toldBeforehand)
        leaving.ownStart = true
        assertFalse("not for a start of its own", leaving.asksAsItIsLeft)
        leaving.ownStart = false
        assertTrue("and again after it", leaving.asksAsItIsLeft)
        leaving.said = false
        assertFalse("not once the core says no", leaving.asksAsItIsLeft)
    }

    /** The window shown with tab 7's page full screen, in the system's window, as the activity is told it is there. */
    private fun inTheSystemsWindow(): PictureOnLeave =
        PictureOnLeave(byItself = true).apply {
            resumed()
            said = true
            fullScreenTab = 7
            // Left: paused, and in the system's window, started still.
            entered()
            fullScreenTab = null
        }

    @Test
    fun closedTheWayAndroidSixteenSaysItTheTabWhosePageWasThereIsPaused() {
        val leaving = inTheSystemsWindow()
        assertNull("stopped in the system's window: nothing yet", leaving.stopped())
        assertEquals("out of it while stopped: closed", 7L, leaving.left(stopped = true))
        assertNull("once", leaving.stopped())
        assertNull(leaving.left(stopped = true))
    }

    @Test
    fun closedTheOtherWayTooTheTabWhosePageWasThereIsPaused() {
        val leaving = inTheSystemsWindow()
        assertNull("out of it while started: not yet known", leaving.left(stopped = false))
        assertEquals("then stopped before it was in front: closed", 7L, leaving.stopped())
        assertNull("once", leaving.stopped())
    }

    @Test
    fun broughtBackNothingIsPausedNorAfterItWhenTheAppIsLeft() {
        val leaving = inTheSystemsWindow()
        assertNull("out of it while started", leaving.left(stopped = false))
        leaving.resumed()
        assertNull("in front, then left with no picture in picture", leaving.stopped())
    }

    @Test
    fun inTheSystemsWindowAgainAWayOutBeforeIsOver() {
        val leaving = inTheSystemsWindow()
        assertNull(leaving.left(stopped = false))
        // There again, the page full screen still, before the activity was in front.
        leaving.fullScreenTab = 7
        leaving.entered()
        assertNull("stopped in the system's window again: nothing yet", leaving.stopped())
        assertEquals("and closed there, its tab", 7L, leaving.left(stopped = true))
    }

    @Test
    fun aWindowThatWasNeverThereClosesNothing() {
        val leaving = PictureOnLeave(byItself = true)
        leaving.fullScreenTab = 7
        assertNull(leaving.stopped())
        assertNull(leaving.left(stopped = true))
    }
}
