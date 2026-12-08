// The import page (085 §3.4), its model against a scripted core whose answers the test can
// hold back: a file is handed to the core in parts, in order, each after the one before was
// answered; what the core says of it is what the page shows; the core is asked to make the
// Spaces, and told when the page is done with a file; and what the core says was left out is
// said in the shell's own words.
package com.tigercodes.webtiger.ui

import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.CoreClient
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.ScriptedCore
import com.tigercodes.webtiger.core.v1.Ack
import com.tigercodes.webtiger.core.v1.ImportApplied
import com.tigercodes.webtiger.core.v1.ImportNote
import com.tigercodes.webtiger.core.v1.ImportRead
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.Response
import com.tigercodes.webtiger.ui.ImportModel.Step
import com.tigercodes.webtiger.webview.FakePages
import com.tigercodes.webtiger.webview.SystemWebViewEngine
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.ByteArrayInputStream
import java.io.InputStream

/**
 * A core whose answers, while it `holds`, wait until the test lets each go. What it answers,
 * or refuses with, is made when it is asked, as a core's is.
 */
private class HeldImportAnswers(private val core: ScriptedCore) : CoreClient by core {
    var holds = false
    val held = ArrayList<CompletableDeferred<Unit>>()

    override suspend fun request(request: Request): Response {
        val answer = runCatching { core.request(request) }
        if (holds) CompletableDeferred<Unit>().also { held.add(it) }.await()
        return answer.getOrThrow()
    }
}

private const val PART = ImportModel.PART
private const val MOST = ImportModel.MOST

@OptIn(ExperimentalCoroutinesApi::class)
class ImportModelTest {
    /** The code a part that is not the last is refused with. */
    private var refusesAPart: String? = null

    /** The code a file's last part is refused with. */
    private var refusesTheFile: String? = null

    /** The code the making is refused with. */
    private var refusesToMake: String? = null

    /** What the core says of a file at its last part; null, and it says nothing of a file. */
    private var says: ImportRead? = said()

    /** The core answers the making with the Spaces made; or with something else. */
    private var makes = true

    /** Nothing reaches the core. */
    private var fails = false

    /** At so many parts that are not the last, the core says what the file holds, as no core should: before it refuses the next. */
    private var saysEarly = 0

    /** What a core says of a file: two Spaces, their counts, and what would be left out. */
    private fun said(spaces: List<String> = listOf("Work", "Play"), leftOut: List<Pair<String, Long>> = emptyList()): ImportRead =
        ImportRead(
            source = "arc",
            space_names = spaces,
            groups = 31,
            sites = 212,
            favourites = 9,
            tabs = 40,
            archived = 120,
            link_rules = 6,
            left_out = leftOut.map { (code, count) -> ImportNote(code = code, count = count) },
        )

    private fun script(request: Request): Response {
        if (fails) throw CoreError.NotSent(1)
        val part = request.read_import
        return when {
            part != null && !part.last -> {
                if (saysEarly > 0) {
                    saysEarly -= 1
                    return Response(import_read = said())
                }
                refusesAPart?.let { throw CoreError.Refused(it, "") }
                Response(ack = Ack())
            }
            part != null -> {
                refusesTheFile?.let { throw CoreError.Refused(it, "") }
                says?.let { Response(import_read = it) } ?: Response(ack = Ack())
            }
            request.apply_import != null -> {
                refusesToMake?.let { throw CoreError.Refused(it, "") }
                if (makes) Response(import_applied = ImportApplied(space_ids = listOf(7L, 8L))) else Response(ack = Ack())
            }
            else -> Response(ack = Ack())
        }
    }

    private val scripted = ScriptedCore(::script)
    private val core = HeldImportAnswers(scripted)

    private fun TestScope.model(): ImportModel {
        val scope = CoroutineScope(backgroundScope.coroutineContext + UnconfinedTestDispatcher(testScheduler))
        return ImportModel(BrowserSession(core, SystemWebViewEngine(FakePages()), scope))
    }

    /** The parts of a file the core was handed, in order: each one's length, and `!` on the one said to be the last. */
    private fun parts(): List<String> = scripted.requests.mapNotNull { it.read_import }.map { "${it.part.size}${if (it.last) "!" else ""}" }

