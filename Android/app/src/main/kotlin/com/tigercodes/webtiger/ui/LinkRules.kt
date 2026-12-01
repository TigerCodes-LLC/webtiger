// The page of link rules (087 §3.6): the rules as the core has them, each said as a sentence,
// with "Remove"; and a rule to add: what to look for, how, and which Space. What a rule may
// look for, whether it is there already and which address it means are the core's to say: the
// shell asks, and shows what it is told.
package com.tigercodes.webtiger.ui

import androidx.activity.compose.BackHandler
import androidx.annotation.StringRes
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
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.CoreError
import com.tigercodes.webtiger.core.v1.AddLinkRule
import com.tigercodes.webtiger.core.v1.LinkRule
import com.tigercodes.webtiger.core.v1.LinkRuleHow
import com.tigercodes.webtiger.core.v1.QueryLinkRules
import com.tigercodes.webtiger.core.v1.QuerySpaces
import com.tigercodes.webtiger.core.v1.RemoveLinkRule
import com.tigercodes.webtiger.core.v1.Request
import com.tigercodes.webtiger.core.v1.SpaceSummary
import com.tigercodes.webtiger.design.Tokens
import kotlinx.coroutines.launch

/**
 * One rule as the page says it: which rule, the words of its sentence, what it looks for, and
 * the name of its Space as the core has it (none for the Space the app made, until a person
 * names it: the shell has a word for that).
 */
internal data class LinkRuleRow(val id: Long, @param:StringRes val words: Int, val pattern: String, val space: String)

/**
 * A person's link rules, for the page they are on. Used on the main thread, as the window's
 * model is. `shown` is the Space the window shows: the one a new rule names until another is
 * chosen.
 *
 * One made with `picture` is a picture of the page (004): what a core said, what is in the
 * field, and why a rule was refused, with nothing asked of anybody.
 */
class LinkRulesModel(private val session: BrowserSession, shown: Long, picture: Picture? = null) {
    /** What a picture of the page shows: the rules, the Spaces, the field's text, and a refusal's code. */
    class Picture(val rules: List<LinkRule>, val spaces: List<SpaceSummary>, val pattern: String = "", val refusal: String? = null)

    /** The rules as the core has them, in the order they are tried. */
    var rules by mutableStateOf(picture?.rules.orEmpty())
        private set

    /** The Spaces there are, in their order: what a rule can name. */
    var spaces by mutableStateOf(picture?.spaces.orEmpty())
        private set

    /** What is in the field: what a new rule is to look for, the person's to type. */
    var pattern by mutableStateOf(picture?.pattern.orEmpty())

    /** How a new rule is to look. */
    var how by mutableStateOf(LinkRuleHow.LINK_RULE_HOW_CONTAINS)

    /** The Space a new rule is to name. */
    var space by mutableStateOf(picture?.spaces?.firstOrNull()?.space_id ?: shown)

    /**
     * The core has said what the rules and the Spaces are. Until then nothing is said of them:
     * a page that is empty because nobody has answered does not say "no rules".
     */
    var loaded by mutableStateOf(picture != null)
        private set

    /** Why the core would not take the rule, by its code; null when it did, or when nothing has been sent. */
    var refusal by mutableStateOf(picture?.refusal)
        private set

    /** A rule is on its way to the core. */
    var isAdding by mutableStateOf(false)
        private set

    /** Counts what was asked: an answer to anything but the last question is out of date. */
    private var asked = 0

    /**
     * There is something in the field to send, a Space to name, and nothing on its way. Whether
     * the text will do is the core's to say. (Until the core has said what the Spaces are there
     * is none to name.)
     */
    val canAdd: Boolean get() = !isAdding && pattern.isNotEmpty() && spaces.any { it.space_id == space }

    /** The core has said there are no rules. Until it has answered, the page says nothing of rules: not that there are none. */
    val saysNone: Boolean get() = loaded && rules.isEmpty()

