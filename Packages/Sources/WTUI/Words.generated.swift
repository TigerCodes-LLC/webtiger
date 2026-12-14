// Generated from Localization/strings.json by Core/tools/strings-gen (Tools/strings/generate.sh). Do not edit.

/// Every string of the catalogue, by name (040): `Text(Words.tabsNew)`. A string that is
/// deleted or renamed in the catalogue stops the build at every place that asked for it.
enum Words {
    /// Not secure
    ///
    /// Accessibility label of the warning shown for an http page.
    static let addressInsecure = Word(key: "address.insecure")

    /// Address and search
    ///
    /// Accessibility label of the address field.
    static let addressLabel = Word(key: "address.label")

    /// Search or enter address
    ///
    /// Placeholder in the address field.
    static let addressPlaceholder = Word(key: "address.placeholder")

    /// Secure connection
    ///
    /// Accessibility label of the padlock shown for an https page.
    static let addressSecure = Word(key: "address.secure")

    /// WebTiger
    ///
    /// The app's name. Not translated.
    static let appName = Word(key: "app.name")

    /// Forget All…
    ///
    /// Button in the Archive that asks whether to forget every tab in it.
    static let archiveClear = Word(key: "archive.clear")

    /// Cancel
    ///
    /// Choice: leave the Archive as it is.
    static let archiveClearCancel = Word(key: "archive.clear.cancel")

    /// Tabs that are forgotten can’t be brought back.
    ///
    /// Under the question of whether to forget every tab in the Archive.
    static let archiveClearDetail = Word(key: "archive.clear.detail")

    /// Forget All
    ///
    /// Choice: forget every tab in the Archive.
    static let archiveClearEverything = Word(key: "archive.clear.everything")

    /// Forget every tab in this Archive?
    ///
    /// Question asked by the Forget All button of the Archive.
    static let archiveClearTitle = Word(key: "archive.clear.title")

    /// Done
    ///
    /// Button that closes the Archive.
    static let archiveDone = Word(key: "archive.done")

    /// Tabs that are tidied away will be listed here.
    ///
    /// Shown in the Archive when it lists nothing.
    static let archiveEmpty = Word(key: "archive.empty")

    /// Nothing is tidied until you say so. To have this Space’s tabs tidied by themselves, edit the Space and choose after how long.
    ///
    /// Under the words of an Archive that lists nothing: how a Space comes to be tidied.
    static let archiveEmptyDetail = Word(key: "archive.empty.detail")

    /// Forget This Tab
    ///
    /// Accessibility label of the button beside a tab in the Archive that removes it for good.
    static let archiveForget = Word(key: "archive.forget")

    /// Show Older Tabs
    ///
    /// Button at the end of the Archive that shows the next, older page of tidied tabs.
    static let archiveOlder = Word(key: "archive.older")

    /// Tidied %@
    ///
    /// Under a tab in the Archive: when it was tidied away. %@ is a date and a time, such as '1 Jan 2026 at 12:00'.
    static let archiveTidied = Word(key: "archive.tidied")

    /// Archive
    ///
    /// Title of the list of tabs that were tidied away, and the name of its part of the switch beside History, Downloads and Permissions.
    static let archiveTitle = Word(key: "archive.title")

    /// Asleep: %d
    ///
    /// Under the list of tabs that are awake: how many tabs are asleep. %d is the number.
    static let awakeAsleep = Word(key: "awake.asleep")

    /// Done
    ///
    /// Button that closes the list of tabs that are awake.
    static let awakeDone = Word(key: "awake.done")

    /// No tab is awake.
    ///
    /// Shown in the list of tabs that are awake when it lists nothing: every tab is asleep, or has no page.
    static let awakeEmpty = Word(key: "awake.empty")

    /// Awake in private windows: %d
    ///
    /// Under the list of tabs that are awake, in an ordinary window: how many tabs are awake in private windows. They are counted and not named. %d is the number.
    static let awakePrivate = Word(key: "awake.private")

    /// Sleep All Others
    ///
    /// Button in the list of tabs that are awake: puts to sleep every tab that is not on screen and is not doing something that would be lost. 'Others' are all but the tabs on screen.
    static let awakeSleepOthers = Word(key: "awake.sleep_others")

    /// Awake
    ///
    /// Title of the list of tabs that are awake (that have a page loaded, and so are using memory), and the name of its part of the switch beside History, Downloads, Permissions and the Archive. A tab that is not awake is asleep: it keeps its place, and its page is loaded again when it is gone to.
    static let awakeTitle = Word(key: "awake.title")

    /// Using the camera or microphone
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake. Also said of a tab in the row of tabs, to a screen reader, with the tab's name: the tab has a small recording mark after its name.
    static let awakeWhyCapture = Word(key: "awake.why.capture")

    /// Downloading
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake: a download its page started is still coming.
    static let awakeWhyDownload = Word(key: "awake.why.download")

    /// On screen
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake: it is the tab a window is showing.
    static let awakeWhyInSight = Word(key: "awake.why.in_sight")

    /// Loading
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake: its page is still on its way.
    static let awakeWhyLoading = Word(key: "awake.why.loading")

    /// In picture in picture
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake: a video of its page is in picture in picture, the system's small window over everything. Also said of a tab in the row of tabs, to a screen reader, with the tab's name: the tab has a small mark of a picture in a picture after its name.
    static let awakeWhyPicture = Word(key: "awake.why.picture")

    /// Asking you something
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake: its page asked a question that has not been answered, such as whether it may use the camera.
    static let awakeWhyQuestion = Word(key: "awake.why.question")

    /// Playing sound
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake: its page is playing something that can be heard. Also said of a tab in the row of tabs, to a screen reader, with the tab's name: the tab has a small speaker after its name.
    static let awakeWhySound = Word(key: "awake.why.sound")

    /// Has text you typed
    ///
    /// Why a tab is awake, under its name in the list of tabs that are awake: something was typed into its page, which would be lost if it slept.
    static let awakeWhyTyped = Word(key: "awake.why.typed")

    /// Will sleep by itself
    ///
    /// Under a tab's name in the list of tabs that are awake, when nothing keeps it awake: it is put to sleep when it has been out of sight for half an hour.
    static let awakeWhyWaiting = Word(key: "awake.why.waiting")

    /// Colours
    ///
    /// Design catalogue: heading of the colour tokens.
    static let catalogueColours = Word(key: "catalogue.colours")

    /// Radius
    ///
    /// Design catalogue: heading of the corner-radius tokens.
    static let catalogueRadius = Word(key: "catalogue.radius")

    /// Size
    ///
    /// Design catalogue: heading of the size tokens.
    static let catalogueSize = Word(key: "catalogue.size")

    /// Space
    ///
    /// Design catalogue: heading of the spacing tokens.
    static let catalogueSpace = Word(key: "catalogue.space")

    /// The core would not start
    ///
    /// Design catalogue: heading of what is shown instead of a window when the core refuses to start.
    static let catalogueStartFailed = Word(key: "catalogue.start_failed")

    /// The Archive, nothing tidied
    ///
    /// Design catalogue: the Library with the Archive shown, before anything has been tidied.
    static let catalogueStateArchiveEmpty = Word(key: "catalogue.state.archive_empty")

    /// The Archive
    ///
    /// Design catalogue: the Library with the Archive shown, with tidied tabs in it.
    static let catalogueStateArchiveList = Word(key: "catalogue.state.archive_list")

    /// What is awake, nothing
    ///
    /// Design catalogue: the Library with the list of tabs that are awake shown, when no tab is awake.
    static let catalogueStateAwakeEmpty = Word(key: "catalogue.state.awake_empty")

    /// What is awake
    ///
    /// Design catalogue: the Library with the list of tabs that are awake shown, with tabs in it.
    static let catalogueStateAwakeList = Word(key: "catalogue.state.awake_list")

    /// The first run asks to be the default browser
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateDefaultBrowserQuestion = Word(key: "catalogue.state.default_browser_question")

    /// Tabs playing sound and using the camera
    ///
    /// Design catalogue: a state of the window, in which some tabs have a mark after their names for what their pages are doing.
    static let catalogueStateDoing = Word(key: "catalogue.state.doing")

    /// Downloads: none
    ///
    /// Design catalogue: a state of the Downloads list.
    static let catalogueStateDownloadsEmpty = Word(key: "catalogue.state.downloads_empty")

    /// Downloads: coming, finished and failed
    ///
    /// Design catalogue: a state of the Downloads list.
    static let catalogueStateDownloadsList = Word(key: "catalogue.state.downloads_list")

    /// An empty tab
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateEmpty = Word(key: "catalogue.state.empty")

    /// A page that failed
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateFailed = Word(key: "catalogue.state.failed")

    /// A certificate that isn’t trusted
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateFailedCertificate = Word(key: "catalogue.state.failed_certificate")

    /// The warning before going on past a certificate
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateFailedCertificateWarning = Word(key: "catalogue.state.failed_certificate_warning")

    /// A site with no secure connection
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateFailedInTheClear = Word(key: "catalogue.state.failed_in_the_clear")

    /// Favourites, as tiles
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateFavourites = Word(key: "catalogue.state.favourites")

    /// Find on the page, with a count
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateFind = Word(key: "catalogue.state.find")

    /// Find on the page, not found
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateFindNone = Word(key: "catalogue.state.find_none")

    /// A page full screen
    ///
    /// Design catalogue: the notice a Mac and Android show at the top of the screen as a page goes full screen, drawn by itself.
    static let catalogueStateFullScreenNotice = Word(key: "catalogue.state.full_screen_notice")

    /// Editing a Group, refused
    ///
    /// Design catalogue: a state of the page of a Group.
    static let catalogueStateGroupEdit = Word(key: "catalogue.state.group_edit")

    /// Making a Group
    ///
    /// Design catalogue: a state of the page of a Group.
    static let catalogueStateGroupNew = Word(key: "catalogue.state.group_new")

    /// Groups, open and shut
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateGroups = Word(key: "catalogue.state.groups")

    /// Guard off for the page
    ///
    /// Design catalogue: a state of the browser window.
    static let catalogueStateGuardOff = Word(key: "catalogue.state.guard_off")

    /// Guard’s panel, off in the Space, with every switch
    ///
    /// Design catalogue: a state of Guard's panel.
    static let catalogueStateGuardPanelMore = Word(key: "catalogue.state.guard_panel_more")

    /// Guard’s panel, off for the site
    ///
    /// Design catalogue: a state of Guard's panel.
    static let catalogueStateGuardPanelOffSite = Word(key: "catalogue.state.guard_panel_off_site")

    /// Guard’s panel, on
    ///
    /// Design catalogue: a state of Guard's panel.
    static let catalogueStateGuardPanelOn = Word(key: "catalogue.state.guard_panel_on")

    /// Guard’s panel in a private window
    ///
    /// Design catalogue: a state of Guard's panel.
    static let catalogueStateGuardPanelPrivate = Word(key: "catalogue.state.guard_panel_private")

    /// Back and forward offered
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateHistory = Word(key: "catalogue.state.history")

    /// The History list, nothing visited
    ///
    /// Design catalogue: the History list before anything has been visited.
    static let catalogueStateHistoryEmpty = Word(key: "catalogue.state.history_empty")

    /// The History list
    ///
    /// Design catalogue: the History list with visits in it.
    static let catalogueStateHistoryList = Word(key: "catalogue.state.history_list")

    /// The History list, nothing found
    ///
    /// Design catalogue: the History list when the words typed find nothing.
    static let catalogueStateHistoryNoneFound = Word(key: "catalogue.state.history_none_found")

    /// Import, with the Spaces added
    ///
    /// Design catalogue: a state of the import page.
    static let catalogueStateImportAdded = Word(key: "catalogue.state.import_added")

    /// Import, with what a file holds
    ///
    /// Design catalogue: a state of the import page.
    static let catalogueStateImportFound = Word(key: "catalogue.state.import_found")

    /// Import, with a file that was refused
    ///
    /// Design catalogue: a state of the import page.
    static let catalogueStateImportRefused = Word(key: "catalogue.state.import_refused")

    /// A page that is not secure
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateInsecure = Word(key: "catalogue.state.insecure")

    /// A link was pressed and held
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateLinkMenu = Word(key: "catalogue.state.link_menu")

    /// Link rules, with none yet
    ///
    /// Design catalogue: a state of the page of link rules.
    static let catalogueStateLinksNone = Word(key: "catalogue.state.links_none")

    /// Link rules, with a rule that was refused
    ///
    /// Design catalogue: a state of the page of link rules.
    static let catalogueStateLinksRefused = Word(key: "catalogue.state.links_refused")

    /// Link rules, with some
    ///
    /// Design catalogue: a state of the page of link rules.
    static let catalogueStateLinksSome = Word(key: "catalogue.state.links_some")

    /// Filter lists, with none yet
    ///
    /// Design catalogue: a state of the filter lists page.
    static let catalogueStateListsNone = Word(key: "catalogue.state.lists_none")

    /// Filter lists, with an address that was not taken
    ///
    /// Design catalogue: a state of the filter lists page.
    static let catalogueStateListsRefused = Word(key: "catalogue.state.lists_refused")

    /// Filter lists, with some
    ///
    /// Design catalogue: a state of the filter lists page.
    static let catalogueStateListsSome = Word(key: "catalogue.state.lists_some")

    /// A page loading
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateLoading = Word(key: "catalogue.state.loading")

    /// An address too long for its field
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateLong = Word(key: "catalogue.state.long")

    /// Permissions: none
    ///
    /// Design catalogue: a state of the Permissions list.
    static let catalogueStatePermissionsEmpty = Word(key: "catalogue.state.permissions_empty")

    /// Permissions: sites that were allowed
    ///
    /// Design catalogue: a state of the Permissions list.
    static let catalogueStatePermissionsList = Word(key: "catalogue.state.permissions_list")

    /// A picture that is a link was pressed and held
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePictureLinkMenu = Word(key: "catalogue.state.picture_link_menu")

    /// A picture was pressed and held
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePictureMenu = Word(key: "catalogue.state.picture_menu")

    /// A tab playing
    ///
    /// Design catalogue: a state of the window, in which a tab of another Space plays something, and the row at the foot of the sidebar says so.
    static let catalogueStatePlaying = Word(key: "catalogue.state.playing")

    /// A tab paused
    ///
    /// Design catalogue: a state of the window, in which what a tab of another Space played is paused from the window.
    static let catalogueStatePlayingPaused = Word(key: "catalogue.state.playing_paused")

    /// A Preview over a Site
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePreview = Word(key: "catalogue.state.preview")

    /// A Preview, as a phone shows it
    ///
    /// Design catalogue: the sheet in which a phone shows a Preview, the page a link in a Site opened (100).
    static let catalogueStatePreviewSheet = Word(key: "catalogue.state.preview_sheet")

    /// A page asks to use the camera and the microphone
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePrompt = Word(key: "catalogue.state.prompt")

    /// A page says something
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePromptAlert = Word(key: "catalogue.state.prompt_alert")

    /// A page asks yes or no, not for the first time
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePromptConfirm = Word(key: "catalogue.state.prompt_confirm")

    /// A page asks to download a file
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePromptDownload = Word(key: "catalogue.state.prompt_download")

    /// A server asks who is there
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePromptSignIn = Word(key: "catalogue.state.prompt_sign_in")

    /// A server asks again, over a connection that is not private
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePromptSignInAgain = Word(key: "catalogue.state.prompt_sign_in_again")

    /// A page asks for a word
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStatePromptText = Word(key: "catalogue.state.prompt_text")

    /// A Quick window
    ///
    /// Heading in the design catalogue, over the picture of a Quick window: the small window a link from another app opens in, apart from the Spaces, on a Mac (101).
    static let catalogueStateQuickWindow = Word(key: "catalogue.state.quick_window")

