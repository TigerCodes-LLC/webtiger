// Guard's mark and panel (078) in the design catalogue: what a core would say of Guard for a
// page, with no core behind it.
package com.tigercodes.webtiger.ui

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import com.tigercodes.webtiger.R
import com.tigercodes.webtiger.core.v1.GuardLevel
import com.tigercodes.webtiger.core.v1.GuardSwitch
import com.tigercodes.webtiger.core.v1.GuardView

/** One state of Guard's panel. */
internal enum class CatalogueGuard(@StringRes val title: Int) {
    /** Nothing turned: on, by everywhere's switch; with what Guard refused for the page, where the core says that is known (083). */
    ON(R.string.catalogue_state_guard_panel_on),

    /** Turned off for the site: the way back to the Space's setting is offered. */
    OFF_SITE(R.string.catalogue_state_guard_panel_off_site),

    /** Off in a Space with a name, and every switch shown. */
    MORE(R.string.catalogue_state_guard_panel_more),

    /** A private window, which has no Space: turned on for the site where it is off everywhere, and every switch shown. */
    PRIVATE(R.string.catalogue_state_guard_panel_private),
    ;

    /** The Space's switch and everywhere's are shown in this state. */
    val showsMore: Boolean get() = this == MORE || this == PRIVATE

    /**
     * How many requests a core says Guard refused for the page (083), wherever Guard is on: a
     * count with nothing turned, and nought in the private window. A panel that says Guard is
     * on has a count but for the moment before the core's first answer.
     */
    val refused: Int? get() = if (this == ON) 12 else 0

    /** What the panel is drawn from. The sites are the documentation's own; one has a name longer than the panel is wide. */
    val panel: GuardPanel
        get() =
            when (this) {
                ON -> panel(isOn = true, saidBy = GuardLevel.GUARD_LEVEL_EVERYWHERE)
                OFF_SITE -> panel(isOn = false, saidBy = GuardLevel.GUARD_LEVEL_SITE, siteSays = GuardSwitch.GUARD_SWITCH_OFF)
                MORE ->
                    panel(
                        site = "a-site-whose-name-is-longer-than-the-panel-is-wide-and-then-goes-on.example.org",
                        isOn = false,
                        saidBy = GuardLevel.GUARD_LEVEL_SPACE,
                        spaceSays = GuardSwitch.GUARD_SWITCH_OFF,
                        spaceName = "Work",
                    )
                PRIVATE ->
                    panel(isOn = true, saidBy = GuardLevel.GUARD_LEVEL_SITE, siteSays = GuardSwitch.GUARD_SWITCH_ON, everywhereOn = false, hasSpace = false)
            }

    companion object {
        private fun panel(
            site: String = "example.com",
            isOn: Boolean,
            saidBy: GuardLevel,
            siteSays: GuardSwitch = GuardSwitch.GUARD_SWITCH_UNSPECIFIED,
            spaceSays: GuardSwitch = GuardSwitch.GUARD_SWITCH_UNSPECIFIED,
            everywhereOn: Boolean = true,
            hasSpace: Boolean = true,
            spaceName: String = "",
        ) = GuardPanel(site, isOn, saidBy, siteSays, spaceSays, everywhereOn, hasSpace, spaceName)

        /** What a core says of Guard for a page of `site` with nothing turned: on, by everywhere's switch. */
        fun on(site: String): GuardView = GuardView(on = true, said_by = GuardLevel.GUARD_LEVEL_EVERYWHERE, everywhere_on = true, site_name = site)

        /** And where the person turned Guard off for the site. */
        fun offForSite(site: String): GuardView = on(site).copy(on = false, said_by = GuardLevel.GUARD_LEVEL_SITE, site = GuardSwitch.GUARD_SWITCH_OFF)
    }
}

/** Guard's panel in one state. */
@Composable
internal fun CatalogueGuardPage(state: CatalogueGuard, modifier: Modifier = Modifier) {
    GuardPage(state.panel, GuardWays(), onDone = {}, modifier = modifier, startsWithMore = state.showsMore, refused = state.refused)
}
