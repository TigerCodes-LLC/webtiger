// The part of a web view's context that the window lends its activity to (032): found however
// the adapter has wrapped it. On the JVM, with plain views: what is tested is the looking.
package com.tigercodes.webtiger.ui

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.content.MutableContextWrapper
import android.os.Looper
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import androidx.test.core.app.ApplicationProvider
import com.tigercodes.webtiger.webview.SearchingContext
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import java.time.Duration

@RunWith(RobolectricTestRunner::class)
class WebViewHostTest {
    private val application: Context = ApplicationProvider.getApplicationContext()

    @Test
    fun whatIsLentAnActivityIsFoundInsideWhateverItIsWrappedIn() {
        val lendable = MutableContextWrapper(application)

        // By itself, as web views were made before the adapter wrapped their context.
        assertSame(lendable, View(lendable).lent())
        // Inside the adapter's own context, which hears what the WebView asks to have started
        // (023): the way every web view is made. Looked for only at the top, it was not found,
        // and no web view was lent an activity.
        assertSame(lendable, View(SearchingContext(lendable) {}).lent())
        // And however deep.
        assertSame(lendable, View(ContextWrapper(ContextWrapper(SearchingContext(lendable) {}))).lent())
        // The outermost of two is the one a web view's own context is.
        val outer = MutableContextWrapper(ContextWrapper(lendable))
        assertSame(outer, View(outer).lent())
    }

    /** A touch on a place, as the system hands one down: at a time, at a point. */
    private fun WebViewPlace.touch(action: Int, y: Float, down: Long, after: Long = 0) {
        val event = MotionEvent.obtain(down, down + after, action, 100f, y, 0)
        dispatchTouchEvent(event)
        event.recycle()
    }

    /**
     * A place says a tap in its page (084), by the system's own measure of one, and takes
     * nothing: the page has every touch it had. A touch that scrolls is no tap, nor is a
     * press that is held.
     */
    @Test
    fun aPlaceSaysATapInItsPageAndThePageHasEveryTouch() {
        val activity = Robolectric.buildActivity(Activity::class.java).create().get()
        val place = WebViewPlace(activity)
        var taps = 0
        place.onTap = { taps += 1 }
        val seen = mutableListOf<Int>()
        val page =
            object : View(activity) {
                override fun onTouchEvent(event: MotionEvent): Boolean {
                    seen += event.actionMasked
                    return true
                }
            }
        place.addView(page)
        place.layout(0, 0, 400, 800)
        page.layout(0, 0, 400, 800)

        // A tap: down and up at one point.
        var down = SystemClock.uptimeMillis()
        place.touch(MotionEvent.ACTION_DOWN, 100f, down)
        place.touch(MotionEvent.ACTION_UP, 100f, down, after = 40)
        assertEquals("a tap is said", 1, taps)
        assertEquals("and the page had it", listOf(MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP), seen)

        // A scroll: the touch moves further than a tap may. No tap; the page has every part.
        seen.clear()
        down = SystemClock.uptimeMillis()
        place.touch(MotionEvent.ACTION_DOWN, 100f, down)
        place.touch(MotionEvent.ACTION_MOVE, 500f, down, after = 30)
        place.touch(MotionEvent.ACTION_UP, 500f, down, after = 60)
        assertEquals("a scroll is no tap", 1, taps)
        assertEquals(listOf(MotionEvent.ACTION_DOWN, MotionEvent.ACTION_MOVE, MotionEvent.ACTION_UP), seen)

        // A press that is held, as a link's menu is asked for: no tap.
        down = SystemClock.uptimeMillis()
        place.touch(MotionEvent.ACTION_DOWN, 100f, down)
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofSeconds(2))
        place.touch(MotionEvent.ACTION_UP, 100f, down, after = 2000)
        assertEquals("a press that is held is no tap", 1, taps)

        // With nobody to tell, a tap is the page's alone.
        place.onTap = null
        down = SystemClock.uptimeMillis()
        place.touch(MotionEvent.ACTION_DOWN, 100f, down)
        place.touch(MotionEvent.ACTION_UP, 100f, down, after = 40)
        assertEquals(1, taps)
    }

    @Test
    fun aViewWhoseContextCanBeLentNothingHasNone() {
        assertNull(View(application).lent())
        assertNull(View(ContextWrapper(application)).lent())
        val activity = Robolectric.buildActivity(Activity::class.java).create().get()
        assertNull("an activity's own views are not lent one", View(activity).lent())
    }

    @Test
    fun lentAnActivityTheViewsContextIsThatActivitysAndThenTheApplicationsAgain() {
        val lendable = MutableContextWrapper(application)
        val view = View(SearchingContext(lendable) {})
        val activity = Robolectric.buildActivity(Activity::class.java).create().get()

        view.lent()?.baseContext = activity
        assertSame("what the view asks its context for now comes from the activity", activity, lendable.baseContext)
        assertSame(activity.windowManager, view.context.getSystemService(Context.WINDOW_SERVICE))

        view.lent()?.baseContext = application
        assertSame(application, lendable.baseContext)
    }
}