    /// Your rules, changed and not saved
    ///
    /// Design catalogue: a state of the rules page.
    static let catalogueStateRulesChanged = Word(key: "catalogue.state.rules_changed")

    /// Your rules, with none yet
    ///
    /// Design catalogue: a state of the rules page.
    static let catalogueStateRulesNone = Word(key: "catalogue.state.rules_none")

    /// Your rules, too long to save
    ///
    /// Design catalogue: a state of the rules page.
    static let catalogueStateRulesRefused = Word(key: "catalogue.state.rules_refused")

    /// Your rules, saved
    ///
    /// Design catalogue: a state of the rules page.
    static let catalogueStateRulesSaved = Word(key: "catalogue.state.rules_saved")

    /// Changing where searches go
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSearchChange = Word(key: "catalogue.state.search_change")

    /// The first run asks where searches go
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSearchQuestion = Word(key: "catalogue.state.search_question")

    /// A secure page
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSecure = Word(key: "catalogue.state.secure")

    /// Tabs at the side
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSidebar = Word(key: "catalogue.state.sidebar")

    /// Sites, awake and asleep
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSites = Word(key: "catalogue.state.sites")

    /// Moving a tab to another Space
    ///
    /// Design catalogue: a state of the page that asks which Space a tab is moved to.
    static let catalogueStateSpaceMove = Word(key: "catalogue.state.space_move")

    /// Moving a tab, with no other Space
    ///
    /// Design catalogue: a state of the page that asks which Space a tab is moved to.
    static let catalogueStateSpaceMoveNone = Word(key: "catalogue.state.space_move_none")

    /// Moving a tab to another Space, refused
    ///
    /// Design catalogue: a state of the page that asks which Space a tab is moved to.
    static let catalogueStateSpaceMoveRefused = Word(key: "catalogue.state.space_move_refused")

    /// The list of Spaces
    ///
    /// Design catalogue: a state of the list of Spaces.
    static let catalogueStateSpaces = Word(key: "catalogue.state.spaces")

    /// Asked for a Space that is gone
    ///
    /// Design catalogue: a state of the list of Spaces, opened by a shortcut of a Space that has been deleted.
    static let catalogueStateSpacesGone = Word(key: "catalogue.state.spaces_gone")

    /// Making a Space
    ///
    /// Design catalogue: a state of the list of Spaces.
    static let catalogueStateSpacesNew = Word(key: "catalogue.state.spaces_new")

    /// Making a Space that shares logins
    ///
    /// Design catalogue: a state of the list of Spaces.
    static let catalogueStateSpacesNewShared = Word(key: "catalogue.state.spaces_new_shared")

    /// A Space the core would not make
    ///
    /// Design catalogue: a state of the list of Spaces.
    static let catalogueStateSpacesRefused = Word(key: "catalogue.state.spaces_refused")

    /// Editing a Space
    ///
    /// Design catalogue: a state of the list of Spaces.
    static let catalogueStateSpacesRename = Word(key: "catalogue.state.spaces_rename")

    /// Two pages side by side
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSplit = Word(key: "catalogue.state.split")

    /// A split just made
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSplitNew = Word(key: "catalogue.state.split_new")

    /// Two pages, the divider moved
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSplitShared = Word(key: "catalogue.state.split_shared")

    /// Three pages side by side
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSplitThree = Word(key: "catalogue.state.split_three")

    /// Places offered as an address is typed
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateSuggestions = Word(key: "catalogue.state.suggestions")

    /// The phone’s switcher
    ///
    /// Design catalogue: the sheet that lists every tab of the row, in a narrow window.
    static let catalogueStateSwitcher = Word(key: "catalogue.state.switcher")

    /// Several tabs
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateTabs = Word(key: "catalogue.state.tabs")

    /// A tab waking, with its page as it was
    ///
    /// Design catalogue: a state of the window, in which a tab that was asleep is loading and a picture of its page as it was stands where the page will be.
    static let catalogueStateWaking = Word(key: "catalogue.state.waking")

    /// The zoom bar, on a page made bigger
    ///
    /// Design catalogue: a state of the window.
    static let catalogueStateZoom = Word(key: "catalogue.state.zoom")

    /// The Window
    ///
    /// Design catalogue: heading of the browser window's states.
    static let catalogueStates = Word(key: "catalogue.states")

    /// Design Catalogue
    ///
    /// Title of the design catalogue: a screen for designers that shows every design token and every state of the window.
    static let catalogueTitle = Word(key: "catalogue.title")

    /// Advanced…
    ///
    /// Button on the page shown when a site's certificate isn't trusted, under 'Try Again': shows the warning, and under it the way to go on to the site all the same.
    static let certificateAdvanced = Word(key: "certificate.advanced")

    /// Go On to %@ (Not Safe)
    ///
    /// Button under the warning: loads the site although its certificate isn't trusted. %@ is the site's host name. The words in brackets say what the button does and must stay.
    static let certificateProceed = Word(key: "certificate.proceed")

    /// WebTiger can’t confirm that this is really %@. Someone could be pretending to be it, and could read or change what you send and receive: passwords, messages, card numbers.
    ///
    /// The warning shown before a person can go on to a site whose certificate isn't trusted. %@ is the site's host name, such as router.example.com.
    static let certificateWarning = Word(key: "certificate.warning")

    /// Go on only if you know why this site’s certificate isn’t trusted, such as a router or a device of your own.
    ///
    /// Second sentence of the warning before going on to a site whose certificate isn't trusted.
    static let certificateWarningOnlyIf = Word(key: "certificate.warning.only_if")

    /// Going on isn’t safe
    ///
    /// Heading of the warning shown before a person can go on to a site whose certificate isn't trusted.
    static let certificateWarningTitle = Word(key: "certificate.warning.title")

    /// Make WebTiger the Default Browser
    ///
    /// Command in the list under the address field as a command is typed, while WebTiger is not the browser links open in: asks the system to make it so, in the system's own way.
    static let defaultBrowserCommand = Word(key: "default_browser.command")

    /// Make Default
    ///
    /// Button of the first run's question of the default browser: asks the system to make WebTiger the browser links open in. The system then asks the person in its own words.
    static let defaultBrowserMake = Word(key: "default_browser.make")

    /// Not Now
    ///
    /// Button of the first run's question of the default browser: leaves the system's browser as it is. The question is not asked again.
    static let defaultBrowserNotNow = Word(key: "default_browser.not_now")

    /// Links you open in other apps will open in WebTiger. Your system asks you first, and you can change it at any time in its settings.
    ///
    /// Under the heading of the first run's question of the default browser.
    static let defaultBrowserQuestionDetail = Word(key: "default_browser.question.detail")

    /// Make WebTiger your default browser?
    ///
    /// Heading of the first run's second question, after the one of where searches go: whether links the person opens in other apps should open in WebTiger.
    static let defaultBrowserQuestionTitle = Word(key: "default_browser.question.title")

    /// Downloading
    ///
    /// Accessibility value of the History and Downloads button while a download is coming.
    static let downloadsActive = Word(key: "downloads.active")

    /// Clear List
    ///
    /// Button in the Downloads list that takes every download off the list. The files stay where they are.
    static let downloadsClear = Word(key: "downloads.clear")

    /// %1$@ of %2$@
    ///
    /// Under a download that is still coming, when its size is known: how much has arrived, and how much there is. Both are sizes with their units, such as “1.2 MB”.
    static let downloadsComing = Word(key: "downloads.coming")

    /// %@ so far
    ///
    /// Under a download that is still coming, when its size is not known: how much has arrived, as a size with its unit.
    static let downloadsComingSoFar = Word(key: "downloads.coming_so_far")

    /// Done
    ///
    /// Button that closes the Downloads list.
    static let downloadsDone = Word(key: "downloads.done")

    /// Files you download will be listed here.
    ///
    /// Shown in the Downloads list when nothing has been downloaded.
    static let downloadsEmpty = Word(key: "downloads.empty")

    /// Remove from List
    ///
    /// Accessibility label of the button beside a download that has ended, which takes it off the list. The file stays.
    static let downloadsForget = Word(key: "downloads.forget")

    /// Show Older Downloads
    ///
    /// Button at the end of the Downloads list that shows the next, older page of downloads.
    static let downloadsOlder = Word(key: "downloads.older")

    /// Open
    ///
    /// What pressing a finished download in the list does, as a screen reader says it: opens the file with whatever the device has for its kind.
    static let downloadsOpen = Word(key: "downloads.open")

    /// The file couldn’t be opened.
    ///
    /// Under a download in the list, after a person pressed it to open its file, when it did not open for a reason this build has no words for.
    static let downloadsOpenFailed = Word(key: "downloads.open_failed")

    /// Stop Download
    ///
    /// Accessibility label of the button beside a download that is still coming, which stops it.
    static let downloadsStop = Word(key: "downloads.stop")

    /// Downloads
    ///
    /// Title of the list of downloads, and the name of its half of the switch beside History.
    static let downloadsTitle = Word(key: "downloads.title")

    /// Redo
    ///
    /// Command in the Mac's Edit menu (Shift-Command-Z): do again what was undone in the field that has the keyboard.
    static let editRedo = Word(key: "edit.redo")

    /// That isn’t a web address.
    ///
    /// Said by the Shortcuts app, Spotlight or Siri when WebTiger's action 'Open Address' was given an address that is not of the web (such as one that writes an email), which WebTiger does not open.
    static let errorAddressNotWeb = Word(key: "error.address.not_web")

    /// Stopped
    ///
    /// Under a download that was stopped.
    static let errorDownloadCancelled = Word(key: "error.download.cancelled")

    /// The file couldn’t be saved.
    ///
    /// Under a download that failed because its file could not be written.
    static let errorDownloadDisk = Word(key: "error.download.disk")

    /// The download failed.
    ///
    /// Under a download that failed for a reason this build has no words for.
    static let errorDownloadFailed = Word(key: "error.download.failed")

    /// WebTiger was closed before it finished.
    ///
    /// Under a download that was still coming when the app ended.
    static let errorDownloadInterrupted = Word(key: "error.download.interrupted")

    /// The file isn’t where it was saved any more.
    ///
    /// Under a download in the list, after a person pressed it to open its file: the file was moved, renamed or removed since it was downloaded.
    static let errorDownloadMissing = Word(key: "error.download.missing")

    /// The connection was lost.
    ///
    /// Under a download that failed because of the network.
    static let errorDownloadNetwork = Word(key: "error.download.network")

    /// Private windows aren’t available on this device yet.
    ///
    /// The engine cannot make a login set that is kept in memory only.
    static let errorEngineNoPrivate = Word(key: "error.engine.no_private")

    /// The web engine on this device can’t keep each Space’s logins separate. Update Android System WebView and try again.
    ///
    /// Android: the System WebView is too old to give each login set a profile of its own.
    static let errorEngineNoProfiles = Word(key: "error.engine.no_profiles")

    /// This page’s engine isn’t available.
    ///
    /// The web engine the tab asked for is not installed.
    static let errorEngineUnavailable = Word(key: "error.engine.unavailable")

    /// The Group couldn’t be changed.
    ///
    /// Said on the page that edits a Group when it could not be changed and no more is known.
    static let errorGroupChangeFailed = Word(key: "error.group.change_failed")

    /// That colour isn’t one a Group can have.
    ///
    /// Said on the page that makes or edits a Group when the app does not know the colour that was chosen.
    static let errorGroupColourUnknown = Word(key: "error.group.colour_unknown")

    /// The Group couldn’t be made.
    ///
    /// Said on the page that makes a Group when it could not be made and no more is known.
    static let errorGroupFailed = Word(key: "error.group.failed")

    /// A Group needs a name.
    ///
    /// Said on the page that makes or edits a Group when the name is empty.
    static let errorGroupNameEmpty = Word(key: "error.group.name_empty")

    /// There are as many Groups as there can be.
    ///
    /// Said on the page that makes a Group when the row has as many as it can.
    static let errorGroupTooMany = Word(key: "error.group.too_many")

    /// That Group isn’t there any more.
    ///
    /// Said on the page that edits a Group when the Group has been removed meanwhile.
    static let errorGroupUnknown = Word(key: "error.group.unknown")

    /// That isn’t a web address.
    ///
    /// Said on the filter lists page when what was typed is no address of the web.
    static let errorGuardListAddress = Word(key: "error.guard.list_address")

    /// That list is already here.
    ///
    /// Said on the filter lists page when a list of that address was added before.
    static let errorGuardListExists = Word(key: "error.guard.list_exists")

    /// The list couldn’t be fetched.
    ///
    /// Under a list on the filter lists page when fetching it failed and no more is known; and when adding one failed so.
    static let errorGuardListFailed = Word(key: "error.guard.list_failed")

    /// The list couldn’t be added.
    ///
    /// Said on the filter lists page when adding a list failed and no more is known.
    static let errorGuardListNotAdded = Word(key: "error.guard.list_not_added")

    /// There’s no list at that address.
    ///
    /// Under a list on the filter lists page when its address answered, and had no such list.
    static let errorGuardListNotFound = Word(key: "error.guard.list_not_found")

    /// A list must come from a secure address (https).
    ///
    /// Said on the filter lists page when the address is not https, and under a list whose address led somewhere that is not.
    static let errorGuardListNotSecure = Word(key: "error.guard.list_not_secure")

    /// What’s at that address isn’t a list.
    ///
    /// Under a list on the filter lists page when what is at its address is not text.
    static let errorGuardListNotText = Word(key: "error.guard.list_not_text")

    /// The list is too long.
    ///
    /// Under a list on the filter lists page when what is at its address is more than a list may be (16 MB).
    static let errorGuardListTooLong = Word(key: "error.guard.list_too_long")

    /// The list couldn’t be reached.
    ///
    /// Under a list on the filter lists page when nobody answered at its address the last time it was fetched. The rules that arrived before are still in force.
    static let errorGuardListUnreachable = Word(key: "error.guard.list_unreachable")

    /// There’s no room for another list.
    ///
    /// Said on the filter lists page when there are already as many lists as there may be (twenty).
    static let errorGuardListsFull = Word(key: "error.guard.lists_full")

    /// The rules couldn’t be saved.
    ///
    /// Said on the rules page when saving failed and no more is known.
    static let errorGuardRulesFailed = Word(key: "error.guard.rules_failed")

    /// These rules are too long to save.
    ///
    /// Said on the rules page when the core refuses the text for its length (more than 256 KB). What was typed stays in the field.
    static let errorGuardRulesTooLong = Word(key: "error.guard.rules_too_long")

    /// There is no room for more Spaces.
    ///
    /// Why a file could not be imported, on the import page: WebTiger has as many Spaces as it may have.
    static let errorImportNoRoom = Word(key: "error.import.no_room")

    /// The Spaces could not be added.
    ///
    /// Why a file could not be imported, on the import page: the file was read, and adding its Spaces failed with no more known.
    static let errorImportNotMade = Word(key: "error.import.not_made")

    /// The file could not be read.
    ///
    /// Why a file could not be imported, on the import page: no more is known.
    static let errorImportNotRead = Word(key: "error.import.not_read")

    /// The file is too large to import.
    ///
    /// Why a file could not be imported, on the import page.
    static let errorImportTooLarge = Word(key: "error.import.too_large")

    /// There is such a rule already.
    ///
    /// Said on the page of link rules when the same rule is added a second time.
    static let errorLinkRuleExists = Word(key: "error.link_rule.exists")

    /// The rule couldn’t be added.
    ///
    /// Said on the page of link rules when adding a rule failed and no more is known.
    static let errorLinkRuleNotAdded = Word(key: "error.link_rule.not_added")

    /// Type the text to look for.
    ///
    /// Said on the page of link rules when a rule was to be added with nothing typed.
    static let errorLinkRulePatternEmpty = Word(key: "error.link_rule.pattern_empty")