    /** What the core was asked, but for the parts of a file. */
    private fun asked(): List<String> =
        scripted.requests.mapNotNull { request ->
            when {
                request.apply_import != null -> "apply"
                request.forget_import != null -> "forget"
                else -> null
            }
        }

    @Test
    fun aFileIsHandedToTheCoreInPartsInOrderAndWhatTheCoreSaysIsShown() =
        runTest {
            core.holds = true
            val model = model()
            assertEquals(Step.Choosing, model.step)
            assertTrue(model.canChoose)
            assertFalse(model.canImport)

            // Two megabytes and a half: three parts, each sent when the one before was
            // answered, the last of them said to be the last.
            val file = ByteArray(PART) { 1 } + ByteArray(PART) { 2 } + ByteArray(PART / 2) { 3 }
            model.read(file)
            assertEquals(listOf("$PART"), parts())
            assertEquals("nothing is shown until the core has said", Step.Reading, model.step)
            assertFalse("and no other file is chosen meanwhile", model.canChoose)
            model.read(ByteArray(3))
            model.couldNotRead()
            model.tooLarge()
            assertEquals(listOf("$PART"), parts())
            assertEquals(Step.Reading, model.step)
            assertNull(model.refusal)
            core.held[0].complete(Unit)
            assertEquals(listOf("$PART", "$PART"), parts())
            core.held[1].complete(Unit)
            assertEquals(listOf("$PART", "$PART", "${PART / 2}!"), parts())
            assertEquals(Step.Reading, model.step)
            core.held[2].complete(Unit)
            assertEquals(Step.Read(said()), model.step)
            assertTrue(model.canImport)
            assertTrue(model.canChoose)
            assertNull(model.refusal)
            val handed = scripted.requests.mapNotNull { it.read_import }.fold(ByteArray(0)) { whole, part -> whole + part.part.toByteArray() }
            assertArrayEquals("the parts are the file, in order", file, handed)
        }

    @Test
    fun aFileOfExactlyAPartIsOnePartAndAFileOfNothingIsOneEmptyPart() =
        runTest {
            model().read(ByteArray(PART) { 1 })
            assertEquals(listOf("$PART!"), parts())
            model().read(ByteArray(0))
            assertEquals(listOf("$PART!", "0!"), parts())
            model().read(ByteArray(PART + 1) { 1 })
            assertEquals(listOf("$PART!", "0!", "$PART", "1!"), parts())
        }

    @Test
    fun aFileLargerThanTheCoreTakesIsNotHandedOverAtAll() =
        runTest {
            val model = model()
            model.read(ByteArray(MOST + 1))
            assertEquals("nothing of it is sent", emptyList<String>(), parts())
            assertEquals(Step.Choosing, model.step)
            assertEquals("import.too_large", model.refusal)
            assertTrue("another can be chosen", model.canChoose)
            // One of exactly that size is handed over, in thirty-two parts.
            model.read(ByteArray(MOST))
            assertEquals(32, parts().size)
            assertEquals("$PART!", parts().last())
            assertNull("the last refusal is not said of the next file", model.refusal)
            assertEquals(Step.Read(said()), model.step)

            // The page could not read what was chosen: it says so, with nothing sent.
            val before = scripted.requests.size
            val unread = model()
            unread.couldNotRead()
            assertEquals("import.not_read", unread.refusal)
            assertEquals(Step.Choosing, unread.step)
            unread.tooLarge()
            assertEquals("import.too_large", unread.refusal)
            assertEquals(before, scripted.requests.size)
        }

