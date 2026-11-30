// The page of your rules (079), drawn: a person's own rules for Guard as one text, to read and
// to change; "Save", which puts the whole text in the old one's place; and what the core says
// of the rules that are saved. Nothing is decided here.
//
// The field is told to correct and capitalise nothing: a rule is not prose.
package com.tigercodes.webtiger.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.design.Tokens

/** The page with a model of its own: what the core says the rules are is asked when it opens. */
@Composable
internal fun GuardRulesPage(session: BrowserSession, onDone: () -> Unit, modifier: Modifier = Modifier) {
    val model = remember(session) { GuardRulesModel(session) }
    LaunchedEffect(model) { model.reload() }
    GuardRulesView(model, onDone, modifier)
}

/** The page: what a rule is, the rules, what the core says of them, and the buttons. The system's Back is its "Done". */
@Composable
internal fun GuardRulesView(model: GuardRulesModel, onDone: () -> Unit, modifier: Modifier = Modifier) {
    BackHandler(onBack = onDone)
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(rememberScrollState())
                .padding(Tokens.Space.l)
                .testTag("rules-page"),
        verticalArrangement = Arrangement.spacedBy(Tokens.Space.m),
    ) {
        Text(
            text = stringResource(R.string.rules_title),
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.semantics { heading() },
        )
        Column(verticalArrangement = Arrangement.spacedBy(Tokens.Space.xs)) {
            Text(text = stringResource(R.string.rules_about))
            Text(text = stringResource(R.string.rules_example), style = MaterialTheme.typography.bodyMedium)
            Text(text = stringResource(R.string.rules_example_hides), style = MaterialTheme.typography.bodyMedium)
        }
        RulesField(model)
        Said(model)
        Row(horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
            TextButton(onClick = onDone, modifier = Modifier.testTag("rules-done")) {
                Text(stringResource(if (model.hasChanges) R.string.rules_cancel else R.string.rules_done))
            }
            // The one that does something stands out by its weight.
            TextButton(onClick = model::save, enabled = model.canSave, modifier = Modifier.testTag("rules-save")) {
                Text(stringResource(R.string.rules_save), fontWeight = FontWeight.SemiBold)
            }
        }
        Text(text = stringResource(R.string.rules_saves), style = MaterialTheme.typography.bodyMedium)
    }
}

/**
 * The field that holds the rules: many lines, in letters of one width, which scroll within it.
 * The keyboard is asked to correct and capitalise nothing.
 */
@Composable
private fun RulesField(model: GuardRulesModel) {
    val label = stringResource(R.string.rules_field)
    Box(
        modifier =
            Modifier
                .fillMaxWidth()
                .height(240.dp)
                .clip(RoundedCornerShape(Tokens.Radius.field))
                .background(Tokens.Palette.fieldFill.current),
    ) {
        BasicTextField(
            value = model.text,
            onValueChange = { model.text = it },
            textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurface),
            cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false, keyboardType = KeyboardType.Text),
            modifier =
                Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = Tokens.Space.s, vertical = Tokens.Space.s)
                    .testTag("rules-text")
                    .semantics { contentDescription = label },
        )
    }
}

/** What the core says of the rules that are saved, and why a text was not. */
@Composable
private fun Said(model: GuardRulesModel) {
    if (model.saysCounts) {
        Column {
            Text(text = stringResource(R.string.rules_in_force, model.inForce), modifier = Modifier.testTag("rules-in-force"))
            if (model.unused > 0) Text(text = stringResource(R.string.rules_unused, model.unused), modifier = Modifier.testTag("rules-unused"))
        }
    }
    model.refusal?.let { code ->
        val context = LocalContext.current
        Text(
            text = spaceRefusalWords(context.resources, context.packageName, code, R.string.error_guard_rules_failed),
            modifier = Modifier.testTag("rules-refusal"),
        )
    }
}
