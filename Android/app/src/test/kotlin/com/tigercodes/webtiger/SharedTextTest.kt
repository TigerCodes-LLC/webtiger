// WebTiger in other apps' share sheet (107): what the entry reads of what another app shares,
// what it starts, what the window then asks of the core, and that the system is told of the
// entry. Nothing is loaded or searched for: the core here is a script.
package com.tigercodes.webtiger

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ActivityInfo
import android.text.SpannableString
import androidx.test.core.app.ApplicationProvider
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.ui.BrowserModel
import com.tigercodes.webtiger.ui.unconfinedSession
import com.tigercodes.webtiger.ui.windowScript
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

@RunWith(RobolectricTestRunner::class)
class SharedTextTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** What another app's share sheet hands the app chosen in it: the text, as the other app shared it. */
    private fun sent(text: CharSequence?, action: String = Intent.ACTION_SEND): Intent =
        Intent(action).setType("text/plain").apply { if (text != null) putExtra(Intent.EXTRA_TEXT, text) }

    /** The texts the core was asked to open, with the window they were for, in order. */
    private fun shared(core: ScriptedCore): List<Pair<Long, String>> = core.requests.mapNotNull { it.open_shared?.let { asked -> asked.window_id to asked.text } }

    @Test
    fun theTextIsReadOnlyFromTheSystemsSendAsItWasSharedAndOnlyWhenThereIsSome() {
        val story = "A story worth reading https://news.example.com/story?id=7"
        assertEquals(story, SharedTextActivity.text(sent(story)))
        // With a style, as a text can have: only the text.
        assertEquals("tigers", SharedTextActivity.text(sent(SpannableString("tigers"))))
        // As it was shared: finding an address in it, and tidying it, are the core's.
        assertEquals("  tigers \n https://example.com/ ", SharedTextActivity.text(sent("  tigers \n https://example.com/ ")))
        // With a subject beside it, as a page is often shared: the subject is not read.
        assertEquals("https://example.com/", SharedTextActivity.text(sent("https://example.com/").putExtra(Intent.EXTRA_SUBJECT, "A page")))

        assertNull("no text", SharedTextActivity.text(sent(null)))
        assertNull(SharedTextActivity.text(sent("")))
        assertNull(SharedTextActivity.text(sent(" \n\t ")))
        assertNull(SharedTextActivity.text(null))
        assertNull("a subject alone is no text", SharedTextActivity.text(sent(null).putExtra(Intent.EXTRA_SUBJECT, "https://example.com/")))
        // Anything else that carries the same text is not the share sheet's choice.
        for (other in listOf(Intent.ACTION_SEND_MULTIPLE, Intent.ACTION_VIEW, Intent.ACTION_MAIN, Intent.ACTION_PROCESS_TEXT, Intent.ACTION_WEB_SEARCH, MainActivity.ACTION_OPEN_SHARED)) {
            assertNull(other, SharedTextActivity.text(sent("https://example.com/", action = other)))
        }
    }

    @Test
    fun aLongTextIsCutWhereAWordEndsAndNeverInAWord() {
        val most = SharedTextActivity.MOST_CARRIED
        // As long as may be carried: whole.
        val longest = "https://example.com/" + "a".repeat(most - 20)
        assertEquals(longest, SharedTextActivity.text(sent(longest)))
        // Longer, with an address across the most that is carried: cut before the address,
        // so that no part of it is taken for another address.
        val words = "w".repeat(most - 30)
        assertEquals(words, SharedTextActivity.text(sent("$words https://example.com/${"a".repeat(40)}")))
        // At a line's end too.
        assertEquals(words, SharedTextActivity.text(sent("$words\nhttps://example.com/${"a".repeat(40)}")))
        // A word that ends just where the most that is carried does is kept whole.
        val whole = "w".repeat(most - 1) + "x"
        assertEquals(whole, SharedTextActivity.text(sent("$whole https://example.com/")))
        // One word longer than is carried: nothing is carried.
        assertNull(SharedTextActivity.text(sent("https://example.com/" + "a".repeat(most))))
    }

    @Test
    fun chosenInAnotherAppsShareSheetItStartsTheWindowWithTheTextAndIsGone() {
        val story = "A story worth reading https://news.example.com/story?id=7"
        val activity = Robolectric.buildActivity(SharedTextActivity::class.java, sent(story).putExtra(Intent.EXTRA_SUBJECT, "A story")).create().get()

        val started = shadowOf(activity).nextStartedActivity
        assertEquals(ComponentName(context, MainActivity::class.java), started.component)
        assertEquals(MainActivity.ACTION_OPEN_SHARED, started.action)
        assertEquals(story, started.getStringExtra(MainActivity.EXTRA_SHARED))
        // In the window's own task, not in the task of the app it was shared from.
        assertEquals(Intent.FLAG_ACTIVITY_NEW_TASK, started.flags and Intent.FLAG_ACTIVITY_NEW_TASK)
        // Nothing else rides along: no address of its own, not the subject.
        assertNull(started.data)
        assertEquals(setOf(MainActivity.EXTRA_SHARED), started.extras?.keySet())
        assertNull("only one thing is started", shadowOf(activity).nextStartedActivity)
        assertTrue("it shows nothing, and goes", activity.isFinishing)
        // Nothing is handed back to the app it was shared from.
        assertEquals(android.app.Activity.RESULT_CANCELED, shadowOf(activity).resultCode)
        assertNull(shadowOf(activity).resultIntent)
    }

    @Test
    fun startedWithNoTextOrSomeOtherWayItStartsNothingAndIsGone() {
        for (intent in listOf(sent(null), sent("  "), sent("https://example.com/", action = Intent.ACTION_PROCESS_TEXT), Intent(Intent.ACTION_MAIN))) {
            val activity = Robolectric.buildActivity(SharedTextActivity::class.java, intent).create().get()

            assertNull(shadowOf(activity).nextStartedActivity)
            assertTrue(activity.isFinishing)
        }
    }

    @Test
    fun theWindowHandsTheTextToTheCoreWithItsWindowAndMakesNothingOfIt() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()

            // An address among words, words alone, and what would be run if anything ran text:
            // each handed on as it was shared. What is opened, or searched for, is the core's.
            val texts = listOf("A story https://news.example.com/story?id=7", "tigers in the wild", "javascript:alert(1)")
            for (text in texts) {
                assertTrue(text, MainActivity.handedOver(SharedTextActivity.windowIntent(context, text), model))
            }

            assertEquals(texts.map { 1L to it }, shared(core))
            // The window draws no Quick window, and says so.
            assertTrue(core.requests.mapNotNull { it.open_shared }.none { it.draws_quick_window })
            // Nothing else was asked for them: no tab opened by the shell, nothing typed for the
            // core to mend, no address or words of the window's own finding.
            assertTrue(core.requests.none { it.open_tab != null || it.submit_address != null || it.open_address != null || it.search_words != null })
        }

    @Test
    fun anIntentThatCarriesNoSharedTextAsksTheCoreNothing() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()

            MainActivity.handedOver(null, model)
            MainActivity.handedOver(Intent(Intent.ACTION_MAIN), model)
            MainActivity.handedOver(Intent(Intent.ACTION_MAIN).putExtra(MainActivity.EXTRA_SHARED, "https://example.com/"), model)
            MainActivity.handedOver(Intent(MainActivity.ACTION_OPEN_SHARED), model)
            MainActivity.handedOver(Intent(MainActivity.ACTION_OPEN_SHARED).putExtra(MainActivity.EXTRA_SHARED, "  "), model)
            // The system's own "send", handed to the window by name as an app could: the window
            // takes shared text from its entry only.
            MainActivity.handedOver(sent("https://example.com/").setClass(context, MainActivity::class.java), model)

            assertEquals(emptyList<Pair<Long, String>>(), shared(core))
            assertTrue(core.requests.none { it.open_address != null || it.search_words != null })
        }

    @Test
    fun whatWasSharedIsNotHandedOverAgainWhenTheWindowIsMadeAgainFromRecentApps() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))
            model.open()
            // The system starts a window again from the list of recent apps with the intent it
            // was first started with, and says so: what was shared was handed over the first time.
            val again = SharedTextActivity.windowIntent(context, "https://example.com/story").addFlags(Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY)

            assertFalse(MainActivity.handedOver(again, model))
            assertEquals(emptyList<Pair<Long, String>>(), shared(core))
            // The first time, it is.
            assertTrue(MainActivity.handedOver(SharedTextActivity.windowIntent(context, "https://example.com/story"), model))
            assertEquals(listOf(1L to "https://example.com/story"), shared(core))
        }

    @Test
    fun textsSharedBeforeTheWindowIsOpenWaitForItEachOfThemInOrder() =
        runTest {
            val core = ScriptedCore(::windowScript)
            val model = BrowserModel(unconfinedSession(core))

            model.openShared("https://example.com/first")
            model.openShared("tigers in the wild")
            model.openShared("https://example.com/first")
            assertEquals("there is no window to open them in yet", emptyList<Pair<Long, String>>(), shared(core))

            model.open()

            // Each of them, once, in the order they came, in the window that opened: one that
            // came twice is handed on twice.
            val came = listOf("https://example.com/first", "tigers in the wild", "https://example.com/first").map { 1L to it }
            assertEquals(came, shared(core))
            model.openShared("https://example.org/")
            assertEquals(came + (1L to "https://example.org/"), shared(core))

            // A window that is closed and opened again does not hand them on a second time.
            model.close()
            model.open()
            assertEquals(came + (1L to "https://example.org/"), shared(core))
        }

    @Test
    fun theSystemIsToldOfTheEntryForTextThatIsSentAndOfNothingElse() {
        fun answers(action: String, type: String): List<ActivityInfo> =
            context.packageManager.queryIntentActivities(Intent(action).setType(type), 0).map { it.activityInfo }.filter { it.packageName == context.packageName }

        assertEquals(listOf(SharedTextActivity::class.java.name), answers(Intent.ACTION_SEND, "text/plain").map { it.name })
        val entry = answers(Intent.ACTION_SEND, "text/plain").single()
        assertTrue("other apps can start it: that is what it is for", entry.exported)
        // The sheet names it as the app.
        assertEquals("WebTiger", entry.loadLabel(context.packageManager).toString())
        // It is never part of the window's task, and is not in the list of recent apps.
        assertEquals("", entry.taskAffinity.orEmpty())
        assertTrue(entry.flags and ActivityInfo.FLAG_EXCLUDE_FROM_RECENTS != 0)
        assertTrue(entry.flags and ActivityInfo.FLAG_NO_HISTORY != 0)
        // Nothing but plain text: not a page's markup, a picture or a file, and not several
        // things at once.
        for ((action, type) in listOf(Intent.ACTION_SEND to "text/html", Intent.ACTION_SEND to "image/png", Intent.ACTION_SEND to "application/pdf", Intent.ACTION_SEND_MULTIPLE to "text/plain")) {
            assertEquals("$action $type", emptyList<String>(), answers(action, type).map { it.name })
        }
    }
}