    @Test
    fun aFileTheCoreRefusesIsSaidByItsCodeAndAnotherCanBeChosen() =
        runTest {
            refusesTheFile = "portable.newer"
            val model = model()
            model.read("{}".toByteArray())
            assertEquals(Step.Choosing, model.step)
            assertEquals("portable.newer", model.refusal)
            assertTrue(model.canChoose)
            assertFalse(model.canImport)

            // The next one is taken: what was said of the last is not said of it.
            refusesTheFile = null
            model.read("{}".toByteArray())
            assertEquals(Step.Read(said()), model.step)
            assertNull(model.refusal)

            // A part the core refuses is the last that is sent: it has dropped what it had.
            val sent = parts().size
            refusesAPart = "import.too_large"
            val large = model()
            large.read(ByteArray(PART * 2 + 1))
            assertEquals(listOf("$PART"), parts().drop(sent))
            assertEquals(Step.Choosing, large.step)
            assertEquals("import.too_large", large.refusal)
            // Whatever it said of the file before it refused a part of it is not shown.
            val before = parts().size
            saysEarly = 1
            val early = model()
            early.read(ByteArray(PART * 2 + 1))
            assertEquals(2, parts().size - before)
            assertEquals(Step.Choosing, early.step)
            assertEquals("import.too_large", early.refusal)
            assertNull(early.read)
            refusesAPart = null

            // A core that says nothing of the file at its last part, and one nothing reaches:
            // the file could not be read.
            says = null
            val unsaid = model()
            unsaid.read("{}".toByteArray())
            assertEquals(Step.Choosing, unsaid.step)
            assertEquals("import.not_read", unsaid.refusal)
            says = said()
            fails = true
            val unsent = model()
            val reached = scripted.requests.size
            unsent.read(ByteArray(PART * 2 + 1))
            assertEquals(Step.Choosing, unsent.step)
            assertEquals("import.not_read", unsent.refusal)
            assertEquals("and no more of it is sent after the part that did not arrive", 1, scripted.requests.size - reached)
        }

    @Test
    fun eachCodeAFileIsRefusedWithHasWordsAndOneNeverHeardOfIsAFileThatCouldNotBeRead() {
        assertEquals(R.string.error_portable_newer, importRefusalWords("portable.newer"))
        assertEquals(R.string.error_portable_malformed, importRefusalWords("portable.malformed"))
        assertEquals(R.string.error_portable_wrong_format, importRefusalWords("portable.wrong_format"))
        assertEquals(R.string.error_import_too_large, importRefusalWords("import.too_large"))
        assertEquals(R.string.error_import_no_room, importRefusalWords("import.no_room"))
        assertEquals(R.string.error_import_not_made, importRefusalWords("import.not_made"))
        assertEquals(R.string.error_import_not_read, importRefusalWords("import.not_read"))
        assertEquals(R.string.error_import_not_read, importRefusalWords("something.else"))
        assertEquals(R.string.error_import_not_read, importRefusalWords(""))
    }

    @Test
    fun importAsksTheCoreToMakeTheSpacesAndSaysHowManyWereMade() =
        runTest {
            val model = model()
            // With no file read there is nothing to make, and nothing is asked.
            model.apply()
            assertEquals(emptyList<String>(), asked())
            model.read("{}".toByteArray())
            core.holds = true
            model.apply()
            assertEquals(listOf("apply"), asked())
            assertEquals(Step.Making, model.step)
            assertFalse(model.canChoose)
            // Asked once: pressed again while the Spaces are being made, nothing more is asked.
            model.apply()
            model.read("{}".toByteArray())
            assertEquals(listOf("apply"), asked())
            assertEquals(1, parts().size)
            core.held[0].complete(Unit)
            assertEquals(Step.Made(2), model.step)
            // The core has forgotten the file: the page, closed, tells it nothing more.
            model.close()
            assertEquals(listOf("apply"), asked())

            // A file with no Space in it is shown, and has nothing to make.
            core.holds = false
            says = said(spaces = emptyList())
            val empty = model()
            empty.read("{}".toByteArray())
            assertEquals(Step.Read(said(spaces = emptyList())), empty.step)
            assertFalse(empty.canImport)
            empty.apply()
            assertEquals(listOf("apply"), asked())
        }

    /** A model that has read a file, and what it does when "Import" is pressed. */
    private fun TestScope.pressed(): ImportModel {
        val model = model()
        model.read("{}".toByteArray())
        assertEquals(Step.Read(said()), model.step)
        model.apply()
        return model
    }

