// The import page (085 §3.4): a file a person chose is handed to the core in parts, what the
// core says it holds is shown before anything is made, and the core is asked to make its
// Spaces. What a file holds, what is left out of it and what its Spaces become are the core's
// to say: the shell hands the bytes over, asks, and shows what it is told.
package com.tigercodes.webtiger.ui

import android.content.ContentResolver
import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.v1.ApplyImport
import com.tigercodes.webtiger.core.v1.ForgetImport
import com.tigercodes.webtiger.core.v1.ImportRead
import com.tigercodes.webtiger.core.v1.ReadImport
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.design.Tokens
import kotlinx.coroutines.launch
import okio.ByteString.Companion.toByteString
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream

/** Where the import page has its file from. */
sealed interface ImportSource {
    /** The system's own picker of documents: the app, started for real. */
    data object Picker : ImportSource

    /**
     * What a suite gave, in the picker's place: fake mode, and every test. The system's picker
     * is the system's own screen, which neither may put up. With nothing given, no file can be
     * chosen.
     */
    class Given(val file: ByteArray?) : ImportSource
}

/** One thing the page says was left out of a file, or changed: which, and how many. */
internal data class ImportLeftOut(@param:StringRes val words: Int, val count: Long)

/** One count the page says of a file: what is counted, by a name for a test to find the line by and by its words, and how many. */
internal data class ImportCount(val name: String, @param:StringRes val words: Int, val count: Int)

/**
 * A file on its way to being Spaces, for the page it is on. Used on the main thread, as the
 * window's model is.
 *
 * One made with `picture` is a picture of the page (004): a step, and why something was
 * refused, with nothing asked of anybody.
 */
class ImportModel(private val session: BrowserSession, picture: Picture? = null) {
    /** What a picture of the page shows. */
    class Picture(val step: Step, val refusal: String? = null)

    /** Where the page is. */
    sealed interface Step {
        /** Nothing chosen yet. */
        data object Choosing : Step

        /** A file is on its way to the core. */
        data object Reading : Step

        /** The core has said what the file holds. */
        data class Read(val said: ImportRead) : Step

        /** The core is making the Spaces. */
        data object Making : Step

        /** How many Spaces were made. */
        data class Made(val count: Int) : Step
    }

    var step by mutableStateOf(picture?.step ?: Step.Choosing)
        private set

    /** Why the core would not read the file, or make its Spaces, by its code; null when it did, or when nothing has been asked. */
    var refusal by mutableStateOf(picture?.refusal)
        private set

    /** Counts what was asked: an answer to anything but the last question is out of date. */
    private var asked = 0

    /** What the core said of the file, while that is what the page shows. */
    val read: ImportRead? get() = (step as? Step.Read)?.said

    /** There are Spaces to make: the file was read, and has one that fits. */
    val canImport: Boolean get() = read?.space_names?.isNotEmpty() == true

    /** A file can be chosen: nothing is on its way. */
    val canChoose: Boolean get() = step != Step.Reading && step != Step.Making

    /**
     * Hands a file to the core, in parts, in order; and shows what the core says of it. One
     * that is larger than the core takes is refused here, with the core's own code. A part
     * the core refuses is the last that is sent: it has dropped what it had. And no more is
     * sent of a file whose page has gone: the core was told to forget it, and what came after
     * would be a file it kept for nobody.
     */
    fun read(file: ByteArray) {
        if (!canChoose) return
        asked += 1
        val question = asked
        refusal = null
        if (file.size > MOST) {
            step = Step.Choosing
            refusal = "import.too_large"
            return
        }
        step = Step.Reading
        session.scope.launch {
            var said: ImportRead? = null
            var refused: String? = null
            var from = 0
            do {
                val to = minOf(from + PART, file.size)
                try {
                    val answer = session.core.request(Request(read_import = ReadImport(part = file.toByteString(from, to - from), last = to == file.size)))
                    said = answer.import_read
                } catch (no: CoreError.Refused) {
                    refused = no.code
                } catch (_: CoreError) {
                    refused = "import.not_read"
                }
                from = to
            } while (from < file.size && refused == null && question == asked)
            if (question != asked) return@launch
            // What the core said of a file is shown only when it refused no part of it.
            val shown = said
            if (shown != null && refused == null) {
                step = Step.Read(shown)
            } else {
                step = Step.Choosing
                refusal = refused ?: "import.not_read"
            }
        }
    }

