// Whose document a pressed link is in (073), with no WebView: what counts as said of the
// touch that is on the page, and how a script's word is read.
package com.tigercodes.webtiger.webview

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private const val LINK = "https://example.com/pay?to=someone"
private const val OTHER = "https://example.com/pay?to=another"
private const val PICTURE = "https://example.com/pictures/tiger.png"
private val OWN = InDocument("https://example.com", framed = false)
private val FRAMES = InDocument("https://frames.example.net", framed = true)

class PressedInTest {
    private val pressedIn = PressedIn()

    @Test
    fun aLinkIsInTheDocumentThatSaidTheTouchBeganOnIt() {
        assertNull("nothing was said yet", pressedIn.document(Pressed(link = LINK)))

        pressedIn.touched()
        pressedIn.heard(PressedIn.Said(LINK, "", OWN))

        assertEquals(OWN, pressedIn.document(Pressed(link = LINK)))
        // Asked again of the same touch, the same.
        assertEquals(OWN, pressedIn.document(Pressed(link = LINK)))
    }

    @Test
    fun whatWasSaidBeforeTheFingerCameDownIsNotOfThisTouch() {
        pressedIn.heard(PressedIn.Said(LINK, "", OWN))

        // A finger comes down, and no document says anything of it: a frame whose script
        // was kept from speaking. What the page said of its own link a moment ago, of the
        // very same address, does not stand in for it.
        pressedIn.touched()

        assertNull(pressedIn.document(Pressed(link = LINK)))
    }

    @Test
    fun aWordOfAnotherAddressIsNotOfWhatWasPressed() {
        pressedIn.touched()
        pressedIn.heard(PressedIn.Said(OTHER, PICTURE, OWN))

        assertNull("another link", pressedIn.document(Pressed(link = LINK)))
        assertNull("another link, with the same picture in it", pressedIn.document(Pressed(link = LINK, picture = PICTURE)))
        assertNull("nothing was pressed", pressedIn.document(Pressed()))
        assertEquals("the link it was said of", OWN, pressedIn.document(Pressed(link = OTHER, picture = PICTURE)))
    }

    @Test
    fun aPictureThatIsNoLinkIsKnownByItsOwnAddressAndOneThatIsALinkByWhereItLeads() {
        pressedIn.touched()
        pressedIn.heard(PressedIn.Said("", PICTURE, FRAMES))
        assertEquals(FRAMES, pressedIn.document(Pressed(picture = PICTURE)))
        assertNull("another picture", pressedIn.document(Pressed(picture = "https://example.com/pictures/lion.png")))
        assertNull("a link that leads where the picture is: the script said of no link", pressedIn.document(Pressed(link = PICTURE)))

        pressedIn.touched()
        pressedIn.heard(PressedIn.Said(LINK, PICTURE, FRAMES))
        // By where the link leads, whatever the picture in it.
        assertEquals(FRAMES, pressedIn.document(Pressed(link = LINK, picture = PICTURE)))
        assertEquals(FRAMES, pressedIn.document(Pressed(link = LINK)))
        assertEquals("the picture alone: it is in that document, whatever link it is in", FRAMES, pressedIn.document(Pressed(picture = PICTURE)))
    }

    @Test
    fun theLastToSpeakOfATouchStands() {
        pressedIn.touched()
        pressedIn.heard(PressedIn.Said(LINK, "", OWN))
        pressedIn.heard(PressedIn.Said(LINK, "", FRAMES))

        assertEquals(FRAMES, pressedIn.document(Pressed(link = LINK)))
    }

    @Test
    fun aScriptsWordIsReadWithWhoseDocumentTheWebViewSaidItWas() {
        val own = PressedIn.parse("$LINK\n", "https://example.com", mainFrame = true)
        assertEquals(PressedIn.Said(LINK, "", OWN), own)

        val framed = PressedIn.parse("$LINK\n$PICTURE", "https://frames.example.net", mainFrame = false)
        assertEquals(PressedIn.Said(LINK, PICTURE, FRAMES), framed)

        val picture = PressedIn.parse("\n$PICTURE", "null", mainFrame = false)
        assertEquals("a document of no origin is said as the WebView says it", PressedIn.Said("", PICTURE, InDocument("null", framed = true)), picture)
    }

    @Test
    fun whatIsNoWordOfTheScriptsIsNotRead() {
        for (word in listOf("", "\n", LINK, "$LINK\n$PICTURE\n", "$LINK\n$PICTURE\n$OTHER", "a\nb\nc\nd")) {
            assertNull(word, PressedIn.parse(word, "https://example.com", mainFrame = true))
        }
        val long = "https://example.com/" + "a".repeat(PressedIn.LONGEST)
        assertNull("a link too long to be said", PressedIn.parse("$long\n", "https://example.com", mainFrame = true))
        assertNull("a picture too long to be said", PressedIn.parse("$LINK\n$long", "https://example.com", mainFrame = true))
        val longest = "https://example.com/" + "a".repeat(PressedIn.LONGEST - 20)
        assertEquals(longest, PressedIn.parse("$longest\n", "https://example.com", mainFrame = true)?.link)
    }

    @Test
    fun theScriptTakesItsEarOutOfThePageAndHearsOnlyTheEnginesOwnTouches() {
        val script = PressedIn.SCRIPT
        assertTrue("it takes the ear for itself", script.contains("var tell = window.${PressedIn.NAME};"))
        assertTrue("and its name out of the page", script.contains("delete window.${PressedIn.NAME};"))
        assertTrue("a touch a script made is not heard", script.contains("if (!event.isTrusted) { return; }"))
        assertTrue("before any listener of the page's, and without keeping the page from scrolling", script.contains("{ capture: true, passive: true }"))
        assertFalse("it reads no words of the page", script.contains("textContent") || script.contains("innerText") || script.contains("getSelection"))
    }
}
