// Picture in picture as the app is left (111 §3.5), on the JVM: the way by Android's version, and
// fake mode's; what the system is told beforehand, and when the window asks as it is left, by the
// core's word, and neither while a start of the window's own is under way. That the system then
// puts the window there is the device suite's (AppPictureTest).
package com.tigercodes.webtiger

import org.junit.Assert.assertFalse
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
}