    /// That is too long for a rule.
    ///
    /// Said on the page of link rules when the typed text is longer than a rule's may be.
    static let errorLinkRulePatternLong = Word(key: "error.link_rule.pattern_long")

    /// There are as many rules as there may be. Remove one to add another.
    ///
    /// Said on the page of link rules when there are two hundred rules and another was to be added.
    static let errorLinkRuleTooMany = Word(key: "error.link_rule.too_many")

    /// The site couldn’t be reached.
    ///
    /// A load failed: connection refused or lost.
    static let errorNetConnect = Word(key: "error.net.connect")

    /// The site’s address couldn’t be found.
    ///
    /// A load failed: DNS.
    static let errorNetDns = Word(key: "error.net.dns")

    /// Something went wrong while loading the page.
    ///
    /// A load failed for a reason without words of its own.
    static let errorNetFailed = Word(key: "error.net.failed")

    /// This site doesn’t offer a secure connection.
    ///
    /// A load failed: the site was asked for without https, its secure address was tried first, and it could not be had securely.
    static let errorNetHttpsUnavailable = Word(key: "error.net.https_unavailable")

    /// You’re not connected to the internet.
    ///
    /// A load failed: no network.
    static let errorNetOffline = Word(key: "error.net.offline")

    /// The site took too long to answer.
    ///
    /// A load failed: timed out.
    static let errorNetTimeout = Word(key: "error.net.timeout")

    /// A secure connection to the site couldn’t be made.
    ///
    /// A load failed: TLS or certificate problem.
    static let errorNetTls = Word(key: "error.net.tls")

    /// This site’s certificate isn’t valid today. It may have run out, or this device’s date may be wrong.
    ///
    /// A load failed: the site's certificate has expired or is not valid yet, by this device's clock.
    static let errorNetTlsDate = Word(key: "error.net.tls.date")

    /// This site’s certificate is for a different site.
    ///
    /// A load failed: the certificate the site presented names another site.
    static let errorNetTlsName = Word(key: "error.net.tls.name")

    /// This device doesn’t trust this site’s certificate.
    ///
    /// A load failed: the site's certificate signs itself, or was signed by an authority this device does not know.
    static let errorNetTlsUntrusted = Word(key: "error.net.tls.untrusted")

    /// The page stopped unexpectedly.
    ///
    /// The process drawing the page died.
    static let errorPageRendererGone = Word(key: "error.page.renderer_gone")

    /// This is neither a file that “webtiger import” wrote nor a file of bookmarks.
    ///
    /// Why a file could not be imported, on the import page: the file is neither in WebTiger's import format nor a file of bookmarks a browser exported. 'webtiger import' is a command; it is not translated.
    static let errorPortableMalformed = Word(key: "error.portable.malformed")

    /// This file was written by a newer WebTiger. Update WebTiger to import it.
    ///
    /// Why a file could not be imported, on the import page.
    static let errorPortableNewer = Word(key: "error.portable.newer")

    /// This is not a file that “webtiger import” wrote.
    ///
    /// Why a file could not be imported, on the import page: the file is some other program's.
    static let errorPortableWrongFormat = Word(key: "error.portable.wrong_format")

    /// Try Again
    ///
    /// Button on the failed-page view: reload.
    static let errorRetry = Word(key: "error.retry")

    /// That Site isn’t there any more.
    ///
    /// Said by the system's search, or the Shortcuts app, when a Site of WebTiger's picked there is a Site no longer: the person stopped keeping it, or deleted its Space.
    static let errorSiteUnknown = Word(key: "error.site.unknown")

    /// Nothing is playing in that tab.
    ///
    /// Said where what a tab plays is paused or played again (the row of what is playing, at the foot of the sidebar, and the commands Pause Playback and Resume Playback) when the tab plays nothing any more and was not paused from the window, or has gone to sleep.
    static let errorSoundNone = Word(key: "error.sound.none")

    /// That colour isn’t one a Space can have.
    ///
    /// Said where a Space is made or edited when the app does not know the colour that was chosen.
    static let errorSpaceColourUnknown = Word(key: "error.space.colour_unknown")

    /// The data couldn’t be cleared.
    ///
    /// Said on the page that edits a Space when what its sites kept could not be cleared.
    static let errorSpaceDataKept = Word(key: "error.space.data_kept")

    /// The Space couldn’t be deleted.
    ///
    /// Said on the page that edits a Space when it could not be deleted and no more is known.
    static let errorSpaceDeleteFailed = Word(key: "error.space.delete_failed")

    /// The Space couldn’t be made.
    ///
    /// Said on the page that makes a Space when it could not be made and no more is known.
    static let errorSpaceFailed = Word(key: "error.space.failed")

    /// That icon isn’t one a Space can have.
    ///
    /// Said where a Space is made or edited when the app does not know the icon that was chosen.
    static let errorSpaceIconUnknown = Word(key: "error.space.icon_unknown")

    /// The tab couldn’t be moved.
    ///
    /// Said on the page that asks which Space a tab is moved to, when it could not be moved and no more is known.
    static let errorSpaceMoveFailed = Word(key: "error.space.move_failed")

    /// A Space needs a name.
    ///
    /// Said on the page that makes a Space when the name is empty.
    static let errorSpaceNameEmpty = Word(key: "error.space.name_empty")

    /// The only Space can’t be deleted.
    ///
    /// Said on the page that edits a Space when the app will not delete it because it is the only one there is.
    static let errorSpaceOnly = Word(key: "error.space.only")

    /// The Space couldn’t be changed.
    ///
    /// Said on the page that edits a Space when it could not be changed and no more is known.
    static let errorSpaceRenameFailed = Word(key: "error.space.rename_failed")

    /// There are as many Spaces as there can be.
    ///
    /// Said on the page that makes a Space when the app will not make another: it has its limit of them.
    static let errorSpaceTooMany = Word(key: "error.space.too_many")

    /// That Space isn’t there any more.
    ///
    /// Said on the page that makes a Space when the Space whose logins it was to share is gone; on the page that asks which Space a tab is moved to, when the Space chosen is; and, on Android, by the launcher for a shortcut of a Space that has been deleted, and in the list of Spaces when such a shortcut is used. Also said by the Shortcuts app, Spotlight or Siri when WebTiger's action 'Open Space' names a Space that is gone.
    static let errorSpaceUnknown = Word(key: "error.space.unknown")

    /// Error code: %@
    ///
    /// Shown under the start failure heading. %@ is a code such as store.open.
    static let errorStartDetail = Word(key: "error.start.detail")

    /// WebTiger couldn’t start
    ///
    /// Heading when the core refused to start.
    static let errorStartTitle = Word(key: "error.start.title")

    /// Nothing on this device opens this kind of file.
    ///
    /// Under a download in the list, after a person pressed it to open its file: no app on the device opens files of its kind.
    static let errorSystemNoHandler = Word(key: "error.system.no_handler")

    /// That tab isn’t there any more.
    ///
    /// Said on the page that asks which Space a tab is moved to, when the tab was closed meanwhile.
    static let errorTabUnknown = Word(key: "error.tab.unknown")

    /// That isn’t a time tabs can be tidied after.
    ///
    /// Said on the page that edits a Space when the app does not know the time that was chosen.
    static let errorTidyTimeUnknown = Word(key: "error.tidy.time_unknown")

    /// This page didn’t load
    ///
    /// Heading shown over a page that failed to load.
    static let errorTitle = Word(key: "error.title")

    /// No video is playing in that tab.
    ///
    /// Said where the person asks for a tab's video to go into picture in picture, or to come back (the commands Picture in Picture and Leave Picture in Picture), when its page plays no video any more, or has none there to bring back.
    static let errorVideoNone = Word(key: "error.video.none")

    /// Add to Favourites
    ///
    /// Command in a tab's own menu (on a Mac in the File menu, for the tab in front): the tab becomes one of the row's Favourites, the small tiles at its beginning. A tab that is no Site is kept as one by it. Grey when the row has as many Favourites as it can.
    static let favouritesAdd = Word(key: "favourites.add")

    /// Favourite
    ///
    /// Said of a tab that is a Favourite, to a screen reader, with the tab's name: its tile shows only a letter.
    static let favouritesFavourite = Word(key: "favourites.favourite")

    /// Remove from Favourites
    ///
    /// The same command for a tab that is a Favourite: it is a Site like any other again.
    static let favouritesRemove = Word(key: "favourites.remove")

    /// %ld of %ld
    ///
    /// Shown in the find bar where the engine counts: which match is shown, and how many there are. First %ld is the match's number, second the total.
    static let findCount = Word(key: "find.count")

    /// Done
    ///
    /// Button that closes the find bar.
    static let findDone = Word(key: "find.done")

    /// Find on page
    ///
    /// Placeholder and accessibility label of the find bar's field.
    static let findField = Word(key: "find.field")

    /// Next Match
    ///
    /// Button in the find bar: go to the next match.
    static let findNext = Word(key: "find.next")

    /// Not found
    ///
    /// Shown in the find bar when the text is not on the page.
    static let findNone = Word(key: "find.none")

    /// Find on Page
    ///
    /// Label of the button, beside the tabs, that opens the find bar; and the command (Command-F on a Mac).
    static let findOpen = Word(key: "find.open")

    /// Previous Match
    ///
    /// Button in the find bar: go to the match before.
    static let findPrevious = Word(key: "find.previous")

    /// Go back to leave
    ///
    /// Under that notice on Android: the system's Back gesture or button leaves full screen.
    static let fullScreenLeaveBack = Word(key: "full_screen.leave_back")

    /// Press Esc to leave
    ///
    /// Under that notice on a Mac: the Escape key leaves full screen.
    static let fullScreenLeaveEscape = Word(key: "full_screen.leave_escape")

    /// %@ is full screen
    ///
    /// Notice at the top of the screen for three seconds as a page goes full screen, where the engine shows none of its own (a Mac; Android). %@ is the host of the page, such as www.example.com.
    static let fullScreenNotice = Word(key: "full_screen.notice")

    /// Cancel
    ///
    /// Button on the page that makes or edits a Group: back to the window, with nothing made or changed.
    static let groupCancel = Word(key: "group.cancel")

    /// Edit Group…
    ///
    /// In a Group's own menu (a long press on its chip; a right-click on a Mac): opens the page that gives it another name or colour.
    static let groupEdit = Word(key: "group.edit")

    /// Edit Group
    ///
    /// Heading of the page that gives a Group another name or colour.
    static let groupEditTitle = Word(key: "group.edit.title")

    /// Make Group
    ///
    /// Button that makes the new Group and puts the tab in it.
    static let groupMake = Word(key: "group.make")

    /// Name
    ///
    /// Label of the field for a Group's name.
    static let groupName = Word(key: "group.name")

    /// New Group
    ///
    /// Heading of the page that makes a Group.
    static let groupNewTitle = Word(key: "group.new.title")

    /// Remove Group
    ///
    /// In a Group's own menu: the Group is taken away. Its Sites stay, in no Group.
    static let groupRemove = Word(key: "group.remove")

    /// Group, open
    ///
    /// Said of a Group's chip to a screen reader, with the Group's name: its Sites are shown after it. Pressing it shuts it.
    static let groupSaidOpen = Word(key: "group.said.open")

    /// Group, shut, Sites: %d
    ///
    /// Said of a Group's chip to a screen reader, with the Group's name: its Sites are out of the way. %d is how many it holds. Pressing it opens it.
    static let groupSaidShut = Word(key: "group.said.shut")

    /// Save
    ///
    /// Button that gives the Group the name in the field and the colour chosen.
    static let groupSave = Word(key: "group.save")

    /// %1$@ (%2$d)
    ///
    /// A shut Group's chip in the row of tabs: the Group's name, and how many Sites it holds.
    static let groupShutLabel = Word(key: "group.shut_label")

    /// Move to Group
    ///
    /// A menu within a tab's own menu (on a Mac in the File menu, for the tab in front), and on Android the heading over the same choices in the tab's menu: the Groups of the row by name, the one the tab is in marked. Choosing one puts the tab in that Group; a tab that is no Site is kept as one by it.
    static let groupsMove = Word(key: "groups.move")

    /// New Group…
    ///
    /// In 'Move to Group': opens the page that makes a Group, and puts the tab in it.
    static let groupsNew = Word(key: "groups.new")

    /// No Group
    ///
    /// In 'Move to Group', after the Groups: the choice for a tab that is in none. Chosen for a Site that is in a Group, it takes it out; it stays a Site.
    static let groupsNone = Word(key: "groups.none")

    /// Same as Everywhere
    ///
    /// A choice under 'This Space' in Guard's panel: the Space has no setting of its own, and is as 'Everywhere' is.
    static let guardChoiceFollow = Word(key: "guard.choice.follow")

    /// Off
    ///
    /// A choice under 'This Space' or 'Everywhere' in Guard's panel: Guard is off there.
    static let guardChoiceOff = Word(key: "guard.choice.off")

    /// On
    ///
    /// A choice under 'This Space' or 'Everywhere' in Guard's panel: Guard is on there.
    static let guardChoiceOn = Word(key: "guard.choice.on")

    /// Done
    ///
    /// Button that closes Guard's panel.
    static let guardDone = Word(key: "guard.done")

    /// Everywhere
    ///
    /// Heading in Guard's panel, over the choice of Guard for every site in every Space.
    static let guardEverywhere = Word(key: "guard.everywhere")

    /// Filter Lists…
    ///
    /// Button in Guard's panel, behind 'More', beside 'Your Rules…': opens the page of the filter lists a person has added. The ellipsis says a page opens.
    static let guardListsOpen = Word(key: "guard.lists.open")

    /// Opens Guard’s settings for this site.
    ///
    /// Accessibility hint of the shield in the address field: what pressing it does.
    static let guardMarkHint = Word(key: "guard.mark.hint")

    /// Guard is off for this site
    ///
    /// Accessibility label of the struck-through shield in the address field, shown for a page of a site while Guard is off for it, whoever turned it off.
    static let guardMarkOff = Word(key: "guard.mark.off")

    /// Guard is on for this site
    ///
    /// Accessibility label of the shield in the address field, shown for a page of a site while Guard (the browser's protection from ads, trackers and the like) is on for it. Pressing it opens Guard's panel.
    static let guardMarkOn = Word(key: "guard.mark.on")

    /// More
    ///
    /// Button in Guard's panel that shows the switches for the whole Space and for every site, and hides them again.
    static let guardMore = Word(key: "guard.more")

    /// These hold from the next page that loads.
    ///
    /// Under the Space's and everywhere's choices in Guard's panel: changing them loads nothing again.
    static let guardMoreNote = Word(key: "guard.more.note")

    /// Off, this site is loaded as it was written: nothing is refused, links are followed as written, and other sites in its pages keep what they stored.
    ///
    /// Under the buttons of Guard's panel: what turning Guard off for a site does.
    static let guardOffMeans = Word(key: "guard.off.means")

    /// Refused on this page: %ld
    ///
    /// In Guard's panel, under the sentence that says Guard is on for the site: how many requests Guard kept this page from making since it began to load. %ld is the number. (On Android it is every one; on a Mac and an iPhone it is the pictures, scripts, style sheets, films and sounds, which are what the system lets the browser hear of.)
    static let guardRefused = Word(key: "guard.refused")

    /// Your Rules…
    ///
    /// Button in Guard's panel, behind 'More': opens the page where a person writes their own rules for Guard. The ellipsis says a page opens.
    static let guardRulesOpen = Word(key: "guard.rules.open")

    /// Guard is off for %@ because it is off everywhere.
    ///
    /// First sentence of Guard's panel where Guard is off for every site. %@ is the site's name.
    static let guardSaysOffEverywhere = Word(key: "guard.says.off.everywhere")