    @Test
    fun aMakingTheCoreRefusesIsSaidAndThePageIsWhereItCanGoOnFrom() =
        runTest {
            // No room, or no file: the core has dropped the file, and there is another to choose.
            refusesToMake = "import.no_room"
            val full = pressed()
            assertEquals(Step.Choosing, full.step)
            assertEquals("import.no_room", full.refusal)
            refusesToMake = "import.nothing_read"
            val forgotten = pressed()
            assertEquals(Step.Choosing, forgotten.step)
            assertEquals("import.nothing_read", forgotten.refusal)
            // The store refused: what the file holds is still shown, and the page says the
            // Spaces could not be added, whatever the store's own code was.
            refusesToMake = "store.query"
            val failing = pressed()
            assertEquals(Step.Read(said()), failing.step)
            assertEquals("import.not_made", failing.refusal)
            assertTrue("and it can be tried again", failing.canImport)
            // A core that answers with something else, and one nothing reaches.
            refusesToMake = null
            makes = false
            val unmade = pressed()
            assertEquals(Step.Read(said()), unmade.step)
            assertEquals("import.not_made", unmade.refusal)
            makes = true
            val unsent = model()
            unsent.read("{}".toByteArray())
            fails = true
            unsent.apply()
            assertEquals(Step.Read(said()), unsent.step)
            assertEquals("import.not_made", unsent.refusal)
            // Tried again, and made: why it was not is said no more.
            fails = false
            unsent.apply()
            assertEquals(Step.Made(2), unsent.step)
            assertNull(unsent.refusal)
        }

    @Test
    fun aPageThatIsClosedTellsTheCoreItIsDoneWithTheFile() =
        runTest {
            val model = model()
            model.read("{}".toByteArray())
            model.close()
            assertEquals(listOf("forget"), asked())
            // Closed before any file was chosen, it says the same: the core has nothing to drop.
            model().close()
            assertEquals(listOf("forget", "forget"), asked())
            // And a core nothing reaches is told nothing, with nothing said of it.
            fails = true
            model().close()
        }

    @Test
    fun aFileWhosePageHasGoneIsSentNoFurtherAndWhatIsSaidOfItIsShownNowhere() =
        runTest {
            core.holds = true
            val model = model()
            model.read(ByteArray(PART * 2 + 1))
            assertEquals(listOf("$PART"), parts())
            model.close()
            assertEquals(listOf("forget"), asked())
            // The first part is answered: the rest of the file is not sent after the core was
            // told to forget it.
            core.held[0].complete(Unit)
            assertEquals(listOf("$PART"), parts())
            assertEquals(Step.Reading, model.step)

            // A file of one part, whose page went before the core had said: nothing is shown.
            val small = model()
            small.read("{}".toByteArray())
            small.close()
            // (Held so far: the first file's part and its forgetting, and this one's two.)
            assertEquals(4, core.held.size)
            core.held[2].complete(Unit)
            assertEquals(Step.Reading, small.step)
            assertNull(small.read)

            // And a making answered to a page that has gone is not said to be made.
            core.holds = false
            val making = model()
            making.read("{}".toByteArray())
            core.holds = true
            making.apply()
            val applying = core.held.last()
            making.close()
            assertEquals(listOf("forget", "forget", "apply", "forget"), asked())
            applying.complete(Unit)
            assertEquals(Step.Making, making.step)
        }

    @Test
    fun whatWasLeftOutIsSaidInTheShellsWordsAndWhatItHasNoWordsForIsOneLine() {
        val lines =
            importLeftOut(
                said(
                    leftOut =
                        listOf(
                            "import.spaces_over" to 1L,
                            "import.addresses_refused" to 3L,
                            "import.tweaks" to 0L,
                            "file.arc.boosts" to 4L,
                            "import.something_new" to 2L,
                            "file.arc.other" to 5L,
                            "import.link_rules" to 6L,
                            // A file's own code is none of the core's, whatever it ends in.
                            "file.import.tweaks" to 7L,
                        ),
                ),
            )
        assertEquals(
            listOf(
                ImportLeftOut(R.string.import_left_out_spaces_over, 1),
                ImportLeftOut(R.string.import_left_out_addresses_refused, 3),
                ImportLeftOut(R.string.import_left_out_link_rules, 6),
                ImportLeftOut(R.string.import_left_out_other, 18),
            ),
            lines,
        )
        assertEquals(emptyList<ImportLeftOut>(), importLeftOut(said()))
        // Every code the core has is one the shell has words for: its own.
        val words =
            mapOf(
                "spaces_over" to R.string.import_left_out_spaces_over,
                "spaces_named_as_one_there_is" to R.string.import_left_out_spaces_named_as_one_there_is,
                "addresses_refused" to R.string.import_left_out_addresses_refused,
                "rows_over" to R.string.import_left_out_rows_over,
                "favourites_over" to R.string.import_left_out_favourites_over,
                "groups_flattened" to R.string.import_left_out_groups_flattened,
                "groups_unnamed" to R.string.import_left_out_groups_unnamed,
                "groups_over" to R.string.import_left_out_groups_over,
                "icons_not_kept" to R.string.import_left_out_icons_not_kept,
                "link_rules" to R.string.import_left_out_link_rules,
                "tweaks" to R.string.import_left_out_tweaks,
                "archived_over" to R.string.import_left_out_archived_over,
                "archived_without_space" to R.string.import_left_out_archived_without_space,
            )
        for ((code, own) in words) {
            assertEquals(code, listOf(ImportLeftOut(own, 2)), importLeftOut(said(leftOut = listOf("import.$code" to 2L))))
        }
        assertEquals(13, words.values.toSet().size)
    }

