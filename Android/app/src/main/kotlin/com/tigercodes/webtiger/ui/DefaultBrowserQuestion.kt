// The first run's question of the default browser (109 §3.3): over the window, after the question
// of where searches go, while the core says to ask. Make Default has the system ask the person
// its own way; Not Now, or the system's Back, leaves the system's browser as it is, and the
// question is not asked again.
package com.tigercodes.webtiger.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.design.Tokens

/** `onMake` is Make Default; `onNotNow` is Not Now, and the system's Back is too (109 D3). */
@Composable
internal fun DefaultBrowserQuestion(onMake: () -> Unit, onNotNow: () -> Unit, modifier: Modifier = Modifier) {
    BackHandler(onBack = onNotNow)
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(rememberScrollState())
                .padding(Tokens.Space.l)
                .testTag("default-browser-question"),
        verticalArrangement = Arrangement.spacedBy(Tokens.Space.s),
    ) {
        Text(
            text = stringResource(R.string.default_browser_question_title),
            style = MaterialTheme.typography.headlineSmall,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.semantics { heading() },
        )
        Text(text = stringResource(R.string.default_browser_question_detail), color = MaterialTheme.colorScheme.onSurfaceVariant)
        Row(modifier = Modifier.padding(top = Tokens.Space.m), horizontalArrangement = Arrangement.spacedBy(Tokens.Space.s)) {
            Button(onClick = onMake, modifier = Modifier.testTag("default-browser-make")) {
                Text(stringResource(R.string.default_browser_make))
            }
            TextButton(onClick = onNotNow, modifier = Modifier.testTag("default-browser-not-now")) {
                Text(stringResource(R.string.default_browser_not_now))
            }
        }
    }
}