    /// Guard is off for %@ because you turned it off for this site.
    ///
    /// First sentence of Guard's panel where the person turned Guard off for this very site. %@ is the site's name.
    static let guardSaysOffSite = Word(key: "guard.says.off.site")

    /// Guard is off for %@ because it is off in this Space.
    ///
    /// First sentence of Guard's panel where Guard is off for the whole Space the window shows. %@ is the site's name.
    static let guardSaysOffSpace = Word(key: "guard.says.off.space")

    /// Guard is on for %@.
    ///
    /// First sentence of Guard's panel. %@ is the site's name, as example.com.
    static let guardSaysOn = Word(key: "guard.says.on")

    /// Guard is on for %@ because you turned it on for this site.
    ///
    /// First sentence of Guard's panel where the person turned Guard on for this very site. %@ is the site's name.
    static let guardSaysOnSite = Word(key: "guard.says.on.site")

    /// Use This Space’s Setting
    ///
    /// Button in Guard's panel, shown once the person has turned Guard on or off for this site: the site goes back to whatever its Space says.
    static let guardSiteFollow = Word(key: "guard.site.follow")

    /// Use the Setting for Everywhere
    ///
    /// The same button in a private window, which has no Space: the site goes back to whatever the setting for every site says.
    static let guardSiteFollowPrivate = Word(key: "guard.site.follow.private")

    /// Turn Off for This Site
    ///
    /// Button in Guard's panel, where Guard is on for the page: turns Guard off for this site and loads the page again.
    static let guardSiteTurnOff = Word(key: "guard.site.turn_off")

    /// Turn On for This Site
    ///
    /// Button in Guard's panel, where Guard is off for the page: turns Guard on for this site and loads the page again.
    static let guardSiteTurnOn = Word(key: "guard.site.turn_on")

    /// This Space: %@
    ///
    /// Heading in Guard's panel, over the choice of Guard for the whole Space the window shows. %@ is the Space's name.
    static let guardSpace = Word(key: "guard.space")

    /// Guard
    ///
    /// Heading of Guard's panel, opened from the shield in the address field. Guard is the name of the feature and is not translated.
    static let guardTitle = Word(key: "guard.title")

    /// Clear…
    ///
    /// Button in the History list that asks which visits to forget.
    static let historyClear = Word(key: "history.clear")

    /// Cancel
    ///
    /// Choice: leave history as it is.
    static let historyClearCancel = Word(key: "history.clear.cancel")

    /// Visits that are forgotten can’t be brought back.
    ///
    /// Under the question of which visits to forget.
    static let historyClearDetail = Word(key: "history.clear.detail")

    /// Everything
    ///
    /// Choice: forget every visit.
    static let historyClearEverything = Word(key: "history.clear.everything")

    /// The Last Hour
    ///
    /// Choice: forget the visits of the last hour.
    static let historyClearHour = Word(key: "history.clear.hour")

    /// Forget which visits?
    ///
    /// Question asked by the Clear button of the History list, above the choices.
    static let historyClearTitle = Word(key: "history.clear.title")

    /// Today
    ///
    /// Choice: forget the visits since midnight.
    static let historyClearToday = Word(key: "history.clear.today")

    /// Done
    ///
    /// Button that closes the History list.
    static let historyDone = Word(key: "history.done")

    /// Pages you visit will be listed here.
    ///
    /// Shown in the History list when nothing has been visited yet.
    static let historyEmpty = Word(key: "history.empty")

    /// Forget This Visit
    ///
    /// Accessibility label of the button beside a visit that removes it from history.
    static let historyForget = Word(key: "history.forget")

    /// No visits match.
    ///
    /// Shown in the History list when the words typed find no visit.
    static let historyNoneFound = Word(key: "history.none_found")

    /// Show Older Visits
    ///
    /// Button at the end of the History list that shows the next, older page of visits.
    static let historyOlder = Word(key: "history.older")

    /// History and Downloads
    ///
    /// Label of the button, beside the tabs, that opens the lists of pages visited and of files downloaded.
    static let historyOpen = Word(key: "history.open")

    /// Search history
    ///
    /// Placeholder and accessibility label of the field for finding a visit by words of its title or address.
    static let historySearch = Word(key: "history.search")

    /// History
    ///
    /// Title of the list of pages visited.
    static let historyTitle = Word(key: "history.title")

    /// Choose the file that “webtiger import” wrote, or a file of bookmarks another browser exported. You will see what is in it before anything is added.
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, before a file is chosen. 'webtiger import' is a command a person types in a terminal; it is not translated. A file of bookmarks is the file a browser writes when it is told to export its bookmarks.
    static let importAbout = Word(key: "import.about")

    /// Spaces added: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the Spaces are made. They are in the list of Spaces.
    static let importAdded = Word(key: "import.added")

    /// Import
    ///
    /// Button the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: adds the Spaces.
    static let importApply = Word(key: "import.apply")

    /// Cancel
    ///
    /// Button the page that takes in a file another browser's importer wrote and makes it into Spaces: closes it with nothing added.
    static let importCancel = Word(key: "import.cancel")

    /// Choose File…
    ///
    /// Button the page that takes in a file another browser's importer wrote and makes it into Spaces: opens the system's own picker for a file.
    static let importChoose = Word(key: "import.choose")

    /// Import…
    ///
    /// Command (in the Mac's File menu, and in the list under the address field as a command is typed): opens the page that takes in a file written by 'webtiger import' and makes it into Spaces.
    static let importCommand = Word(key: "import.command")

    /// Archived tabs: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: how many of the tabs the other browser had put away would be kept, each in the Archive of the Space it came from. A line of a name and a number, so that no plural is needed.
    static let importCountArchived = Word(key: "import.count.archived")

    /// Favourites: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: how many Favourites the Spaces would have between them.
    static let importCountFavourites = Word(key: "import.count.favourites")

    /// Groups: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: how many Groups the Spaces would have between them.
    static let importCountGroups = Word(key: "import.count.groups")

    /// Link rules: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: how many of the file's link rules would be kept. A link rule says in which Space a link pressed in another app opens. A line of a name and a number, so that no plural is needed.
    static let importCountLinkRules = Word(key: "import.count.link_rules")

    /// Sites: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: how many Sites that are no Favourites the Spaces would have between them.
    static let importCountSites = Word(key: "import.count.sites")

    /// Spaces: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: how many Spaces the file would add.
    static let importCountSpaces = Word(key: "import.count.spaces")

    /// Tabs: %d
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: how many tabs that are no Sites the Spaces would have between them.
    static let importCountTabs = Word(key: "import.count.tabs")

    /// Done
    ///
    /// Button the page that takes in a file another browser's importer wrote and makes it into Spaces, once the Spaces are made: closes it.
    static let importDone = Word(key: "import.done")

    /// This file would add:
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: above the names of the Spaces it would add and the counts.
    static let importFound = Word(key: "import.found")

    /// Left out or changed
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces: heading over the lines that say what would be left out of the file, or changed.
    static let importLeftOut = Word(key: "import.left_out")

    /// Sites and tabs whose address is not a web address: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. They are not added.
    static let importLeftOutAddressesRefused = Word(key: "import.left_out.addresses_refused")

    /// Archived tabs past the most a Space's Archive keeps: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. A Space's Archive keeps its newest thousand; the older ones of a file with more are not added.
    static let importLeftOutArchivedOver = Word(key: "import.left_out.archived_over")

    /// Archived tabs of a Space that is not added: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. They came from a Space of the file that there is no room for, so there is no Archive to keep them in.
    static let importLeftOutArchivedWithoutSpace = Word(key: "import.left_out.archived_without_space")

    /// Favourites kept as Sites, past the most a Space may have: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. They are added as ordinary Sites.
    static let importLeftOutFavouritesOver = Word(key: "import.left_out.favourites_over")

    /// Groups that were inside a Group, kept as Groups of their own: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. WebTiger's Groups do not hold Groups.
    static let importLeftOutGroupsFlattened = Word(key: "import.left_out.groups_flattened")

    /// Groups past the most a Space may have, whose Sites are kept without them: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number.
    static let importLeftOutGroupsOver = Word(key: "import.left_out.groups_over")

    /// Groups with no name, whose Sites are kept without them: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number.
    static let importLeftOutGroupsUnnamed = Word(key: "import.left_out.groups_unnamed")

    /// Spaces whose icon is not one WebTiger has: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. The Space is added with no icon.
    static let importLeftOutIconsNotKept = Word(key: "import.left_out.icons_not_kept")

    /// Link rules that could not be kept: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. A link rule says in which Space a link pressed in another app opens. These are the file's rules that name no Space of the file that is added, or that say nothing to look for, or for which there is no room.
    static let importLeftOutLinkRules = Word(key: "import.left_out.link_rules")

    /// Left out when the file was written: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number: what the importer that wrote the file says it left out, all together.
    static let importLeftOutOther = Word(key: "import.left_out.other")

    /// Sites and tabs past the most a Space may have: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. They are not added.
    static let importLeftOutRowsOver = Word(key: "import.left_out.rows_over")

    /// Spaces with the name of one you have (added all the same): %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. Nothing is left out: the person is told the names will be there twice.
    static let importLeftOutSpacesNamedAsOneThereIs = Word(key: "import.left_out.spaces_named_as_one_there_is")

    /// Spaces there is no room for: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number. WebTiger has a most of Spaces; the file's Spaces past it are not added.
    static let importLeftOutSpacesOver = Word(key: "import.left_out.spaces_over")

    /// Page fixes, which WebTiger does not read yet: %d
    ///
    /// On the import page, under 'Left out or changed': a line with a number.
    static let importLeftOutTweaks = Word(key: "import.left_out.tweaks")

    /// Adding the Spaces…
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, while the Spaces are being made.
    static let importMaking = Word(key: "import.making")

    /// There is no Space in this file.
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once a file is read that has no Space to add.
    static let importNone = Word(key: "import.none")

    /// Reading the file…
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, while the file is being read.
    static let importReading = Word(key: "import.reading")

    /// From Arc
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: the browser the file came from. Arc is a browser's name, not translated.
    static let importSourceArc = Word(key: "import.source.arc")

    /// From a file of bookmarks
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: the file is one a browser wrote when it was told to export its bookmarks, which does not say which browser.
    static let importSourceBookmarks = Word(key: "import.source.bookmarks")

    /// From Brave
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: the browser the file came from. Brave is a browser's name, not translated.
    static let importSourceBrave = Word(key: "import.source.brave")

    /// From Chrome
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: the browser the file came from. Chrome is a browser's name, not translated.
    static let importSourceChrome = Word(key: "import.source.chrome")

    /// From Edge
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: the browser the file came from. Edge is a browser's name, not translated.
    static let importSourceEdge = Word(key: "import.source.edge")

    /// From Firefox
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: the browser the file came from. Firefox is a browser's name, not translated.
    static let importSourceFirefox = Word(key: "import.source.firefox")

    /// From Safari
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, once the file is read: the browser the file came from. Safari is a browser's name, not translated.
    static let importSourceSafari = Word(key: "import.source.safari")

    /// Import
    ///
    /// Heading of the import page.
    static let importTitle = Word(key: "import.title")

    /// A Space with no name
    ///
    /// On the page that takes in a file another browser's importer wrote and makes it into Spaces, in the list of the Spaces a file would add: one that has no name in the file.
    static let importUnnamed = Word(key: "import.unnamed")

    /// Go On to %@ (Not Secure)
    ///
    /// Button under that: loads the site without a secure connection. %@ is the site's host name. The words in brackets say what the button does and must stay.
    static let inTheClearProceed = Word(key: "in_the_clear.proceed")

    /// If you go on, what you send to %@ and what it shows you can be read or changed by others on the network.
    ///
    /// Under the failure, where a site was asked for without https, its secure address was tried first and it has none: what going on without a secure connection means. %@ is the site's host name, such as old.example.com.
    static let inTheClearWarning = Word(key: "in_the_clear.warning")

    /// Open Address
    ///
    /// On Apple's systems, the name of WebTiger's action that opens an address of the web, in the Shortcuts app and Spotlight.
    static let intentsAddress = Word(key: "intents.address")

    /// Address
    ///
    /// On Apple's systems, the label of the address that the action 'Open Address' opens, where the Shortcuts app asks for it.
    static let intentsAddressParameter = Word(key: "intents.address.parameter")

    /// WebTiger couldn’t do that.
    ///
    /// Said by the Shortcuts app, Spotlight or Siri when one of WebTiger's actions could not be done, and nothing more is known.
    static let intentsFailed = Word(key: "intents.failed")

    /// New Tab
    ///
    /// On Apple's systems, the name of WebTiger's action that opens a new tab, where the system lists the app's actions: the Shortcuts app and Spotlight. Also the short title of its App Shortcut on the iPhone and the iPad.
    static let intentsNewTab = Word(key: "intents.new_tab")

    /// New Private Window
    ///
    /// On Apple's systems, the name of WebTiger's action that opens a private window, in the Shortcuts app and Spotlight. Also the short title of its App Shortcut on the iPhone and the iPad.
    static let intentsPrivateWindow = Word(key: "intents.private_window")

    /// Open Site
    ///
    /// On Apple's systems, the name of WebTiger's action that shows one of the person's Sites in its window, in the Shortcuts app; the system's search runs it for a Site picked there. A Site is a tab the person keeps, such as their mail.
    static let intentsSite = Word(key: "intents.site")

    /// Site
    ///
    /// On Apple's systems, what a Site is called where the system lists WebTiger's things: the Shortcuts app's list of Sites to choose from, and the system's search.
    static let intentsSiteKind = Word(key: "intents.site.kind")

    /// Site
    ///
    /// On Apple's systems, the label of the Site that the action 'Open Site' shows, where the Shortcuts app asks which.
    static let intentsSiteParameter = Word(key: "intents.site.parameter")

    /// Open Space
    ///
    /// On Apple's systems, the name of WebTiger's action that shows a Space in its window, in the Shortcuts app and Spotlight. Also the short title of its App Shortcut on the iPhone and the iPad. A Space is a set of tabs kept apart from the others, such as home and work.
    static let intentsSpace = Word(key: "intents.space")

    /// Space
    ///
    /// On Apple's systems, what a Space is called where the system lists the things of WebTiger's that an action can be given, such as the Shortcuts app's list of Spaces to choose from.
    static let intentsSpaceKind = Word(key: "intents.space.kind")

    /// Space
    ///
    /// On Apple's systems, the label of the Space that the action 'Open Space' shows, where the Shortcuts app asks which.
    static let intentsSpaceParameter = Word(key: "intents.space.parameter")

    /// Tabs at the Side
    ///
    /// Command in the Mac's View menu (Control-Command-S) while the window's tabs are along its top: they are drawn down its side instead, in a sidebar. Nothing else changes.
    static let layoutSide = Word(key: "layout.side")

    /// Tabs at the Top
    ///
    /// The same command while the tabs are down the side: they are drawn along the top again.
    static let layoutTop = Word(key: "layout.top")

    /// Cancel
    ///
    /// In a link's menu: close the menu and do nothing.
    static let linkCancel = Word(key: "link.cancel")

    /// Copy Link
    ///
    /// In a link's menu: copy the link's address.
    static let linkCopy = Word(key: "link.copy")

    /// Copy Clean Link
    ///
    /// In a link's menu, under Copy Link: copy the link's address without the parts that are there to follow a click from one site to another (tracking parameters).
    static let linkCopyClean = Word(key: "link.copy_clean")

    /// Download Linked File
    ///
    /// In a link's menu: save what the link leads to as a file, with the person's downloads.
    static let linkDownload = Word(key: "link.download")

    /// Download Image
    ///
    /// In a picture's menu: save the picture as a file, with the person's downloads.
    static let linkDownloadImage = Word(key: "link.download_image")

    /// Image
    ///
    /// Accessibility name of the menu shown for a picture of a page that was pressed and held.
    static let linkImageMenu = Word(key: "link.image_menu")