    /** The file that was chosen could not be read by the page: nothing is sent. */
    fun couldNotRead() {
        if (!canChoose) return
        asked += 1
        step = Step.Choosing
        refusal = "import.not_read"
    }

    /** The file that was chosen is larger than the core takes: it is not read to the end to find that out. */
    fun tooLarge() {
        if (!canChoose) return
        asked += 1
        step = Step.Choosing
        refusal = "import.too_large"
    }

    /** Asks the core to make the Spaces of the file it read. */
    fun apply() {
        if (!canImport) return
        asked += 1
        val question = asked
        val before = step
        step = Step.Making
        refusal = null
        session.scope.launch {
            // How many were made; or the code the core refused with, when it said one.
            var made: Int? = null
            var refused: String? = null
            try {
                made = session.core.request(Request(apply_import = ApplyImport())).import_applied?.space_ids?.size
            } catch (no: CoreError.Refused) {
                refused = no.code
            } catch (_: CoreError) {
                // Nothing reached the core, or nothing came back: said below, as any making
                // that was not made is.
            }
            if (question != asked) return@launch
            if (made != null) {
                step = Step.Made(made)
            } else {
                // The core forgets a file it would not make for want of room, or of the
                // file: there is another to choose. Any other reason is one the page has no
                // words for but these: the Spaces could not be added, and can be tried again.
                val dropped = refused == "import.no_room" || refused == "import.nothing_read"
                step = if (dropped) Step.Choosing else before
                refusal = if (dropped) refused else "import.not_made"
            }
        }
    }

    /** The page is gone: the core is told it is done with the file, unless its Spaces were made, when it has forgotten it already. */
    fun close() {
        asked += 1
        if (step is Step.Made) return
        session.scope.launch {
            try {
                session.core.request(Request(forget_import = ForgetImport()))
            } catch (_: CoreError) {
                // Nobody is left to tell.
            }
        }
    }

    internal companion object {
        /** The most of a file that is sent in one request: well under what a message may carry. */
        const val PART = 1024 * 1024

        /** The most the core gathers of a file (085 §3.3): a larger one is not handed over at all. */
        const val MOST = 32 * 1024 * 1024
    }
}

/** The words for one of the core's codes of what was left out; null for one this shell has no words for. */
@StringRes
private fun leftOutWords(code: String): Int? =
    when (code) {
        "import.spaces_over" -> R.string.import_left_out_spaces_over
        "import.spaces_named_as_one_there_is" -> R.string.import_left_out_spaces_named_as_one_there_is
        "import.addresses_refused" -> R.string.import_left_out_addresses_refused
        "import.rows_over" -> R.string.import_left_out_rows_over
        "import.favourites_over" -> R.string.import_left_out_favourites_over
        "import.groups_flattened" -> R.string.import_left_out_groups_flattened
        "import.groups_unnamed" -> R.string.import_left_out_groups_unnamed
        "import.groups_over" -> R.string.import_left_out_groups_over
        "import.icons_not_kept" -> R.string.import_left_out_icons_not_kept
        "import.link_rules" -> R.string.import_left_out_link_rules
        "import.tweaks" -> R.string.import_left_out_tweaks
        "import.archived_over" -> R.string.import_left_out_archived_over
        "import.archived_without_space" -> R.string.import_left_out_archived_without_space
        else -> null
    }

/**
 * What was left out of the file, or changed, as lines of the shell's own words: one for each
 * of the core's codes it has words for; and one, with their sum, for what the file says was
 * left out when it was written and for any code it has no words for.
 */
internal fun importLeftOut(said: ImportRead): List<ImportLeftOut> {
    val lines = mutableListOf<ImportLeftOut>()
    var others = 0L
    for (note in said.left_out) {
        if (note.count < 1) continue
        val words = leftOutWords(note.code)
        if (words != null) lines += ImportLeftOut(words, note.count) else others += note.count
    }
    if (others > 0) lines += ImportLeftOut(R.string.import_left_out_other, others)
    return lines
}