    /**
     * The rules as the page says them, in the order they are tried. A rule whose Space the page
     * has not been told of says nothing until it has.
     */
    internal val rows: List<LinkRuleRow>
        get() =
            rules.mapNotNull { rule ->
                spaces.firstOrNull { it.space_id == rule.space_id }?.let { space ->
                    val words = if (rule.how == LinkRuleHow.LINK_RULE_HOW_IS) R.string.links_rule_is else R.string.links_rule_contains
                    LinkRuleRow(rule.id, words, rule.pattern, space.name)
                }
            }

    /** Asks the core what the Spaces and the rules are. */
    fun reload() {
        asked += 1
        val question = asked
        session.scope.launch {
            val (listed, said) =
                try {
                    val page = session.core.request(Request(query_spaces = QuerySpaces())).spaces_page
                    val rules = session.core.request(Request(query_link_rules = QueryLinkRules())).link_rules
                    if (page == null || rules == null) return@launch
                    page.spaces to rules.rules
                } catch (_: CoreError) {
                    return@launch
                }
            if (question != asked) return@launch
            spaces = listed
            rules = said
            // The Space a new rule names is one there is: the one the window shows, or, where
            // the page was told of none such, the first.
            if (listed.none { it.space_id == space }) space = listed.firstOrNull()?.space_id ?: 0
            loaded = true
        }
    }

    /** The page is gone: nothing that is answered from now is shown. */
    fun stop() {
        asked += 1
    }

    /**
     * Sends the rule the field and the two choices describe, the text as it was typed. Taken,
     * the field is emptied and the core is asked what the rules are. Refused, nothing has
     * changed, and what was typed stays in the field.
     */
    fun add() {
        if (!canAdd) return
        val sent = pattern
        isAdding = true
        refusal = null
        session.scope.launch {
            val refused =
                try {
                    val answer = session.core.request(Request(add_link_rule = AddLinkRule(pattern = sent, how = how, space_id = space)))
                    if (answer.link_rule_added != null) null else "link_rule.not_added"
                } catch (no: CoreError.Refused) {
                    no.code
                } catch (_: CoreError) {
                    "link_rule.not_added"
                }
            isAdding = false
            refusal = refused
            if (refused == null) {
                // (Unless something else has been typed since.)
                if (pattern == sent) pattern = ""
                reload()
            }
        }
    }

    /** Takes a rule away: gone at once, and then as the core says. */
    fun remove(id: Long) {
        rules = rules.filterNot { it.id == id }
        asked += 1
        val question = asked
        session.scope.launch {
            try {
                session.core.request(Request(remove_link_rule = RemoveLinkRule(id = id)))
            } catch (_: CoreError) {
                // The rules are asked for all the same: the page shows what the core says.
            }
            // Unless something more was asked meanwhile, or the page has gone.
            if (question == asked) reload()
        }
    }
}

/**
 * The page with a model of its own: what the core says the rules and the Spaces are is asked
 * when it opens.
 */
@Composable
internal fun LinkRulesPage(session: BrowserSession, shown: Long, onDone: () -> Unit, modifier: Modifier = Modifier) {
    val model = remember(session) { LinkRulesModel(session, shown) }
    LaunchedEffect(model) { model.reload() }
    DisposableEffect(model) { onDispose { model.stop() } }
    LinkRulesView(model, onDone, modifier)
}

/** The page: what a rule is for, a rule to add, the rules, and "Done". The system's Back is its "Done". */
@Composable
internal fun LinkRulesView(model: LinkRulesModel, onDone: () -> Unit, modifier: Modifier = Modifier) {
    BackHandler(onBack = onDone)
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(rememberScrollState())
                .padding(Tokens.Space.l)
                .testTag("links-page"),
        verticalArrangement = Arrangement.spacedBy(Tokens.Space.m),
    ) {
        Text(
            text = stringResource(R.string.links_title),
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.semantics { heading() },
        )
        Text(text = stringResource(R.string.links_about))
        Adding(model)
        // Nothing is said until the core has answered: not that there are no rules.
        if (model.saysNone) {
            Text(text = stringResource(R.string.links_none), modifier = Modifier.testTag("links-none"))
        } else {
            val rows = model.rows
            if (rows.isNotEmpty()) {
                for (row in rows) {
                    HorizontalDivider(color = Tokens.Palette.hairline.current)
                    Rule(row, model)
                }
                HorizontalDivider(color = Tokens.Palette.hairline.current)
            }
        }
        TextButton(onClick = onDone, modifier = Modifier.testTag("links-done")) { Text(stringResource(R.string.links_done)) }
    }
}