    /// Link
    ///
    /// Accessibility name of the menu shown for a link of a page that was pressed and held.
    static let linkMenu = Word(key: "link.menu")

    /// Open Image in New Tab
    ///
    /// In a picture's menu (on a Mac beside the system's own items such as Copy Image): open the picture by itself in a new tab.
    static let linkOpenImageNewTab = Word(key: "link.open_image_new_tab")

    /// Open Link in New Tab
    ///
    /// In the menu a Mac shows for a link (right-click), beside the system's own items such as Copy Link: open the link in a new tab.
    static let linkOpenLinkNewTab = Word(key: "link.open_link_new_tab")

    /// Open in New Tab
    ///
    /// In a link's menu: open the link in a new tab, behind the one being read.
    static let linkOpenNewTab = Word(key: "link.open_new_tab")

    /// A link you press in another app opens in the Space its rule names. Rules are tried in order, and the first that fits is the one.
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. Under the heading: what a rule is for.
    static let linksAbout = Word(key: "links.about")

    /// Add Rule
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. Button: adds the rule that the field and the two choices describe.
    static let linksAdd = Word(key: "links.add")

    /// Link Rules
    ///
    /// A command in the address field's list (the command bar): chosen, the page of link rules opens. A link rule says in which Space a link pressed in another app opens. No ellipsis: commands there have none.
    static let linksCommand = Word(key: "links.command")

    /// Done
    ///
    /// Button that closes the page of link rules.
    static let linksDone = Word(key: "links.done")

    /// How to look
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. Heading over the two ways a new rule can look at an address, of which one is chosen.
    static let linksHow = Word(key: "links.how")

    /// The address contains the text
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. One of two choices for a new rule, under 'How to look': the address has the typed text somewhere in it.
    static let linksHowContains = Word(key: "links.how.contains")

    /// The address is exactly the text
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. The other of two choices for a new rule, under 'How to look': the address is the typed text, and nothing more.
    static let linksHowIs = Word(key: "links.how.is")

    /// No rules yet.
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. Said where a person has made none.
    static let linksNone = Word(key: "links.none")

    /// Text to look for
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. Label and placeholder of the field where a person types what a new rule looks for in an address: part of an address, or a whole one.
    static let linksPattern = Word(key: "links.pattern")

    /// Remove
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. Button beside a rule: takes the rule away.
    static let linksRemove = Word(key: "links.remove")

    /// Remove the rule for “%@”
    ///
    /// Accessibility name of that button. %@ is the text the rule looks for.
    static let linksRemoveNamed = Word(key: "links.remove.named")

    /// Addresses that contain “%1$@” open in %2$@
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. One rule, as a sentence. %1$@ is the text the person typed for the rule to look for in an address; %2$@ is the name of a Space.
    static let linksRuleContains = Word(key: "links.rule.contains")

    /// The address “%1$@” opens in %2$@
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. One rule, as a sentence, for a rule that means one address exactly. %1$@ is the address the person typed; %2$@ is the name of a Space.
    static let linksRuleIs = Word(key: "links.rule.is")

    /// Opens in
    ///
    /// On the page of link rules: rules that say in which Space a link pressed in another app opens. Heading over the names of the person's Spaces, of which one is chosen: the Space a new rule's links open in.
    static let linksSpace = Word(key: "links.space")

    /// Link Rules
    ///
    /// Heading of the page of link rules: rules that say in which Space a link pressed in another app opens.
    static let linksTitle = Word(key: "links.title")

    /// Lists of rules that other people keep. WebTiger fetches each one from its address once a day, and the list’s host sees this device ask for it.
    ///
    /// Under the heading of the filter lists page: what a list is, and the one thing adding a list tells anybody. 'Host' is the server the list is fetched from.
    static let listsAbout = Word(key: "lists.about")

    /// Add
    ///
    /// Button beside that field: adds the list at the address, and fetches it.
    static let listsAdd = Word(key: "lists.add")

    /// A list’s address
    ///
    /// Label and placeholder of the field on the filter lists page where a person types or pastes the web address of a list to add.
    static let listsAddress = Word(key: "lists.address")

    /// Filter Lists
    ///
    /// The same page as a command in the address field's list (the command bar): chosen, the page opens. No ellipsis: commands there have none.
    static let listsCommand = Word(key: "lists.command")

    /// Done
    ///
    /// Button that closes the filter lists page.
    static let listsDone = Word(key: "lists.done")

    /// Fetched %@
    ///
    /// Under a list on the filter lists page: when its rules last arrived. %@ is a date, written the way the system writes dates, such as 29 Nov 2026.
    static let listsFetched = Word(key: "lists.fetched")

    /// Fetching…
    ///
    /// Under a list on the filter lists page while it is being fetched.
    static let listsFetching = Word(key: "lists.fetching")

    /// Not fetched yet
    ///
    /// Under a list on the filter lists page whose rules have never arrived.
    static let listsNever = Word(key: "lists.never")

    /// No lists yet.
    ///
    /// On the filter lists page, where a person has added none.
    static let listsNone = Word(key: "lists.none")

    /// Use %@
    ///
    /// Accessibility name of the switch beside a list on the filter lists page: on, the list's rules are in force. %@ is the list's name.
    static let listsOn = Word(key: "lists.on")

    /// Remove
    ///
    /// Button under a list on the filter lists page: takes the list away, with its rules.
    static let listsRemove = Word(key: "lists.remove")

    /// Remove %@
    ///
    /// Accessibility name of that button. %@ is the list's name.
    static let listsRemoveNamed = Word(key: "lists.remove.named")

    /// Filter Lists
    ///
    /// Heading of the page where a person adds filter lists: lists of rules for Guard that other people keep and publish, such as EasyList.
    static let listsTitle = Word(key: "lists.title")

    /// Update Now
    ///
    /// Button on the filter lists page: fetches every list that is on again now, whenever it was last fetched.
    static let listsUpdate = Word(key: "lists.update")

    /// Close Window
    ///
    /// Command in the Mac's File menu (Shift-Command-W): close the window, however many tabs it has.
    static let menuCloseWindow = Word(key: "menu.close_window")

    /// History
    ///
    /// Name of a menu in the Mac's menu bar: going back and forward, and the list of pages visited.
    static let menuHistory = Word(key: "menu.history")

    /// Search with WebTiger
    ///
    /// Android: the item WebTiger adds to other apps' menu of selected text. Choosing it opens the words as a search in WebTiger, with the search engine the person chose. Short: it sits in a small bar.
    static let outsideSearch = Word(key: "outside.search")

    /// The page as it was
    ///
    /// Said by a screen reader of the picture that stands where a page will be while a tab that was asleep loads it again: a picture of the page as it was when the tab went to sleep. Not a button.
    static let pagePicture = Word(key: "page.picture")

    /// Remove All
    ///
    /// Button in the Permissions list that takes back what every site was allowed. Each will ask again.
    static let permissionsClear = Word(key: "permissions.clear")

    /// Done
    ///
    /// Button that closes the Permissions list.
    static let permissionsDone = Word(key: "permissions.done")

    /// Sites you allow to download, or to use your camera, microphone or location, will be listed here.
    ///
    /// Shown in the Permissions list when no site was allowed anything.
    static let permissionsEmpty = Word(key: "permissions.empty")

    /// Stop Allowing
    ///
    /// Accessibility label of the button beside a site in the Permissions list, which takes back what it was allowed. The site will ask again.
    static let permissionsForget = Word(key: "permissions.forget")

    /// Camera
    ///
    /// What a site was allowed to use, under its name in the Permissions list. Several are joined as a list by the system.
    static let permissionsKindCamera = Word(key: "permissions.kind.camera")

    /// Downloads
    ///
    /// What a site was allowed to do, under its name in the Permissions list: download files without asking each time.
    static let permissionsKindDownloads = Word(key: "permissions.kind.downloads")

    /// Location
    ///
    /// What a site was allowed to use, under its name in the Permissions list: where the device is.
    static let permissionsKindLocation = Word(key: "permissions.kind.location")

    /// Microphone
    ///
    /// What a site was allowed to use, under its name in the Permissions list.
    static let permissionsKindMicrophone = Word(key: "permissions.kind.microphone")

    /// Permissions
    ///
    /// Title of the list of sites that were allowed to download, or to use the camera, the microphone or the location, and the name of its part of the switch beside History and Downloads.
    static let permissionsTitle = Word(key: "permissions.title")

    /// Picture in Picture
    ///
    /// Command in the list under the address field as a command is typed, while the page the window shows plays a video: puts the video in picture in picture, the system's small window that stays over everything.
    static let pictureInPictureCommandEnter = Word(key: "picture_in_picture.command_enter")

    /// Leave Picture in Picture
    ///
    /// Command in the list under the address field as a command is typed, while a video of the page the window shows is in picture in picture: brings it back into its page.
    static let pictureInPictureCommandLeave = Word(key: "picture_in_picture.command_leave")

    /// Pause Playback
    ///
    /// Command in the list under the address field as a command is typed, while a tab of the window plays something that can be heard: pauses it.
    static let playingCommandPause = Word(key: "playing.command_pause")

    /// Resume Playback
    ///
    /// Command in the list under the address field as a command is typed, while what a tab of the window played is paused from the window: plays it again.
    static let playingCommandResume = Word(key: "playing.command_resume")

    /// Go to the tab that is playing
    ///
    /// Said to a screen reader of the tab's name in the row of what is playing, at the foot of the sidebar: what pressing it does (the window shows that tab, in its Space).
    static let playingGo = Word(key: "playing.go")

    /// Pause
    ///
    /// Button at the end of the row of what is playing among the window's tabs, at the foot of the sidebar: pauses what that tab plays. Said to a screen reader as the button's name.
    static let playingPause = Word(key: "playing.pause")

    /// Play
    ///
    /// The same button while what the tab played is paused from the window: plays it again. Said to a screen reader as the button's name.
    static let playingPlay = Word(key: "playing.play")

    /// Close Preview
    ///
    /// Command (Escape, on a Mac and with a keyboard) and button of a Preview (100): the page over the Site is closed, and the Site is as it was. Also what a screen reader says of the dimmed Site behind the panel, which a press closes it by.
    static let previewClose = Word(key: "preview.close")

    /// Open as Tab
    ///
    /// Command (Command-O, on a Mac and with a keyboard) and button of a Preview, the page a link in a Site opened over the Site (100): the page is kept as a tab of its own, in front, as it is.
    static let previewKeep = Word(key: "preview.keep")

    /// Preview
    ///
    /// What a screen reader calls the panel, or on a phone the sheet, that shows a page over a Site, opened by a link pressed in the Site (100).
    static let previewLabel = Word(key: "preview.label")

    /// Print…
    ///
    /// Command at the foot of the Mac's File menu (⌘P), and in the list under the address field as a command is typed: shows the system's print panel for the page the window shows.
    static let printPrint = Word(key: "print.print")

    /// Save as PDF
    ///
    /// Command in the Mac's File menu, above 'Print…', and in the list under the address field as a command is typed: saves the page the window shows as a PDF file, which is listed in Downloads as any download is. It opens no panel: the file goes where downloads go.
    static let printSavePdf = Word(key: "print.save_pdf")

    /// Back to %@
    ///
    /// Button on the page behind a private window's chip on a phone: shows the other window again and leaves the private one open. %@ is the name of the Space the other window shows.
    static let privateBack = Word(key: "private.back")

    /// Private
    ///
    /// Chip in the strip of tabs of a private window, where an ordinary window names its Space. Short: on a narrow strip only its first letter is shown.
    static let privateChip = Word(key: "private.chip")

    /// Close Private Window
    ///
    /// Button on the page behind a private window's chip, and command: closes the private window, and everything of it is gone.
    static let privateClose = Word(key: "private.close")

    /// It does not hide you from the sites you visit, or from your network.
    ///
    /// What a private window does not do: follows the sentence that says what it means.
    static let privateHides = Word(key: "private.hides")

    /// Nothing you visit in this window is kept on this device: no history, and nothing a site stored once the window is closed. Files you save stay.
    ///
    /// What a private window means: in an empty tab of one, and on the page behind its chip.
    static let privateKeeps = Word(key: "private.keeps")

    /// New Private Window
    ///
    /// Command in the Mac's File menu (Shift-Command-N): open a private window. Also a shortcut of the app in Android's launcher (shown when the app's icon is touched and held), where there is room for about twenty-five letters.
    static let privateNew = Word(key: "private.new")

    /// Nothing it visits is kept on this device.
    ///
    /// Under 'Private Window' in the list of Spaces.
    static let privateRowDetail = Word(key: "private.row.detail")

    /// Open
    ///
    /// Said beside 'Private Window' in the list of Spaces when a private window is open already: the row then shows it.
    static let privateRowOpen = Word(key: "private.row.open")

    /// Private Window
    ///
    /// Name of a private window: the last row of the list of Spaces on a phone (it opens one), the heading of the page that explains it, and what a screen reader says for the chip. Also the short name of the launcher's shortcut that opens one, on Android, as under a shortcut pinned to the home screen: about ten letters.
    static let privateWindow = Word(key: "private.window")

    /// Allow
    ///
    /// Button in a tab's prompt: lets the site use what it asked for, now and when it asks again.
    static let promptAllow = Word(key: "prompt.allow")

    /// Your answer
    ///
    /// Accessibility label of the field in the bar where a page asks for a line of text.
    static let promptAnswer = Word(key: "prompt.answer")

    /// Cancel
    ///
    /// Button in the bar that shows what a page asks: refuses it.
    static let promptCancel = Word(key: "prompt.cancel")

    /// %1$@ wants to download “%2$@”.
    ///
    /// The sentence in the bar a tab shows when a page starts a download and its site was not yet allowed to. %1$@ is the site, as the address field shows it; %2$@ is the name the file would be saved under, in quotation marks so that where it begins and ends can be seen.
    static let promptDownload = Word(key: "prompt.download")

    /// your camera
    ///
    /// What a page asks to use, in the prompt.permission sentence.
    static let promptKindCamera = Word(key: "prompt.kind.camera")

    /// your location
    ///
    /// What a page asks to use, in the prompt.permission sentence: where the device is.
    static let promptKindLocation = Word(key: "prompt.kind.location")

    /// your microphone
    ///
    /// What a page asks to use, in the prompt.permission sentence.
    static let promptKindMicrophone = Word(key: "prompt.kind.microphone")

    /// OK
    ///
    /// Button in the bar that shows what a page says or asks: accepts it.
    static let promptOk = Word(key: "prompt.ok")

    /// %1$@ wants to use %2$@.
    ///
    /// The sentence in the bar a tab shows when a page asks to use something of the device's. %1$@ is the site, as the address field shows it; %2$@ is what it wants: one or more of the prompt.kind strings, joined as a list by the system (in English: “your camera and your microphone”).
    static let promptPermission = Word(key: "prompt.permission")

    /// Don’t Allow
    ///
    /// Button in a tab's prompt: refuses what the page asked for, this time.
    static let promptRefuse = Word(key: "prompt.refuse")

    /// %@ says:
    ///
    /// The first line of the bar a tab shows when a page says something or asks (alert, confirm, prompt). %@ is the site, as the address field shows it; the page's own words follow on the next lines.
    static let promptSays = Word(key: "prompt.says")

    /// Sign in to %@
    ///
    /// The first line of the bar a tab shows when a server asks for a name and a password before it answers (HTTP authentication). %@ is the server, as the address field shows a site: it is who gets what is typed.
    static let promptSignIn = Word(key: "prompt.sign_in")

    /// That name or password was not accepted.
    ///
    /// In the sign-in bar, when the server refused what was sent before and asks again.
    static let promptSignInAgain = Word(key: "prompt.sign_in.again")