    @Test
    fun whatAFileHoldsIsSaidAsLinesOfANameAndANumberAndWhereItCameFromWhenThereAreWordsForIt() {
        assertEquals(
            listOf(
                ImportCount("spaces", R.string.import_count_spaces, 2),
                ImportCount("groups", R.string.import_count_groups, 31),
                ImportCount("sites", R.string.import_count_sites, 212),
                ImportCount("favourites", R.string.import_count_favourites, 9),
                ImportCount("tabs", R.string.import_count_tabs, 40),
                ImportCount("archived", R.string.import_count_archived, 120),
                ImportCount("link-rules", R.string.import_count_link_rules, 6),
            ),
            importCounts(said()),
        )
        assertEquals(R.string.import_source_arc, importSourceWords(said()))
        assertEquals(R.string.import_source_chrome, importSourceWords(said().copy(source = "chrome")))
        assertEquals(R.string.import_source_edge, importSourceWords(said().copy(source = "edge")))
        assertEquals(R.string.import_source_brave, importSourceWords(said().copy(source = "brave")))
        assertEquals(R.string.import_source_firefox, importSourceWords(said().copy(source = "firefox")))
        assertEquals(R.string.import_source_safari, importSourceWords(said().copy(source = "safari")))
        assertEquals(R.string.import_source_bookmarks, importSourceWords(said().copy(source = "bookmarks")))
        // The picker offers a portable file and a file of bookmarks (099).
        assertEquals(listOf("application/json", "text/plain", "text/html"), importKinds.toList())
        assertNull(importSourceWords(said().copy(source = "another")))
        assertNull(importSourceWords(said().copy(source = "")))
    }

    /** A stream that gives what it holds a few bytes at a time, and counts what was taken of it. */
    private class Trickle(bytes: ByteArray) : InputStream() {
        private val under = ByteArrayInputStream(bytes)
        var taken = 0

        override fun read(): Int = under.read().also { if (it >= 0) taken += 1 }

        override fun read(into: ByteArray, from: Int, most: Int): Int = under.read(into, from, minOf(most, 4)).also { if (it > 0) taken += it }
    }

    @Test
    fun aChosenFileIsReadToItsEndUnlessItGoesOnPastWhatTheCoreTakes() {
        val eight = ByteArray(8) { it.toByte() }
        assertArrayEquals(eight, (chosenFile(Trickle(eight), most = 8) as Chosen.File).bytes)
        assertArrayEquals(eight, (chosenFile(Trickle(eight), most = 100) as Chosen.File).bytes)
        assertArrayEquals(ByteArray(0), (chosenFile(Trickle(ByteArray(0)), most = 8) as Chosen.File).bytes)
        assertEquals(Chosen.TooLarge, chosenFile(Trickle(ByteArray(9)), most = 8))
        // One that goes on is not read to its end to find that out: a byte past the most.
        val long = Trickle(ByteArray(5_000))
        assertEquals(Chosen.TooLarge, chosenFile(long, most = 8))
        assertEquals(9, long.taken)
        // A megabyte and more, in the pieces a stream gives it in.
        val large = ByteArray(PART + 77) { (it % 251).toByte() }
        assertArrayEquals(large, (chosenFile(ByteArrayInputStream(large), most = MOST) as Chosen.File).bytes)
    }
}