/** What the Spaces a file would add have between them, as lines of a name and a number, in the order they are said. */
internal fun importCounts(said: ImportRead): List<ImportCount> =
    listOf(
        ImportCount("spaces", R.string.import_count_spaces, said.space_names.size),
        ImportCount("groups", R.string.import_count_groups, said.groups),
        ImportCount("sites", R.string.import_count_sites, said.sites),
        ImportCount("favourites", R.string.import_count_favourites, said.favourites),
        ImportCount("tabs", R.string.import_count_tabs, said.tabs),
        // The tabs that were put away, which the Spaces' Archives would list (086).
        ImportCount("archived", R.string.import_count_archived, said.archived),
        // And the link rules that would be kept (087).
        ImportCount("link-rules", R.string.import_count_link_rules, said.link_rules),
    )

/** The words that say where a file came from, when the shell has them for that app. */
@StringRes
internal fun importSourceWords(said: ImportRead): Int? =
    when (said.source) {
        "arc" -> R.string.import_source_arc
        "chrome" -> R.string.import_source_chrome
        "edge" -> R.string.import_source_edge
        "brave" -> R.string.import_source_brave
        "firefox" -> R.string.import_source_firefox
        "safari" -> R.string.import_source_safari
        "bookmarks" -> R.string.import_source_bookmarks
        else -> null
    }

/**
 * The kinds of file the system's picker offers: a portable file, which is text, and a file of bookmarks another browser
 * exported, which is HTML (099).
 */
internal val importKinds = arrayOf("application/json", "text/plain", "text/html")

/** The words for a code a file was refused with: its own, or those for a file that could not be read. Never the code's text. */
@StringRes
internal fun importRefusalWords(code: String): Int =
    when (code) {
        "portable.malformed" -> R.string.error_portable_malformed
        "portable.wrong_format" -> R.string.error_portable_wrong_format
        "portable.newer" -> R.string.error_portable_newer
        "import.too_large" -> R.string.error_import_too_large
        "import.no_room" -> R.string.error_import_no_room
        "import.not_made" -> R.string.error_import_not_made
        else -> R.string.error_import_not_read
    }

/** What a file a person chose holds, as the page finds it. */
internal sealed interface Chosen {
    class File(val bytes: ByteArray) : Chosen

    /** Larger than the core takes: not read to its end. */
    data object TooLarge : Chosen

    data object Unreadable : Chosen
}

/**
 * Reads a chosen file, and no more of it than the core takes and a byte: one that goes on
 * past that is too large, whatever anybody says its size is.
 */
internal fun chosenFile(resolver: ContentResolver, file: Uri, most: Int = ImportModel.MOST): Chosen =
    try {
        resolver.openInputStream(file)?.use { stream -> chosenFile(stream, most) } ?: Chosen.Unreadable
    } catch (_: IOException) {
        Chosen.Unreadable
    } catch (_: SecurityException) {
        Chosen.Unreadable
    }

/** What a stream holds, read to its end or to a byte past `most`, whichever comes first. */
internal fun chosenFile(stream: InputStream, most: Int): Chosen {
    val gathered = ByteArrayOutputStream()
    val some = ByteArray(64 * 1024)
    while (gathered.size() <= most) {
        val read = stream.read(some, 0, minOf(some.size, most + 1 - gathered.size()))
        if (read < 0) return Chosen.File(gathered.toByteArray())
        gathered.write(some, 0, read)
    }
    return Chosen.TooLarge
}

/**
 * The page with a model of its own, and the system's picker for a file. Where the file comes
 * from is `source`'s to say: the picker only in the app started for real.
 */
@Composable
internal fun ImportPage(session: BrowserSession, source: ImportSource, onDone: () -> Unit, modifier: Modifier = Modifier) {
    val model = remember(session) { ImportModel(session) }
    // Gone, the page tells the core it is done with the file.
    DisposableEffect(model) { onDispose { model.close() } }
    val resolver = LocalContext.current.contentResolver
    // The system's own picker of documents: the system's screen, which only the app itself,
    // started for real, puts up.
    val picker =
        rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { file ->
            if (file != null) {
                when (val chosen = chosenFile(resolver, file)) {
                    is Chosen.File -> model.read(chosen.bytes)
                    Chosen.TooLarge -> model.tooLarge()
                    Chosen.Unreadable -> model.couldNotRead()
                }
            }
        }
    ImportView(
        model,
        onChoose = {
            when (source) {
                ImportSource.Picker -> picker.launch(importKinds)
                is ImportSource.Given -> source.file?.let(model::read) ?: model.couldNotRead()
            }
        },
        onDone = onDone,
        modifier = modifier,
    )
}