/** A rule to add: the field, how it is to look, the Space, "Add Rule", and why a rule was not taken. */
@Composable
private fun Adding(model: LinkRulesModel) {
    val label = stringResource(R.string.links_pattern)
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.Space.xs)) {
        Box(
            modifier =
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = Tokens.Size.minimumHit)
                    .clip(RoundedCornerShape(Tokens.Radius.field))
                    .background(Tokens.Palette.fieldFill.current)
                    .padding(horizontal = Tokens.Space.s),
            contentAlignment = Alignment.CenterStart,
        ) {
            // What the field is for, while it is empty: the label is its name for a screen
            // reader all the while.
            if (model.pattern.isEmpty()) {
                Text(text = label, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            // What a rule looks for is not prose: nothing in it is corrected or begun with a capital.
            BasicTextField(
                value = model.pattern,
                onValueChange = { model.pattern = it },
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
                        .testTag("links-pattern")
                        .semantics { contentDescription = label },
            )
        }
        Heading(R.string.links_how)
        Choice(stringResource(R.string.links_how_contains), model.how == LinkRuleHow.LINK_RULE_HOW_CONTAINS, "links-how-contains") {
            model.how = LinkRuleHow.LINK_RULE_HOW_CONTAINS
        }
        Choice(stringResource(R.string.links_how_is), model.how == LinkRuleHow.LINK_RULE_HOW_IS, "links-how-is") {
            model.how = LinkRuleHow.LINK_RULE_HOW_IS
        }
        Heading(R.string.links_space)
        for (space in model.spaces) {
            Choice(spaceName(space.name), model.space == space.space_id, "links-space-${space.space_id}") { model.space = space.space_id }
        }
        // The one that does something stands out by its weight.
        TextButton(onClick = model::add, enabled = model.canAdd, modifier = Modifier.testTag("links-add")) {
            Text(stringResource(R.string.links_add), fontWeight = FontWeight.SemiBold)
        }
        model.refusal?.let { code ->
            val context = LocalContext.current
            Text(
                text = spaceRefusalWords(context.resources, context.packageName, code, R.string.error_link_rule_not_added),
                modifier = Modifier.testTag("links-refusal"),
            )
        }
    }
}

/** The words over a choice. */
@Composable
private fun Heading(@StringRes words: Int) {
    Text(text = stringResource(words), style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
}

/** One of the things to choose among, a row to press, as a Space's time is chosen (049): the one chosen is marked, and said to be selected. */
@Composable
private fun Choice(words: String, chosen: Boolean, tag: String, onChoose: () -> Unit) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .selectable(selected = chosen, role = Role.RadioButton, onClick = onChoose)
                .heightIn(min = LocalMinimumInteractiveComponentSize.current)
                .testTag(tag),
        horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RadioButton(selected = chosen, onClick = null)
        Text(text = words, style = MaterialTheme.typography.bodyLarge)
    }
}

/** One rule: its sentence, on as many lines as it takes, and "Remove". */
@Composable
private fun Rule(row: LinkRuleRow, model: LinkRulesModel) {
    val removeNamed = stringResource(R.string.links_remove_named, row.pattern)
    Column(verticalArrangement = Arrangement.spacedBy(Tokens.Space.xs)) {
        Text(text = stringResource(row.words, row.pattern, spaceName(row.space)), modifier = Modifier.testTag("link-rule"))
        TextButton(
            onClick = { model.remove(row.id) },
            modifier = Modifier.testTag("link-remove").semantics { contentDescription = removeNamed },
        ) {
            Text(stringResource(R.string.links_remove))
        }
    }
}