    /// Sign In
    ///
    /// Button in the sign-in bar: sends the name and the password to the server that asked.
    static let promptSignInGo = Word(key: "prompt.sign_in.go")

    /// Name
    ///
    /// The sign-in bar's first field: the name to sign in with. Shown in the empty field and read as its label.
    static let promptSignInName = Word(key: "prompt.sign_in.name")

    /// This connection is not private. What you type could be read by others.
    ///
    /// In the sign-in bar, when the server is not reached over https: the name and password travel unprotected.
    static let promptSignInNotPrivate = Word(key: "prompt.sign_in.not_private")

    /// Password
    ///
    /// The sign-in bar's second field. Shown in the empty field and read as its label.
    static let promptSignInPassword = Word(key: "prompt.sign_in.password")

    /// Stop This Page’s Messages
    ///
    /// Button in the bar that shows what a page says, from the page's second message on: this page is shown no more messages until another page loads.
    static let promptSilence = Word(key: "prompt.silence")

    /// Quick window
    ///
    /// What a screen reader calls the bar of a Quick window, the small window a link from another app opens in, apart from the Spaces (101).
    static let quickLabel = Word(key: "quick.label")

    /// Open in %@
    ///
    /// Command (Command-O, on a Mac) and button of a Quick window, the small window a link from another app opens in, apart from the Spaces (101): the page is moved into the Space whose logins it has, as a tab, in front. %@ is the Space's name.
    static let quickOpenIn = Word(key: "quick.open_in")

    /// One rule to a line, written as the public filter lists are.
    ///
    /// Under the heading of the rules page: what a rule is. 'Public filter lists' are the lists ad blockers share, such as EasyList.
    static let rulesAbout = Word(key: "rules.about")

    /// Cancel
    ///
    /// The same button while what is in the field differs from what is saved: closes the page, and what was not saved is gone.
    static let rulesCancel = Word(key: "rules.cancel")

    /// Guard Rules
    ///
    /// The same page as a command in the address field's list (the command bar): chosen, the page opens. No ellipsis: commands there have none.
    static let rulesCommand = Word(key: "rules.command")

    /// Done
    ///
    /// Button that closes the rules page when nothing in it is unsaved.
    static let rulesDone = Word(key: "rules.done")

    /// ||ads.example.com^ refuses everything from ads.example.com.
    ///
    /// Under that: one rule, and what it does. The rule itself (||ads.example.com^) and the site's name are not translated.
    static let rulesExample = Word(key: "rules.example")

    /// example.com##.banner hides what .banner names on example.com.
    ///
    /// Under that: another rule, of the kind that hides part of a page, and what it does. The rule itself (example.com##.banner), the selector (.banner) and the site's name are not translated.
    static let rulesExampleHides = Word(key: "rules.example_hides")

    /// Rules
    ///
    /// Accessibility label of the field on the rules page that holds the rules, one to a line.
    static let rulesField = Word(key: "rules.field")

    /// Rules in force: %ld
    ///
    /// On the rules page, once rules are saved: how many of the lines are rules Guard holds requests against. %ld is the number.
    static let rulesInForce = Word(key: "rules.in_force")

    /// Save
    ///
    /// Button on the rules page: puts the text in the field in the place of the rules there were.
    static let rulesSave = Word(key: "rules.save")

    /// Saved rules hold from the next thing a page asks for. Load a page again to see it without what you blocked or hid.
    ///
    /// Under the Save button: saving loads nothing again. A rule refuses a thing a page would fetch ('blocked') or hides a part of a page ('hid').
    static let rulesSaves = Word(key: "rules.saves")

    /// Your Rules
    ///
    /// Heading of the page where a person writes their own rules for Guard (what the browser refuses to fetch).
    static let rulesTitle = Word(key: "rules.title")

    /// Lines that are not rules Guard can use: %ld
    ///
    /// Under that, when there are any: how many lines are neither blank, nor a comment, nor a rule in force. %ld is the number.
    static let rulesUnused = Word(key: "rules.unused")

    /// Change…
    ///
    /// Button beside 'Searches go to …' on an empty tab: opens the list of search engines.
    static let searchChange = Word(key: "search.change")

    /// Default
    ///
    /// Said of the search engine that searches go to when nobody has chosen another, in the list of search engines at the first run.
    static let searchDefault = Word(key: "search.default")

    /// Searches go to %@.
    ///
    /// On an empty tab, under its hint. %@ is a search engine's own name, such as Ecosia.
    static let searchGoesTo = Word(key: "search.goes_to")

    /// In use
    ///
    /// Said of the search engine that searches go to now, in the list of search engines when it is opened to change it.
    static let searchInUse = Word(key: "search.in_use")

    /// Cancel
    ///
    /// Button that closes the list of search engines without changing where searches go. Not shown at the first run, when one has to be chosen.
    static let searchKeep = Word(key: "search.keep")

    /// Keep %@
    ///
    /// Button under the list of search engines at the first run: leaves searches going to the default engine. %@ is that engine's own name, such as DuckDuckGo.
    static let searchKeepDefault = Word(key: "search.keep_default")

    /// What you type in the address field that is not an address is sent to the search engine you choose. Nothing is sent until you search.
    ///
    /// Under the heading of the list of search engines.
    static let searchQuestionDetail = Word(key: "search.question.detail")

    /// Where should your searches go?
    ///
    /// Heading of the first run's question, and of the same list when it is opened again: the person chooses a search engine.
    static let searchQuestionTitle = Word(key: "search.question.title")

    /// Search with %@
    ///
    /// In the menu of words that are selected in a page: search for those words, in a new tab. %@ is the search engine's own name, such as Ecosia.
    static let selectionSearchWith = Word(key: "selection.search_with")

    /// Open in WebTiger
    ///
    /// A service in the Services menu of other apps on a Mac (108), offered where the text selected there has an address in it: WebTiger opens the address, as a link pressed in another app, or searches for the words. Apple's capitals for a menu item.
    static let servicesOpenShared = Word(key: "services.open_shared")

    /// Search With WebTiger
    ///
    /// A service in the Services menu of other apps on a Mac (108), offered for any text selected there: WebTiger searches for it. Apple's capitals for a menu item, as Safari's 'Search With Google'.
    static let servicesSearchWords = Word(key: "services.search_words")

    /// Share…
    ///
    /// Command in the Mac's File menu, above 'Save as PDF', and in the list under the address field as a command is typed: shows the system's ways of sending the page the window shows to another app (Messages, Mail and the like), with its address and its title.
    static let sharePage = Word(key: "share.page")

    /// Open a Space in ${applicationName}
    ///
    /// What a person can say to Siri, or type in Spotlight, on the iPhone and the iPad, to be asked which Space to show. ${applicationName} is the app's name, which the system puts in: keep it as it is written.
    static let shortcutsPhraseASpace = Word(key: "shortcuts.phrase.a_space")

    /// New tab in ${applicationName}
    ///
    /// What a person can say to Siri, or type in Spotlight, on the iPhone and the iPad, to open a new tab. ${applicationName} is the app's name, which the system puts in: keep it as it is written.
    static let shortcutsPhraseNewTab = Word(key: "shortcuts.phrase.new_tab")

    /// New private window in ${applicationName}
    ///
    /// What a person can say to Siri, or type in Spotlight, on the iPhone and the iPad, to open a private window. ${applicationName} is the app's name, which the system puts in: keep it as it is written.
    static let shortcutsPhrasePrivateWindow = Word(key: "shortcuts.phrase.private_window")

    /// Open ${space} in ${applicationName}
    ///
    /// What a person can say to Siri, or type in Spotlight, on the iPhone and the iPad, to show one of their Spaces. ${space} is the Space's name, which the system puts in. ${applicationName} is the app's name, which the system puts in: keep it as it is written.
    static let shortcutsPhraseSpace = Word(key: "shortcuts.phrase.space")

    /// Asleep
    ///
    /// Said of a tab that has no page loaded now, to a screen reader, with the tab's name: a Site that was closed, or a tab that came back after a quit. Opening it loads it.
    static let sitesAsleep = Word(key: "sites.asleep")

    /// Away
    ///
    /// Said of a Site that is awake and shows a page that is not its home, to a screen reader, with the tab's name.
    static let sitesAway = Word(key: "sites.away")

    /// Keep as Site
    ///
    /// Command (Command-D on a Mac, Control-D with a keyboard on Android; in a tab's own menu on a phone): keep the tab as a Site. A Site stays first in the row, and is put to sleep, not closed, when it is closed.
    static let sitesKeep = Word(key: "sites.keep")

    /// Stop Keeping
    ///
    /// The same command for a tab that is a Site: it becomes a tab like any other again.
    static let sitesLetGo = Word(key: "sites.let_go")

    /// Return to %@
    ///
    /// Command for a Site that has wandered from its home (Shift-Command-H on a Mac, Alt-Home with a keyboard on Android; in the tab's own menu on a phone): its home is loaded in it again. %@ is the name the Site was kept with.
    static let sitesReturn = Word(key: "sites.return")

    /// Return to Site
    ///
    /// The same command in the Mac's menu bar while there is nothing for it to do (the tab in front is no Site, or is at its home): shown grey.
    static let sitesReturnSite = Word(key: "sites.return_site")

    /// Site
    ///
    /// Said of a tab that is kept, to a screen reader, with the tab's name.
    static let sitesSite = Word(key: "sites.site")

    /// Put to Sleep
    ///
    /// Label of the button at the end of a Site's tab, where another tab has Close Tab: the Site's page is closed and the Site stays in the row.
    static let sitesSleep = Word(key: "sites.sleep")

    /// If you choose none, it gets one that no other Space has.
    ///
    /// Under the colours on the page that makes a Space.
    static let spaceAutomaticColour = Word(key: "space.automatic_colour")

    /// Space: %@
    ///
    /// Accessibility name of the button at the start of the strip of tabs that says which Space the window shows, and opens the list of Spaces. %@ is the Space's name.
    static let spaceChip = Word(key: "space.chip")

    /// Colour: %@
    ///
    /// The same heading when a colour is chosen: it names the colour in words, so that it is not told by the colour alone. %@ is the colour's name, such as Blue.
    static let spaceChosenColour = Word(key: "space.chosen_colour")

    /// Clear Data…
    ///
    /// Button on the page that edits a Space, above Delete Space: asks whether to delete everything sites kept on this device in the Space the window shows (cookies, what they stored, caches), which signs the Space out of them.
    static let spaceClear = Word(key: "space.clear")

    /// Cancel
    ///
    /// Choice: leave the Space's data as it is.
    static let spaceClearCancel = Word(key: "space.clear.cancel")

    /// Clear Data
    ///
    /// Choice: clear the Space's data.
    static let spaceClearConfirm = Word(key: "space.clear.confirm")

    /// Everything sites in this Space kept on this device will be deleted, and you’ll be signed out of them. Its tabs, Sites and history stay. This can’t be undone.
    ///
    /// Under the question of whether to clear a Space's data, when no other Space shares its logins.
    static let spaceClearDetail = Word(key: "space.clear.detail")

    /// Everything sites kept on this device in this Space, and in the Spaces that share its logins, will be deleted, and you’ll be signed out of them. Tabs, Sites and history stay. This can’t be undone.
    ///
    /// Under the question of whether to clear a Space's data, when other Spaces share its logins: they are cleared with it.
    static let spaceClearDetailShared = Word(key: "space.clear.detail.shared")

    /// Clear data in “%@”?
    ///
    /// Question asked by the Clear Data button. %@ is the Space's name.
    static let spaceClearTitle = Word(key: "space.clear.title")

    /// Colour
    ///
    /// Heading over the colours to choose among for a Space or a Group, where one is made and where one is edited.
    static let spaceColour = Word(key: "space.colour")

    /// Blue
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourBlue = Word(key: "space.colour.blue")

    /// Green
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourGreen = Word(key: "space.colour.green")

    /// Grey
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourGrey = Word(key: "space.colour.grey")

    /// Orange
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourOrange = Word(key: "space.colour.orange")

    /// Pink
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourPink = Word(key: "space.colour.pink")

    /// Purple
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourPurple = Word(key: "space.colour.purple")

    /// Red
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourRed = Word(key: "space.colour.red")

    /// Teal
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourTeal = Word(key: "space.colour.teal")

    /// Yellow
    ///
    /// Name of a colour a Space can have: read by a screen reader for its swatch, and shown beside the heading when it is chosen.
    static let spaceColourYellow = Word(key: "space.colour.yellow")

    /// Delete Space…
    ///
    /// Button on the page that edits a Space: asks whether to delete the Space the window shows. Not there for the only Space.
    static let spaceDelete = Word(key: "space.delete")

    /// Cancel
    ///
    /// Choice: leave the Space as it is.
    static let spaceDeleteCancel = Word(key: "space.delete.cancel")

    /// Delete Space
    ///
    /// Choice: delete the Space.
    static let spaceDeleteConfirm = Word(key: "space.delete.confirm")

    /// Its tabs, Sites, Groups and Archive will be deleted, with its history and everything you are signed in to in it. This can’t be undone.
    ///
    /// Under the question of whether to delete a Space, when no other Space shares its logins.
    static let spaceDeleteDetail = Word(key: "space.delete.detail")

    /// Its tabs, Sites, Groups and Archive will be deleted. Its history and logins are another Space’s too, and stay. This can’t be undone.
    ///
    /// Under the question of whether to delete a Space, when another Space shares its logins.
    static let spaceDeleteDetailShared = Word(key: "space.delete.detail.shared")

    /// Delete “%@”?
    ///
    /// Question asked by the Delete Space button. %@ is the Space's name.
    static let spaceDeleteTitle = Word(key: "space.delete.title")

    /// Home
    ///
    /// Name shown for the Space the app made itself, until the person gives it a name. A Space is a set of tabs kept apart from the others, such as home and work. Also the name of that Space's shortcut in Android's launcher.
    static let spaceHome = Word(key: "space.home")

    /// Icon
    ///
    /// Heading over the icons to choose among for a Space, where one is made and where one is edited. The icons are emoji.
    static let spaceIcon = Word(key: "space.icon")

    /// Move to Space…
    ///
    /// In a tab's own menu (on a Mac in the File menu, for the tab in front), after 'Move to Group': opens the page that asks which Space the tab is moved to.
    static let spaceMove = Word(key: "space.move")

    /// Cancel
    ///
    /// Button on the page that asks which Space a tab is moved to: back to the window, with nothing moved.
    static let spaceMoveCancel = Word(key: "space.move.cancel")

    /// The tab leaves this Space and goes to the end of the one you choose.
    ///
    /// Under the heading of the page that asks which Space a tab is moved to.
    static let spaceMoveDetail = Word(key: "space.move.detail")

    /// There is no other Space yet.
    ///
    /// On the page that asks which Space a tab is moved to, when the Space the tab is in is the only one.
    static let spaceMoveNone = Word(key: "space.move.none")

    /// Other logins: its page loads again there.
    ///
    /// Under a Space's name on the page that asks which Space a tab is moved to, when that Space is not signed in to sites as the tab's Space is: the tab's page does not go with it, and is loaded anew in that Space when the tab is next looked at.
    static let spaceMoveOtherLogins = Word(key: "space.move.other_logins")

    /// Move to Space
    ///
    /// Heading of the page that asks which Space a tab is moved to.
    static let spaceMoveTitle = Word(key: "space.move.title")

    /// Back
    ///
    /// Button on the page that makes a Space: back to the list of Spaces, with nothing made.
    static let spaceNewBack = Word(key: "space.new.back")

    /// Logins
    ///
    /// Heading over the choice of whose logins a new Space has: its own, or another Space's.
    static let spaceNewLogins = Word(key: "space.new.logins")

    /// Make Space
    ///
    /// Button that makes the new Space and shows it in the window.
    static let spaceNewMake = Word(key: "space.new.make")