/** The page: what it is for, the button that chooses a file, what was found, and the buttons. The system's Back is its "Cancel". */
@Composable
internal fun ImportView(model: ImportModel, onChoose: () -> Unit, onDone: () -> Unit, modifier: Modifier = Modifier) {
    BackHandler(onBack = onDone)
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(rememberScrollState())
                .padding(Tokens.Space.l)
                .testTag("import-page"),
        verticalArrangement = Arrangement.spacedBy(Tokens.Space.m),
    ) {
        Text(
            text = stringResource(R.string.import_title),
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.semantics { heading() },
        )
        when (val step = model.step) {
            ImportModel.Step.Choosing -> {
                Text(text = stringResource(R.string.import_about))
                Refusal(model)
                Row(horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
                    TextButton(onClick = onChoose, modifier = Modifier.testTag("import-choose")) { Text(stringResource(R.string.import_choose)) }
                    Cancel(onDone)
                }
            }
            ImportModel.Step.Reading -> {
                Text(text = stringResource(R.string.import_reading), modifier = Modifier.testTag("import-reading"))
                Cancel(onDone)
            }
            is ImportModel.Step.Read -> Found(model, step.said, onDone)
            ImportModel.Step.Making -> Text(text = stringResource(R.string.import_making), modifier = Modifier.testTag("import-making"))
            is ImportModel.Step.Made -> {
                Text(text = stringResource(R.string.import_added, step.count), modifier = Modifier.testTag("import-added"))
                TextButton(onClick = onDone, modifier = Modifier.testTag("import-done")) { Text(stringResource(R.string.import_done)) }
            }
        }
    }
}

/** Why the last file was not taken, or its Spaces not made, in words. */
@Composable
private fun Refusal(model: ImportModel) {
    model.refusal?.let { code -> Text(text = stringResource(importRefusalWords(code)), modifier = Modifier.testTag("import-refusal")) }
}

@Composable
private fun Cancel(onDone: () -> Unit) {
    TextButton(onClick = onDone, modifier = Modifier.testTag("import-cancel")) { Text(stringResource(R.string.import_cancel)) }
}

/** What the core says the file holds: where it came from, the Spaces it would add, the counts, and what would be left out; and the buttons. */
@Composable
private fun Found(model: ImportModel, said: ImportRead, onDone: () -> Unit) {
    importSourceWords(said)?.let { words -> Text(text = stringResource(words), modifier = Modifier.testTag("import-source")) }
    if (said.space_names.isEmpty()) {
        Text(text = stringResource(R.string.import_none), modifier = Modifier.testTag("import-none"))
    } else {
        Column {
            Text(text = stringResource(R.string.import_found))
            for (name in said.space_names) {
                Text(text = name.ifEmpty { stringResource(R.string.import_unnamed) }, fontWeight = FontWeight.SemiBold, modifier = Modifier.testTag("import-space"))
            }
        }
        Column {
            for (line in importCounts(said)) {
                Text(text = stringResource(line.words, line.count), modifier = Modifier.testTag("import-count-${line.name}"))
            }
        }
    }
    val leftOut = importLeftOut(said)
    if (leftOut.isNotEmpty()) {
        Column {
            Text(text = stringResource(R.string.import_left_out), fontWeight = FontWeight.SemiBold, modifier = Modifier.semantics { heading() })
            for (line in leftOut) {
                Text(text = stringResource(line.words, line.count.coerceAtMost(Int.MAX_VALUE.toLong()).toInt()), modifier = Modifier.testTag("import-left-out"))
            }
        }
    }
    Refusal(model)
    Row(horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
        if (model.canImport) {
            TextButton(onClick = model::apply, modifier = Modifier.testTag("import-apply")) { Text(stringResource(R.string.import_apply)) }
        }
        Cancel(onDone)
    }
}
