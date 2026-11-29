// Guard's mark as it is drawn (078). The pictures' own check lets a change as small as a mark
// by, so what the mark draws is counted here, in the catalogue's window: a quiet shield, in a
// grey, while Guard is on; and one in the accent's colour, with more to it (it is filled and
// struck through), while it is off.
package com.tigercodes.webtiger.ui

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import com.tigercodes.webtiger.design.WebTigerTheme
import kotlin.math.abs
import kotlin.math.roundToInt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h320dp-notnight-xhdpi")
class GuardMarkDrawnTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    /**
     * What the mark with `tag` draws in the catalogue's window in `state`, in the room it takes
     * in the row (a glyph's, about the middle of what can be pressed): how many pixels are not
     * the field's own fill, and how many of those are in a colour (far from any grey).
     */
    private fun drawn(state: CatalogueState, tag: String): Pair<Int, Int> {
        compose.setContent {
            WebTigerTheme { Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) { CatalogueWindow(state, Modifier.fillMaxSize()) } }
        }
        compose.waitForIdle()
        val node = compose.onNodeWithTag(tag).fetchSemanticsNode()
        val bounds = node.boundsInWindow
        val half = with(node.layoutInfo.density) { 10 * density }
        val picture = Snapshots.picture(compose.activity.window.decorView)
        val left = (bounds.center.x - half).roundToInt()
        val right = (bounds.center.x + half).roundToInt()
        val top = (bounds.center.y - half).roundToInt()
        val bottom = (bounds.center.y + half).roundToInt()
        val ground = picture.getPixel(left, top)
        var ink = 0
        var coloured = 0
        for (y in top until bottom) {
            for (x in left until right) {
                val pixel = picture.getPixel(x, y)
                val channels = listOf(16, 8, 0).map { (pixel shr it) and 0xFF }
                val grounds = listOf(16, 8, 0).map { (ground shr it) and 0xFF }
                if (channels.zip(grounds).any { (a, b) -> abs(a - b) > 40 }) {
                    ink += 1
                    if (channels.max() - channels.min() > 90) coloured += 1
                }
            }
        }
        return ink to coloured
    }

    @Test
    fun theMarkIsAQuietShieldWhileGuardIsOn() {
        val (ink, coloured) = drawn(CatalogueState.SECURE, "guard-on")
        assertTrue("a shield is drawn: $ink", ink > 60)
        assertTrue("quiet, in a grey: $coloured", coloured < 10)
    }

    @Test
    fun theMarkIsInAColourAndHasMoreToItWhileGuardIsOff() {
        val (ink, coloured) = drawn(CatalogueState.GUARD_OFF, "guard-off")
        assertTrue("off is said in a colour: $coloured", coloured > 60)
        // A filled shield: more than twice an outline's worth.
        assertTrue("and by a shield that is filled: $ink", ink > 300)
    }

    @Test
    fun thereIsNoMarkWhileThePageIsOnItsWayOrThereIsNone() {
        var state by mutableStateOf(CatalogueState.EMPTY)
        compose.setContent {
            WebTigerTheme {
                Surface(modifier = Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) { key(state) { CatalogueWindow(state, Modifier.fillMaxSize()) } }
            }
        }
        for (next in listOf(CatalogueState.EMPTY, CatalogueState.LOADING, CatalogueState.FAILED, CatalogueState.SUGGESTIONS)) {
            state = next
            compose.waitForIdle()
            assertEquals("$next", 0, compose.onAllNodesWithTag("guard-on").fetchSemanticsNodes().size + compose.onAllNodesWithTag("guard-off").fetchSemanticsNodes().size)
        }
        // And there is one once a page has arrived: the same window, the next state.
        state = CatalogueState.SECURE
        compose.waitForIdle()
        assertEquals(1, compose.onAllNodesWithTag("guard-on").fetchSemanticsNodes().size)
    }
}