    /// Name
    ///
    /// Label of the field for a new Space's name.
    static let spaceNewName = Word(key: "space.new.name")

    /// Its own
    ///
    /// Choice for a new Space: it is signed in to nothing, apart from every other Space.
    static let spaceNewOwn = Word(key: "space.new.own")

    /// Signed out everywhere to begin with. What you sign in to in this Space stays in it.
    ///
    /// Under the choice 'Its own'.
    static let spaceNewOwnDetail = Word(key: "space.new.own.detail")

    /// Share with
    ///
    /// Label of the choice of which Space a new Space shares its logins with.
    static let spaceNewShareWith = Word(key: "space.new.share_with")

    /// The same as another Space
    ///
    /// Choice for a new Space: it is signed in to sites as another Space is.
    static let spaceNewShared = Word(key: "space.new.shared")

    /// Signed in wherever %@ is. The two share history and downloads.
    ///
    /// Under the choice 'The same as another Space'. %@ is the name of the Space whose logins are shared.
    static let spaceNewSharedDetail = Word(key: "space.new.shared.detail")

    /// New Space
    ///
    /// Heading of the page that makes a Space.
    static let spaceNewTitle = Word(key: "space.new.title")

    /// None
    ///
    /// The choice of no colour for a Space or a Group, beside the colours.
    static let spaceNoColour = Word(key: "space.no_colour")

    /// No icon
    ///
    /// Accessibility label of the first choice among a Space's icons: none. The other choices are emoji, which a screen reader names itself.
    static let spaceNoIcon = Word(key: "space.no_icon")

    /// Move Down
    ///
    /// Button on the page that edits a Space: moves the Space one place towards the end of the list of Spaces. Grey for the last.
    static let spaceOrderDown = Word(key: "space.order.down")

    /// Place in the list: %1$d of %2$d
    ///
    /// On the page that edits a Space, over the two buttons that move it: where the Space is in the list of Spaces, counted from one, and how many Spaces there are.
    static let spaceOrderPlace = Word(key: "space.order.place")

    /// Move Up
    ///
    /// Button on the page that edits a Space: moves the Space one place towards the start of the list of Spaces. Grey for the first.
    static let spaceOrderUp = Word(key: "space.order.up")

    /// Save
    ///
    /// Button that gives the Space the name in the field.
    static let spaceRenameSave = Word(key: "space.rename.save")

    /// Edit Space
    ///
    /// Heading of the page that gives a Space another name or colour.
    static let spaceRenameTitle = Word(key: "space.rename.title")

    /// Tidy tabs away
    ///
    /// Heading over the choices of when a Space's tabs are tidied away, on the page that edits a Space.
    static let spaceTidy = Word(key: "space.tidy")

    /// Never
    ///
    /// A choice of when a Space's tabs are tidied away, on the page that edits a Space. Also what the Space is said to have.
    static let spaceTidy0 = Word(key: "space.tidy.0")

    /// After 30 days
    ///
    /// A choice of when a Space's tabs are tidied away, on the page that edits a Space. Also what the Space is said to have.
    static let spaceTidy2592000 = Word(key: "space.tidy.2592000")

    /// After 12 hours
    ///
    /// A choice of when a Space's tabs are tidied away, on the page that edits a Space. Also what the Space is said to have.
    static let spaceTidy43200 = Word(key: "space.tidy.43200")

    /// After a week
    ///
    /// A choice of when a Space's tabs are tidied away, on the page that edits a Space. Also what the Space is said to have.
    static let spaceTidy604800 = Word(key: "space.tidy.604800")

    /// After a day
    ///
    /// A choice of when a Space's tabs are tidied away, on the page that edits a Space. Also what the Space is said to have.
    static let spaceTidy86400 = Word(key: "space.tidy.86400")

    /// Tabs you haven’t looked at for this long go to this Space’s Archive, where you can get them back. Sites and Favourites always stay.
    ///
    /// Under the heading of the choices of when a Space's tabs are tidied away.
    static let spaceTidyDetail = Word(key: "space.tidy.detail")

    /// A Space keeps its tabs apart from the others. Choose one to show it in this window.
    ///
    /// Under the heading of the list of Spaces.
    static let spacesDetail = Word(key: "spaces.detail")

    /// Done
    ///
    /// Button that closes the list of Spaces without changing which is shown.
    static let spacesDone = Word(key: "spaces.done")

    /// New Space…
    ///
    /// Button at the end of the list of Spaces: opens the page that makes one.
    static let spacesNew = Word(key: "spaces.new")

    /// Edit…
    ///
    /// Button in the list of Spaces, beside 'New Space…': opens the page that gives the Space the window shows another name or colour.
    static let spacesRename = Word(key: "spaces.rename")

    /// Shares logins with %@
    ///
    /// Under a Space's name in the list of Spaces, when it is signed in to sites as another Space is. %@ is that other Space's name.
    static let spacesShares = Word(key: "spaces.shares")

    /// Shown
    ///
    /// Said of the Space the window shows now, in the list of Spaces.
    static let spacesShown = Word(key: "spaces.shown")

    /// Spaces
    ///
    /// Heading of the list of Spaces.
    static let spacesTitle = Word(key: "spaces.title")

    /// Close Split
    ///
    /// The same command while the window shows two pages side by side: they are tabs by themselves again, and the window shows the one that was in use. No tab is closed.
    static let splitClose = Word(key: "split.close")

    /// Divider between the pages
    ///
    /// Said to a screen reader of the line between two pages side by side: it can be dragged, and moved a step at a time, to share the width between them.
    static let splitDivider = Word(key: "split.divider")

    /// Divider between pages %1$d and %2$d
    ///
    /// Said to a screen reader of a line between two of three pages side by side: which two pages it is between, counted in the order they are drawn. It can be dragged, and moved a step at a time, to share the width between those two. For example: Divider between pages 2 and 3.
    static let splitDividerBetween = Word(key: "split.divider.between")

    /// %1$d to %2$d
    ///
    /// Said to a screen reader as the value of the line between two pages side by side: how the width is shared between them, in hundredths, the first page as they are drawn first. For example 60 to 40.
    static let splitDividerShares = Word(key: "split.divider.shares")

    /// Page on the Left
    ///
    /// Command (in the Mac's View menu, and in the list under the address field as a command is typed), while the window shows pages side by side: the page drawn on the left of the one in use becomes the one in use, and what is typed next goes to it. Left as the pages are drawn, whichever way the language reads.
    static let splitLeft = Word(key: "split.left")

    /// Split View
    ///
    /// Command (in the Mac's View menu, and in the list under the address field as a command is typed), in a window wide enough for two pages: an empty tab opens beside the page in front, and the window shows the two side by side, each a tab of its own. Typed while two pages are side by side, in a window wide enough for three, it gives them a third.
    static let splitOpen = Word(key: "split.open")

    /// Page on the Right
    ///
    /// The same command for the page drawn on the right of the one in use.
    static let splitRight = Word(key: "split.right")

    /// In Split View
    ///
    /// Said of a tab whose page is shown side by side with another tab's, to a screen reader, with the tab's name: the tab has a small mark of two panes after its name.
    static let splitSaid = Word(key: "split.said")

    /// Command
    ///
    /// At the end of a row of that list which is a command of the window's, found by its words: choosing the row does it.
    static let suggestionsCommand = Word(key: "suggestions.command")

    /// Suggestions
    ///
    /// Accessibility label of the list of places offered under the address field as it is typed in.
    static let suggestionsList = Word(key: "suggestions.list")

    /// Space
    ///
    /// At the end of a row of that list which is a Space, found by its name: choosing the row shows that Space in the window.
    static let suggestionsSpace = Word(key: "suggestions.space")

    /// Switch to Tab
    ///
    /// At the end of a row of that list which is a tab that is already open: choosing the row brings that tab in front instead of loading the page again.
    static let suggestionsSwitchTab = Word(key: "suggestions.switch_tab")

    /// Done
    ///
    /// Button that closes the switcher without changing which tab is in front.
    static let switcherDone = Word(key: "switcher.done")

    /// Tabs: %d
    ///
    /// Accessibility label of a button in the toolbar of a narrow window (a phone's): it opens the switcher, a sheet with every tab of the row. %d is how many tabs the row has; the button itself shows that number alone.
    static let switcherOpen = Word(key: "switcher.open")

    /// Tabs
    ///
    /// Title at the head of the switcher, the sheet on a phone that lists every tab of the row.
    static let switcherTitle = Word(key: "switcher.title")

    /// Type an address or a search above.
    ///
    /// Hint under the heading of an empty tab.
    static let tabEmptyHint = Word(key: "tab.empty.hint")

    /// Where to?
    ///
    /// Heading of a tab that has no page yet.
    static let tabEmptyTitle = Word(key: "tab.empty.title")

    /// Close Tab
    ///
    /// Button on a tab in the strip, and command (Command-W on a Mac): close the tab.
    static let tabsClose = Word(key: "tabs.close")

    /// Tabs
    ///
    /// Accessibility label of the strip of the window's tabs.
    static let tabsList = Word(key: "tabs.list")

    /// Move Tab Down
    ///
    /// The same command with the tabs down the side of the window: the tab changes places with the one below it.
    static let tabsMoveDown = Word(key: "tabs.move.down")

    /// Move Tab Left
    ///
    /// Command for a tab drawn in a row along the top, or a Favourite's tile (in the Mac's Window menu, for the tab in front; in a tab's own menu on a touch screen): the tab changes places with the one on its left. Grey when no tab of its kind is on that side.
    static let tabsMoveLeft = Word(key: "tabs.move.left")

    /// Move Tab Right
    ///
    /// The same command the other way: the tab changes places with the one on its right.
    static let tabsMoveRight = Word(key: "tabs.move.right")

    /// Move Tab Up
    ///
    /// The same command with the tabs down the side of the window: the tab changes places with the one above it.
    static let tabsMoveUp = Word(key: "tabs.move.up")

    /// Move Tab to New Window
    ///
    /// Command in the Mac's File menu, after 'Move to Space…', and in the command bar: the tab in front leaves its window and opens in a window of its own, with its page as it was.
    static let tabsMoveToNewWindow = Word(key: "tabs.move_to_new_window")

    /// New Tab
    ///
    /// Button at the end of the strip of tabs, and command (Command-T on a Mac): open an empty tab. Also a shortcut of the app in Android's launcher (shown when the app's icon is touched and held, or pinned to the home screen): there it should be short, about ten letters.
    static let tabsNew = Word(key: "tabs.new")

    /// Show Next Tab
    ///
    /// Command in the Mac's Window menu (Control-Tab): bring the next tab in the row in front; from the last, the first.
    static let tabsNext = Word(key: "tabs.next")

    /// Show Previous Tab
    ///
    /// Command in the Mac's Window menu (Control-Shift-Tab): bring the tab before in the row in front; from the first, the last.
    static let tabsPrevious = Word(key: "tabs.previous")

    /// Reopen Closed Tab
    ///
    /// Command (Shift-Command-T on a Mac): bring back the tab that was last closed, where it was.
    static let tabsReopen = Word(key: "tabs.reopen")

    /// New Tab
    ///
    /// The name the strip gives a tab that has no page yet.
    static let tabsUntitled = Word(key: "tabs.untitled")

    /// Back
    ///
    /// Button: go back one page.
    static let toolbarBack = Word(key: "toolbar.back")

    /// Forward
    ///
    /// Button: go forward one page.
    static let toolbarForward = Word(key: "toolbar.forward")

    /// Open Location
    ///
    /// Command (Command-L on a Mac): put the keyboard in the address field with the whole address selected.
    static let toolbarOpenLocation = Word(key: "toolbar.open_location")

    /// Reload
    ///
    /// Button: reload the page.
    static let toolbarReload = Word(key: "toolbar.reload")

    /// Stop
    ///
    /// Button: stop loading the page.
    static let toolbarStop = Word(key: "toolbar.stop")

    /// Undo
    ///
    /// Command (Command-Z on a Mac, in the Edit menu; at the top of a tab's or a Group's own menu on a touch screen): undo the newest thing done to arrange the row of tabs, when the app has no words for what that was; and on a Mac the same item when it undoes typing in a field.
    static let undoArrangement = Word(key: "undo.arrangement")

    /// Undo Add to Favourites
    ///
    /// The same command when what it undoes is a tab having been made a Favourite.
    static let undoFavouriteAdded = Word(key: "undo.favourite.added")

    /// Undo Remove from Favourites
    ///
    /// The same command when what it undoes is a Favourite having been made an ordinary Site again.
    static let undoFavouriteRemoved = Word(key: "undo.favourite.removed")

    /// Undo Group Colour
    ///
    /// The same command when what it undoes is a Group having been given another colour.
    static let undoGroupColoured = Word(key: "undo.group.coloured")

    /// Undo New Group
    ///
    /// The same command when what it undoes is a Group having been made.
    static let undoGroupMade = Word(key: "undo.group.made")

    /// Undo Move to Group
    ///
    /// The same command when what it undoes is a tab having been put in a Group, or taken out of one.
    static let undoGroupMoved = Word(key: "undo.group.moved")

    /// Undo Remove Group
    ///
    /// The same command when what it undoes is a Group having been removed.
    static let undoGroupRemoved = Word(key: "undo.group.removed")

    /// Undo Rename Group
    ///
    /// The same command when what it undoes is a Group having been given another name.
    static let undoGroupRenamed = Word(key: "undo.group.renamed")

    /// Undo Move Group
    ///
    /// The same command when what it undoes is a Group having been moved among the Groups.
    static let undoGroupReordered = Word(key: "undo.group.reordered")

    /// Undo Keep as Site
    ///
    /// The same command when what it undoes is a tab having been kept as a Site.
    static let undoSiteKept = Word(key: "undo.site.kept")

    /// Undo Stop Keeping
    ///
    /// The same command when what it undoes is a Site having been let go.
    static let undoSiteLetGo = Word(key: "undo.site.let_go")

    /// Undo Close Split
    ///
    /// The same command when what it undoes is two pages that were side by side having been made tabs by themselves again.
    static let undoSplitEnded = Word(key: "undo.split.ended")

    /// Undo Split View
    ///
    /// The same command when what it undoes is two pages having been put side by side in the window.
    static let undoSplitMade = Word(key: "undo.split.made")

    /// Undo Move Tab
    ///
    /// The same command when what it undoes is a tab having been moved to another place in its row.
    static let undoTabMoved = Word(key: "undo.tab.moved")

    /// Done
    ///
    /// Button that closes the zoom bar.
    static let zoomDone = Word(key: "zoom.done")

    /// Zoom In
    ///
    /// Button in the zoom bar, and the command (Command-plus on a Mac): make the page bigger.
    static let zoomIn = Word(key: "zoom.in")

    /// %ld%%
    ///
    /// The zoom bar's level, in per cent. %ld is the number; %% is a per cent sign.
    static let zoomLevel = Word(key: "zoom.level")

    /// Zoom
    ///
    /// Label of the button, beside the tabs, that opens the zoom bar.
    static let zoomOpen = Word(key: "zoom.open")

    /// Zoom Out
    ///
    /// Button in the zoom bar, and the command (Command-minus on a Mac): make the page smaller.
    static let zoomOut = Word(key: "zoom.out")

    /// Actual Size
    ///
    /// Accessibility label of the zoom bar's level, which puts the page back to 100% when pressed; and the command (Command-0 on a Mac).
    static let zoomReset = Word(key: "zoom.reset")
}

