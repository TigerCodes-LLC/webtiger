// The page of lists (081 §3.5), drawn: the lists of rules a person added to Guard, each with
// what the core says of it; a field for another's address; and "Update Now". Nothing is
// decided here: every press is a request, and the page shows what the core then says.
//
// The field is told to correct and capitalise nothing: an address is not prose.
package com.tigercodes.webtiger.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.GuardList
import com.tigercodes.webtiger.design.Tokens
import kotlinx.coroutines.delay
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.Locale

/**
 * The page with a model of its own: what the core says the lists are is asked when it opens,
 * and again every so often while one of them is being fetched.
 */
@Composable
internal fun GuardListsPage(session: BrowserSession, onDone: () -> Unit, modifier: Modifier = Modifier) {
    val model = remember(session) { GuardListsModel(session) }
    LaunchedEffect(model) { model.reload() }
    // What the core says of a list that is on its way changes with nobody pressing anything.
    // It ends with the page, and when no list is being fetched.
    val fetching = model.isFetching
    LaunchedEffect(model, fetching) {
        while (fetching) {
            delay(GuardListsModel.ASK_AGAIN_MS)
            model.reload()
        }
    }
    GuardListsView(model, onDone, modifier)
}

/**
 * The page: what a list is, the field, the lists, and the buttons. The system's Back is its
 * "Done". Times are shown in `zone` and as `locale` writes them: the person's own, unless a
 * picture of the page is to be the same wherever it is drawn.
 */
@Composable
internal fun GuardListsView(
    model: GuardListsModel,
    onDone: () -> Unit,
    modifier: Modifier = Modifier,
    zone: ZoneId = ZoneId.systemDefault(),
    locale: Locale = LocalConfiguration.current.locales[0],
) {
    BackHandler(onBack = onDone)
    val times = remember(zone, locale) { DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT).withLocale(locale).withZone(zone) }
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(rememberScrollState())
                .padding(Tokens.Space.l)
                .testTag("lists-page"),
        verticalArrangement = Arrangement.spacedBy(Tokens.Space.m),
    ) {
        Text(
            text = stringResource(R.string.lists_title),
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.semantics { heading() },
        )
        Text(text = stringResource(R.string.lists_about))
        Adding(model)
        // Nothing is said until the core has answered: not that there are no lists.
        if (model.saysNone) {
            Text(text = stringResource(R.string.lists_none), modifier = Modifier.testTag("lists-none"))
        } else if (model.lists.isNotEmpty()) {
            for (list in model.lists) {
                HorizontalDivider(color = Tokens.Palette.hairline.current)
                ListRow(list, model, times)
            }
            HorizontalDivider(color = Tokens.Palette.hairline.current)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
            TextButton(onClick = onDone, modifier = Modifier.testTag("lists-done")) { Text(stringResource(R.string.lists_done)) }
            TextButton(onClick = model::update, enabled = model.canUpdate, modifier = Modifier.testTag("lists-update")) {
                Text(stringResource(R.string.lists_update))
            }
        }
    }
}

/** The field for an address, "Add", and why an address was not taken. */
@Composable
private fun Adding(model: GuardListsModel) {
    val label = stringResource(R.string.lists_address)
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.Space.xs)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
            Box(
                modifier =
                    Modifier
                        .weight(1f)
                        .heightIn(min = Tokens.Size.minimumHit)
                        .clip(RoundedCornerShape(Tokens.Radius.field))
                        .background(Tokens.Palette.fieldFill.current)
                        .padding(horizontal = Tokens.Space.s),
                contentAlignment = Alignment.CenterStart,
            ) {
                // What the field is for, while it is empty: the label is its name for a
                // screen reader all the while.
                if (model.address.isEmpty()) {
                    Text(text = label, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                BasicTextField(
                    value = model.address,
                    onValueChange = { model.address = it },
                    singleLine = true,
                    textStyle = MaterialTheme.typography.bodyLarge.copy(color = MaterialTheme.colorScheme.onSurface),
                    cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                    keyboardOptions =
                        KeyboardOptions(
                            capitalization = KeyboardCapitalization.None,
                            autoCorrectEnabled = false,
                            keyboardType = KeyboardType.Uri,
                            imeAction = ImeAction.Done,
                        ),
                    keyboardActions = KeyboardActions(onDone = { model.add() }),
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .testTag("lists-address")
                            .semantics { contentDescription = label },
                )
            }
            // The one that does something stands out by its weight.
            TextButton(onClick = model::add, enabled = model.canAdd, modifier = Modifier.testTag("lists-add")) {
                Text(stringResource(R.string.lists_add), fontWeight = FontWeight.SemiBold)
            }
        }
        model.refusal?.let { code ->
            val context = LocalContext.current
            Text(
                text = spaceRefusalWords(context.resources, context.packageName, code, R.string.error_guard_list_not_added),
                modifier = Modifier.testTag("lists-refusal"),
            )
        }
    }
}

/**
 * One list: its name and its switch on a line; and under them its address, whole, what the core
 * says of it, and "Remove".
 */
@Composable
private fun ListRow(list: GuardList, model: GuardListsModel, times: DateTimeFormatter) {
    val use = stringResource(R.string.lists_on, list.name)
    val removeNamed = stringResource(R.string.lists_remove_named, list.name)
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.Space.xs)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Tokens.Space.m)) {
            Text(text = list.name, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f).testTag("list-name"))
            Switch(
                checked = list.on,
                onCheckedChange = { model.turn(list.id, it) },
                modifier = Modifier.testTag("list-on").semantics { contentDescription = use },
            )
        }
        Text(text = list.address, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.testTag("list-address"))
        Column {
            for (line in listLines(list)) {
                Said(line, times)
            }
        }
        TextButton(
            onClick = { model.remove(list.id) },
            modifier = Modifier.testTag("list-remove").semantics { contentDescription = removeNamed },
        ) {
            Text(stringResource(R.string.lists_remove))
        }
    }
}

/** One thing the page says of a list (the model's to say what, and in what order), in words. */
@Composable
private fun Said(line: ListLine, times: DateTimeFormatter) {
    val style = MaterialTheme.typography.bodyMedium
    when (line) {
        ListLine.Fetching -> Text(text = stringResource(R.string.lists_fetching), style = style, modifier = Modifier.testTag("list-fetching"))
        is ListLine.Failed -> {
            val context = LocalContext.current
            Text(
                text = spaceRefusalWords(context.resources, context.packageName, line.code, R.string.error_guard_list_failed),
                style = style,
                modifier = Modifier.testTag("list-error"),
            )
        }
        is ListLine.InForce -> Text(text = stringResource(R.string.rules_in_force, line.count), style = style, modifier = Modifier.testTag("list-in-force"))
        is ListLine.Unused -> Text(text = stringResource(R.string.rules_unused, line.count), style = style, modifier = Modifier.testTag("list-unused"))
        is ListLine.Fetched ->
            Text(
                text = stringResource(R.string.lists_fetched, times.format(Instant.ofEpochMilli(line.at))),
                style = style,
                modifier = Modifier.testTag("list-fetched"),
            )
        ListLine.Never -> Text(text = stringResource(R.string.lists_never), style = style, modifier = Modifier.testTag("list-never"))
    }
}