extension Word {
    /// Every key the catalogue has: `Word(named:)` answers for these, and for no other.
    static let keys: Set<String> = [
        "address.insecure",
        "address.label",
        "address.placeholder",
        "address.secure",
        "app.name",
        "archive.clear",
        "archive.clear.cancel",
        "archive.clear.detail",
        "archive.clear.everything",
        "archive.clear.title",
        "archive.done",
        "archive.empty",
        "archive.empty.detail",
        "archive.forget",
        "archive.older",
        "archive.tidied",
        "archive.title",
        "awake.asleep",
        "awake.done",
        "awake.empty",
        "awake.private",
        "awake.sleep_others",
        "awake.title",
        "awake.why.capture",
        "awake.why.download",
        "awake.why.in_sight",
        "awake.why.loading",
        "awake.why.picture",
        "awake.why.question",
        "awake.why.sound",
        "awake.why.typed",
        "awake.why.waiting",
        "catalogue.colours",
        "catalogue.radius",
        "catalogue.size",
        "catalogue.space",
        "catalogue.start_failed",
        "catalogue.state.archive_empty",
        "catalogue.state.archive_list",
        "catalogue.state.awake_empty",
        "catalogue.state.awake_list",
        "catalogue.state.default_browser_question",
        "catalogue.state.doing",
        "catalogue.state.downloads_empty",
        "catalogue.state.downloads_list",
        "catalogue.state.empty",
        "catalogue.state.failed",
        "catalogue.state.failed_certificate",
        "catalogue.state.failed_certificate_warning",
        "catalogue.state.failed_in_the_clear",
        "catalogue.state.favourites",
        "catalogue.state.find",
        "catalogue.state.find_none",
        "catalogue.state.full_screen_notice",
        "catalogue.state.group_edit",
        "catalogue.state.group_new",
        "catalogue.state.groups",
        "catalogue.state.guard_off",
        "catalogue.state.guard_panel_more",
        "catalogue.state.guard_panel_off_site",
        "catalogue.state.guard_panel_on",
        "catalogue.state.guard_panel_private",
        "catalogue.state.history",
        "catalogue.state.history_empty",
        "catalogue.state.history_list",
        "catalogue.state.history_none_found",
        "catalogue.state.import_added",
        "catalogue.state.import_found",
        "catalogue.state.import_refused",
        "catalogue.state.insecure",
        "catalogue.state.link_menu",
        "catalogue.state.links_none",
        "catalogue.state.links_refused",
        "catalogue.state.links_some",
        "catalogue.state.lists_none",
        "catalogue.state.lists_refused",
        "catalogue.state.lists_some",
        "catalogue.state.loading",
        "catalogue.state.long",
        "catalogue.state.permissions_empty",
        "catalogue.state.permissions_list",
        "catalogue.state.picture_link_menu",
        "catalogue.state.picture_menu",
        "catalogue.state.playing",
        "catalogue.state.playing_paused",
        "catalogue.state.preview",
        "catalogue.state.preview_sheet",
        "catalogue.state.prompt",
        "catalogue.state.prompt_alert",
        "catalogue.state.prompt_confirm",
        "catalogue.state.prompt_download",
        "catalogue.state.prompt_sign_in",
        "catalogue.state.prompt_sign_in_again",
        "catalogue.state.prompt_text",
        "catalogue.state.quick_window",
        "catalogue.state.rules_changed",
        "catalogue.state.rules_none",
        "catalogue.state.rules_refused",
        "catalogue.state.rules_saved",
        "catalogue.state.search_change",
        "catalogue.state.search_question",
        "catalogue.state.secure",
        "catalogue.state.sidebar",
        "catalogue.state.sites",
        "catalogue.state.space_move",
        "catalogue.state.space_move_none",
        "catalogue.state.space_move_refused",
        "catalogue.state.spaces",
        "catalogue.state.spaces_gone",
        "catalogue.state.spaces_new",
        "catalogue.state.spaces_new_shared",
        "catalogue.state.spaces_refused",
        "catalogue.state.spaces_rename",
        "catalogue.state.split",
        "catalogue.state.split_new",
        "catalogue.state.split_shared",
        "catalogue.state.split_three",
        "catalogue.state.suggestions",
        "catalogue.state.switcher",
        "catalogue.state.tabs",
        "catalogue.state.waking",
        "catalogue.state.zoom",
        "catalogue.states",
        "catalogue.title",
        "certificate.advanced",
        "certificate.proceed",
        "certificate.warning",
        "certificate.warning.only_if",
        "certificate.warning.title",
        "default_browser.command",
        "default_browser.make",
        "default_browser.not_now",
        "default_browser.question.detail",
        "default_browser.question.title",
        "downloads.active",
        "downloads.clear",
        "downloads.coming",
        "downloads.coming_so_far",
        "downloads.done",
        "downloads.empty",
        "downloads.forget",
        "downloads.older",
        "downloads.open",
        "downloads.open_failed",
        "downloads.stop",
        "downloads.title",
        "edit.redo",
        "error.address.not_web",
        "error.download.cancelled",
        "error.download.disk",
        "error.download.failed",
        "error.download.interrupted",
        "error.download.missing",
        "error.download.network",
        "error.engine.no_private",
        "error.engine.no_profiles",
        "error.engine.unavailable",
        "error.group.change_failed",
        "error.group.colour_unknown",
        "error.group.failed",
        "error.group.name_empty",
        "error.group.too_many",
        "error.group.unknown",
        "error.guard.list_address",
        "error.guard.list_exists",
        "error.guard.list_failed",
        "error.guard.list_not_added",
        "error.guard.list_not_found",
        "error.guard.list_not_secure",
        "error.guard.list_not_text",
        "error.guard.list_too_long",
        "error.guard.list_unreachable",
        "error.guard.lists_full",
        "error.guard.rules_failed",
        "error.guard.rules_too_long",
        "error.import.no_room",
        "error.import.not_made",
        "error.import.not_read",
        "error.import.too_large",
        "error.link_rule.exists",
        "error.link_rule.not_added",
        "error.link_rule.pattern_empty",
        "error.link_rule.pattern_long",
        "error.link_rule.too_many",
        "error.net.connect",
        "error.net.dns",
        "error.net.failed",
        "error.net.https_unavailable",
        "error.net.offline",
        "error.net.timeout",
        "error.net.tls",
        "error.net.tls.date",
        "error.net.tls.name",
        "error.net.tls.untrusted",
        "error.page.renderer_gone",
        "error.portable.malformed",
        "error.portable.newer",
        "error.portable.wrong_format",
        "error.retry",
        "error.site.unknown",
        "error.sound.none",
        "error.space.colour_unknown",
        "error.space.data_kept",
        "error.space.delete_failed",
        "error.space.failed",
        "error.space.icon_unknown",
        "error.space.move_failed",
        "error.space.name_empty",
        "error.space.only",
        "error.space.rename_failed",
        "error.space.too_many",
        "error.space.unknown",
        "error.start.detail",
        "error.start.title",
        "error.system.no_handler",
        "error.tab.unknown",
        "error.tidy.time_unknown",
        "error.title",
        "error.video.none",
        "favourites.add",
        "favourites.favourite",
        "favourites.remove",
        "find.count",
        "find.done",
        "find.field",
        "find.next",
        "find.none",
        "find.open",
        "find.previous",
        "full_screen.leave_back",
        "full_screen.leave_escape",
        "full_screen.notice",
        "group.cancel",
        "group.edit",
        "group.edit.title",
        "group.make",
        "group.name",
        "group.new.title",
        "group.remove",
        "group.said.open",
        "group.said.shut",
        "group.save",
        "group.shut_label",
        "groups.move",
        "groups.new",
        "groups.none",
        "guard.choice.follow",
        "guard.choice.off",
        "guard.choice.on",
        "guard.done",
        "guard.everywhere",
        "guard.lists.open",
        "guard.mark.hint",
        "guard.mark.off",
        "guard.mark.on",
        "guard.more",
        "guard.more.note",
        "guard.off.means",
        "guard.refused",
        "guard.rules.open",
        "guard.says.off.everywhere",
        "guard.says.off.site",
        "guard.says.off.space",
        "guard.says.on",
        "guard.says.on.site",
        "guard.site.follow",
        "guard.site.follow.private",
        "guard.site.turn_off",
        "guard.site.turn_on",
        "guard.space",
        "guard.title",
        "history.clear",
        "history.clear.cancel",
        "history.clear.detail",
        "history.clear.everything",
        "history.clear.hour",
        "history.clear.title",
        "history.clear.today",
        "history.done",
        "history.empty",
        "history.forget",
        "history.none_found",
        "history.older",
        "history.open",
        "history.search",
        "history.title",
        "import.about",
        "import.added",
        "import.apply",
        "import.cancel",
        "import.choose",
        "import.command",
        "import.count.archived",
        "import.count.favourites",
        "import.count.groups",
        "import.count.link_rules",
        "import.count.sites",
        "import.count.spaces",
        "import.count.tabs",
        "import.done",
        "import.found",
        "import.left_out",
        "import.left_out.addresses_refused",
        "import.left_out.archived_over",
        "import.left_out.archived_without_space",
        "import.left_out.favourites_over",
        "import.left_out.groups_flattened",
        "import.left_out.groups_over",
        "import.left_out.groups_unnamed",
        "import.left_out.icons_not_kept",
        "import.left_out.link_rules",
        "import.left_out.other",
        "import.left_out.rows_over",
        "import.left_out.spaces_named_as_one_there_is",
        "import.left_out.spaces_over",
        "import.left_out.tweaks",
        "import.making",
        "import.none",
        "import.reading",
        "import.source.arc",
        "import.source.bookmarks",
        "import.source.brave",
        "import.source.chrome",
        "import.source.edge",
        "import.source.firefox",
        "import.source.safari",
        "import.title",
        "import.unnamed",
        "in_the_clear.proceed",
        "in_the_clear.warning",
        "intents.address",
        "intents.address.parameter",
        "intents.failed",
        "intents.new_tab",
        "intents.private_window",
        "intents.site",
        "intents.site.kind",
        "intents.site.parameter",
        "intents.space",
        "intents.space.kind",
        "intents.space.parameter",
        "layout.side",
        "layout.top",
        "link.cancel",
        "link.copy",
        "link.copy_clean",
        "link.download",
        "link.download_image",
        "link.image_menu",
        "link.menu",
        "link.open_image_new_tab",
        "link.open_link_new_tab",
        "link.open_new_tab",
        "links.about",
        "links.add",
        "links.command",
        "links.done",
        "links.how",
        "links.how.contains",
        "links.how.is",
        "links.none",
        "links.pattern",
        "links.remove",
        "links.remove.named",
        "links.rule.contains",
        "links.rule.is",
        "links.space",
        "links.title",
        "lists.about",
        "lists.add",
        "lists.address",
        "lists.command",
        "lists.done",
        "lists.fetched",
        "lists.fetching",
        "lists.never",
        "lists.none",
        "lists.on",
        "lists.remove",
        "lists.remove.named",
        "lists.title",
        "lists.update",
        "menu.close_window",
        "menu.history",
        "outside.search",
        "page.picture",
        "permissions.clear",
        "permissions.done",
        "permissions.empty",
        "permissions.forget",
        "permissions.kind.camera",
        "permissions.kind.downloads",
        "permissions.kind.location",
        "permissions.kind.microphone",
        "permissions.title",
        "picture_in_picture.command_enter",
        "picture_in_picture.command_leave",
        "playing.command_pause",
        "playing.command_resume",
        "playing.go",
        "playing.pause",
        "playing.play",
        "preview.close",
        "preview.keep",
        "preview.label",
        "print.print",
        "print.save_pdf",
        "private.back",
        "private.chip",
        "private.close",
        "private.hides",
        "private.keeps",
        "private.new",
        "private.row.detail",
        "private.row.open",
        "private.window",
        "prompt.allow",
        "prompt.answer",
        "prompt.cancel",
        "prompt.download",
        "prompt.kind.camera",
        "prompt.kind.location",
        "prompt.kind.microphone",
        "prompt.ok",
        "prompt.permission",
        "prompt.refuse",
        "prompt.says",
        "prompt.sign_in",
        "prompt.sign_in.again",
        "prompt.sign_in.go",
        "prompt.sign_in.name",
        "prompt.sign_in.not_private",
        "prompt.sign_in.password",
        "prompt.silence",
        "quick.label",
        "quick.open_in",
        "rules.about",
        "rules.cancel",
        "rules.command",
        "rules.done",
        "rules.example",
        "rules.example_hides",
        "rules.field",
        "rules.in_force",
        "rules.save",
        "rules.saves",
        "rules.title",
        "rules.unused",
        "search.change",
        "search.default",
        "search.goes_to",
        "search.in_use",
        "search.keep",
        "search.keep_default",
        "search.question.detail",
        "search.question.title",
        "selection.search_with",
        "services.open_shared",
        "services.search_words",
        "share.page",
        "shortcuts.phrase.a_space",
        "shortcuts.phrase.new_tab",
        "shortcuts.phrase.private_window",
        "shortcuts.phrase.space",
        "sites.asleep",
        "sites.away",
        "sites.keep",
        "sites.let_go",
        "sites.return",
        "sites.return_site",
        "sites.site",
        "sites.sleep",
        "space.automatic_colour",
        "space.chip",
        "space.chosen_colour",
        "space.clear",
        "space.clear.cancel",
        "space.clear.confirm",
        "space.clear.detail",
        "space.clear.detail.shared",
        "space.clear.title",
        "space.colour",
        "space.colour.blue",
        "space.colour.green",
        "space.colour.grey",
        "space.colour.orange",
        "space.colour.pink",
        "space.colour.purple",
        "space.colour.red",
        "space.colour.teal",
        "space.colour.yellow",
        "space.delete",
        "space.delete.cancel",
        "space.delete.confirm",
        "space.delete.detail",
        "space.delete.detail.shared",
        "space.delete.title",
        "space.home",
        "space.icon",
        "space.move",
        "space.move.cancel",
        "space.move.detail",
        "space.move.none",
        "space.move.other_logins",
        "space.move.title",
        "space.new.back",
        "space.new.logins",
        "space.new.make",
        "space.new.name",
        "space.new.own",
        "space.new.own.detail",
        "space.new.share_with",
        "space.new.shared",
        "space.new.shared.detail",
        "space.new.title",
        "space.no_colour",
        "space.no_icon",
        "space.order.down",
        "space.order.place",
        "space.order.up",
        "space.rename.save",
        "space.rename.title",
        "space.tidy",
        "space.tidy.0",
        "space.tidy.2592000",
        "space.tidy.43200",
        "space.tidy.604800",
        "space.tidy.86400",
        "space.tidy.detail",
        "spaces.detail",
        "spaces.done",
        "spaces.new",
        "spaces.rename",
        "spaces.shares",
        "spaces.shown",
        "spaces.title",
        "split.close",
        "split.divider",
        "split.divider.between",
        "split.divider.shares",
        "split.left",
        "split.open",
        "split.right",
        "split.said",
        "suggestions.command",
        "suggestions.list",
        "suggestions.space",
        "suggestions.switch_tab",
        "switcher.done",
        "switcher.open",
        "switcher.title",
        "tab.empty.hint",
        "tab.empty.title",
        "tabs.close",
        "tabs.list",
        "tabs.move.down",
        "tabs.move.left",
        "tabs.move.right",
        "tabs.move.up",
        "tabs.move_to_new_window",
        "tabs.new",
        "tabs.next",
        "tabs.previous",
        "tabs.reopen",
        "tabs.untitled",
        "toolbar.back",
        "toolbar.forward",
        "toolbar.open_location",
        "toolbar.reload",
        "toolbar.stop",
        "undo.arrangement",
        "undo.favourite.added",
        "undo.favourite.removed",
        "undo.group.coloured",
        "undo.group.made",
        "undo.group.moved",
        "undo.group.removed",
        "undo.group.renamed",
        "undo.group.reordered",
        "undo.site.kept",
        "undo.site.let_go",
        "undo.split.ended",
        "undo.split.made",
        "undo.tab.moved",
        "zoom.done",
        "zoom.in",
        "zoom.level",
        "zoom.open",
        "zoom.out",
        "zoom.reset",
    ]
}
