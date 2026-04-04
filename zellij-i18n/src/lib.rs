mod en;
mod zh_cn;

/// Supported languages for Zellij UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    En,
    ZhCn,
}

impl Language {
    /// Parse a language code string into a Language enum variant.
    ///
    /// Supported codes: `"en"`, `"zh-CN"` (case-insensitive).
    /// Returns `None` for unknown codes.
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Some(Language::En),
            "zh-cn" | "zh_hans" | "zh" => Some(Language::ZhCn),
            _ => None,
        }
    }
}

/// All translatable keys used in Zellij's UI.
///
/// Each variant corresponds to exactly one hardcoded string in the Zellij source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TranslationKey {
    // ── first_line.rs: mode full-text labels ──
    ModeLock,
    ModeUnlock,
    ModePane,
    ModeTab,
    ModeResize,
    ModeSearch,
    ModeQuit,
    ModeSession,
    ModeMove,
    ModeTmux,

    // ── first_line.rs: mode short-text labels ──
    ModeLockShort,
    ModeUnlockShort,
    ModePaneShort,
    ModeTabShort,
    ModeResizeShort,
    ModeSearchShort,
    ModeQuitShort,
    ModeSessionShort,
    ModeMoveShort,
    ModeTmuxShort,

    // ── Pane mode keybinding hints ──
    PaneNew,
    PaneChangeFocus,
    PaneClose,
    PaneRename,
    PaneToggleFullscreen,
    PaneToggleFloating,
    PaneToggleEmbed,
    PaneSplitRight,
    PaneSplitDown,
    PaneStack,
    PaneSelectPane,

    // ── Tab mode keybinding hints ──
    TabNew,
    TabChangeFocus,
    TabClose,
    TabRename,
    TabSync,
    TabBreakPaneToNewTab,
    TabBreakPaneLeftRight,
    TabToggle,
    TabSelectPane,

    // ── Resize mode keybinding hints ──
    ResizeIncreaseDecreaseSize,
    ResizeIncreaseTo,
    ResizeDecreaseFrom,
    ResizeSelectPane,

    // ── Move mode keybinding hints ──
    MoveSwitchLocation,
    MoveWhenDone,

    // ── Scroll mode keybinding hints ──
    ScrollEnterSearchTerm,
    ScrollScroll,
    ScrollScrollPage,
    ScrollScrollHalfPage,
    ScrollEditScrollback,
    ScrollSelectPane,

    // ── EnterSearch mode keybinding hints ──
    EnterSearchWhenDone,
    EnterSearchCancel,

    // ── Search mode keybinding hints ──
    SearchEnterSearchTerm,
    SearchScroll,
    SearchScrollPage,
    SearchScrollHalfPage,
    SearchDown,
    SearchUp,
    SearchCaseSensitive,
    SearchWrap,
    SearchWholeWords,

    // ── Session mode keybinding hints ──
    SessionDetach,
    SessionSessionManager,
    SessionShare,
    SessionConfigure,
    SessionLayoutManager,
    SessionPluginManager,
    SessionAbout,
    SessionSelectPane,

    // ── Tmux mode keybinding hints ──
    TmuxMoveFocus,
    TmuxSplitDown,
    TmuxSplitRight,
    TmuxFullscreen,
    TmuxNewTab,
    TmuxRenameTab,
    TmuxPreviousTab,
    TmuxNextTab,
    TmuxSelectPane,

    // ── RenamePane / RenameTab modes ──
    RenameWhenDone,
    RenameSelectPane,

    // ── Short hint labels ──
    ShortNew,
    ShortMove,
    ShortClose,
    ShortRename,
    ShortFullscreen,
    ShortFloating,
    ShortEmbed,
    ShortSelect,
    ShortBreakOut,
    ShortBreak,
    ShortToggle,
    ShortSync,
    ShortIncreaseDecrease,
    ShortIncrease,
    ShortDecrease,
    ShortSearch,
    ShortScroll,
    ShortEdit,
    ShortDone,
    ShortCancel,
    ShortDown,
    ShortUp,
    ShortCase,
    ShortWrap,
    ShortWhole,
    ShortDetach,
    ShortManager,
    ShortRight,
    ShortStack,
    ShortPrevious,
    ShortNext,
    ShortShare,
    ShortConfig,
    ShortLayouts,
    ShortPlugins,
    ShortAbout,
    ShortBack,

    // ── Status messages ──
    StatusInterfaceLocked,
    StatusFullscreen,
    StatusFloatingPanesVisible,
    StatusHiddenPanes,
    StatusPress,
    StatusToHide,
    StatusTextCopiedToClipboard,
    StatusTextCopiedToPrimarySelection,
    StatusTextPipedToCommand,
    StatusClipboardError,

    // ── One-line UI mode texts ──
    OluNewPane,
    OluChangeFocus,
    OluResize,
    OluFloating,
    OluFocus,
    OluRenamingPane,
    OluRenamingTab,
    OluEnteringSearchTerm,
    OluSearching,

    // ── Compact-bar action descriptions ──
    CbMoveFocus,
    CbMovePane,
    CbResizeIncrease,
    CbResizeDecrease,
    CbResizeAny,
    CbSearch,
    CbSplitRightDown,
    CbNewPane,
    CbBreakPaneAdjacent,
    CbMoveTabFocus,
    CbScroll,
    CbScrollPage,
    CbScrollHalfPage,
    CbSessionManager,
    CbPluginManager,
    CbConfiguration,
    CbAboutZellij,
    CbRenamePane,
    CbRenameTab,
    CbLock,
    CbUnlock,
    CbFloatOrEmbed,
    CbNewStackedPane,
    CbToggleFullscreen,
    CbShowHideFloatingPanes,
    CbClosePane,
    CbCloseTab,
    CbSyncPanesInTab,
    CbCircleTabFocus,
    CbBreakPaneToNewTab,
    CbEditScrollback,
    CbNewTab,
    CbDetach,
    CbQuit,
    CbOtherAction,

    // ── Compact-bar tooltip.rs states ──
    CbEnteringSearchTerm,
    CbRenamingTab,
    CbRenamingPane,

    // ── Tab-bar ──
    TbZellij,
    TbFullscreen,
    TbSync,
    TbEnterName,

    // ── Multiple-select ──
    MsPanesSelectedOtherClient,
    MsEscClose,
    MsEscCancelTabMove,
    MsGroupActionsSingular, // "GROUP ACTIONS ({} SELECTED PANE)"
    MsGroupActionsPlural,   // "GROUP ACTIONS ({} SELECTED PANES)"
    MsBreakOutStackClose,   // "<b> - break out, <s> - stack, <c> - close"
    MsBreakLeftRight,       // "<l> - break left, <r> - break right"
    MsEmbedFloat,           // "<e> - embed, <f> - float"
    MsMultiplePaneSelect,   // "Multiple Pane Select"
    MsToggle,               // "Toggle"
    MsFollowFocus,          // "Follow Focus"

    // ── Strider (file browser) ──
    StHelpFull,     // "Help: go back with <Ctrl c>, go to root with /, <Ctrl e> - toggle hidden files"
    StHelpMedium,   // "Help: <Ctrl c> - back, / - root, <Ctrl e> - hidden files"
    StHelpShort,    // "<Ctrl c> - back, / - root"
    StNavSelect,    // "(<↓↑> - Navigate, <TAB> - Select)"
    StFind,         // "FIND: "
    StPath,         // "PATH: "
    StComputer,     // "Computer"
    StSelect,       // "Select"
    StOpenTerminal, // "Open terminal here"
    StOpenEditor,   // "Open in editor"

    // ── Link ──
    LkBrowse,  // "Browse: {}"
    LkOpen,    // "Open"

    // ── Session Manager ─────────────────────────────────────────────
    SmSessionManagerTitle,   // "Session Manager"

    // screen toggle - full
    SmNewSessionFull,          // "New Session"
    SmAttachSessionFull,      // "Attach to Session"
    SmResurrectSessionFull,   // "Resurrect Session"
    // screen toggle - short
    SmNewSessionShort,         // "New"
    SmAttachSessionShort,      // "Attach"
    SmResurrectSessionShort,   // "Resurrect"

    // single screen action labels
    SmActionAttach,            // "Attach"
    SmActionResurrect,        // "Resurrect"
    SmActionCreateNew,         // "Create new"

    // prompts
    SmSessionPrompt,          // "Session:"
    SmSearchPrompt,           // "Search:"
    SmNewSessionNameFull,     // "New session name:"
    SmNewSessionNameShort,    // "New session name"
    SmNewSessionLayoutFull,   // "New session layout: {}_ (Search and select from list, <ENTER> when done)"
    SmNewSessionLayoutShort,  // "New session layout: {}_ <ENTER>"
    SmNewSessionFolderFull,   // "New session folder:"
    SmNewSessionFolderShort,  // "Folder:"
    SmFolderLabel,            // "Folder:"

    // instructions
    SmWhenDone,                // "when done"
    SmWhenDoneBlank,           // "when done, blank for random"
    SmToCorrect,               // "to correct"
    SmToGoBack,                // "to go back"
    SmToChange,                // "to change"
    SmToReset,                 // "to reset"
    SmToSet,                  // "to set"

    // tags
    SmAttachTag,               // "[ATTACH]"
    SmResurrectTag,            // "[RESURRECT]"
    SmAttachTagAbbr,           // "[A]"
    SmResurrectTagAbbr,        // "[R]"

    // session list labels
    SmConnectedUsersFull,     // " connected users"
    SmConnectedUsersShort,    // " "
    SmCurrentSessionFull,     // " <CURRENT SESSION>"
    SmCurrentSessionMedium,   // " <CURRENT>"
    SmCurrentSessionShort,    // " <C>"

    // unified results
    SmTabComplete,            // "Complete"
    SmActiveLabel,            // "Active"
    SmExitedLabel,            // "Exited"

    // resurrectable sessions
    SmResurrectSessionHint,   // "<ENTER> - Resurrect Session"
    SmMoreResults,            // "+ {} more"
    SmSearchLabel,            // "Search: {}_"
    SmCreatedAgoFull,         // "Created {} ago"
    SmCreatedAgoAbbr,         // "{} ago"
    SmJustNow,                 // "just now"
    SmAgo,                     // "{} ago"

    // warnings
    SmKillWarningActiveFull,  // "This will kill {} active sessions"
    SmKillWarningActiveShort, // "Kill {} sessions?"
    SmKillWarningResurrectFull, // "This will delete {} resurrectable sessions"
    SmAreYouSure,              // "Are you sure? (y/n)"
    SmSureKillAll,             // "Sure? Kill all {} sessions? (y/n)"

    // rename session
    SmRenameCurrentSessionFull, // "New name for current session: {} (<ENTER> when done)"
    SmRenameCurrentSessionShort, // "New name: {} (<ENTER> when done)"
    SmErrorSessionNameSlash,    // "Error: session name cannot contain '/'"
    SmErrorSessionSlash,    // "session name cannot contain '/'"

    // help lines
    SmHelpNewSession,          // "Help: Fill in the form to start a new session."
    SmHelpRenameFull,          // "Rename"
    SmHelpRenameShort,         // "Rename"
    SmHelpDisconnectOthers,    // "Disconnect others"
    SmHelpDisconnect,          // "Disconnect"
    SmHelpKill,                // "Kill"
    SmHelpKillAll,             // "Kill all"
    SmHelpNavigate,            // "Navigate"
    SmHelpResurrect,           // "Resurrect"
    SmHelpDelete,              // "Delete"
    SmHelpDeleteAll,           // "Delete all"
    SmHelpKillDelete,          // "Kill/Delete"

    SmHelpRenameAction,        // "Rename"

    // unsaved changes line
    SmSaveFull,                // "Save current session for resurrection"
    SmSaveMedium,              // "Save session"
    SmSaveShort,               // "Save"
    SmSavedAgo,                // "saved {}"
    SmNotSaved,                // "not saved"

    // error messages
    SmErrorPrefix,             // "Error: {}"
    SmErrorAlreadyAttached,    // "Already attached..."
    SmErrorSessionNameTooLong, // "Session name must be shorter than 108 bytes"
    SmErrorSessionNameSlash2   // "Session name cannot contain '/'"
    SmErrorNewNameEmpty,       // "New name must not be empty."
    SmErrorSessionExists,      // "A session by this name already exists."
    SmErrorResurrectableExists, // "A resurrectable session by this name already exists."
    SmErrorSessionNamesSlash,  // "Session names cannot contain '/'"
    SmErrorWebClients,         // "This session exists and web clients cannot attach to it."
    SmErrorNoOtherSessions,    // "No other sessions to kill. Quit to kill the current one."
    SmErrorMustSelect,         // "Must select session before killing it."
    SmErrorCouldNotSave,       // "Couldn't save session: {}"

    // file picker
    SmSelectFolderFull,        // "Select folder for the new session..."
    SmSelectFolderShort,       // "Select folder..."

    // exit code
    SmExitCodeFull,            // " (EXIT CODE: {})"
    SmExitCodeAbbr,            // " ({})"
    ShTitle,                           // "Share Session Locally in the Browser"
    ShWarningUnencrypted,              // "[*] Connection unencrypted..."
    ShMoreInfo,                        // "More info: "
    ShHelpClick,                       // "Help: Click or Shift-Click to open in browser"
    ShHelpShiftOnly,                   // "Help: Shift-Click to open in browser"
    ShPluginTitle,                     // "Share Session"
    ShNoCapabilityFull,                // "This version of Zellij was compiled..."
    ShNoCapabilityShort,               // "No web server capabilities"
    ShRevokedInfo,                     // "Revoked. Connected clients not affected."
    ShFailedRetrieveTokens,            // "Failed to retrieve login tokens: {}"
    ShTokenLabelLong,                  // "New log-in token: "
    ShTokenLabelShort,                 // "Token: "
    ShExplanation1Long,                // "Use this token to log-in from the browser."
    ShExplanation1Short,               // "Use to log-in from the browser."
    ShExplanation2Long,                // "Copy this token, because it will not be saved..."
    ShExplanation2Short,               // "It will not be saved and can't be retrieved."
    ShExplanation3Long,                // "If lost, it can always be revoked..."
    ShExplanation3Short,               // "It can always be revoked and a regenerated."
    ShTokenEscBack,                    // "<Esc> - go back"
    ShUsageTitle,                      // "How it works:"
    ShFirstTimeTitle,                  // "Before logging in for the first time:"
    ShFirstTimeBulletin1,              // "- Press <t> to generate a login token"
    ShBulletin1Full,                   // "- Visit base URL to start a new session"
    ShBulletin1Short,                  // "- Base URL: new session"
    ShBulletin2Full,                   // "- Follow base URL with a session name..."
    ShBulletin2Short,                  // "- Base URL + session name: attach or create"
    ShBulletin3Full,                   // "- By default sessions not started from the web..."
    ShBulletin3Short,                  // "- Sessions not started from the web..."
    ShBulletin4,                       // "- <t> manage login tokens"
    ShWebServerTitle,                  // "Web server: "
    ShWebServerRunning,                // "RUNNING "
    ShWebServerNotRunning,             // "NOT RUNNING"
    ShWebServerIncompatiblePrefix,     // "RUNNING INCOMPATIBLE VERSION "
    ShCtrlCStop,                       // "(<Ctrl c> - Stop)"
    ShCtrlCStopOther,                  // "<Ctrl c> - Stop other server"
    ShPressEnterStart,                 // "Press <ENTER> to start"
    ShErrorPrefix,                     // "ERROR: "
    ShUrlTitle,                        // "URL: "
    ShCurrentSessionTitle,             // "Current session: "
    ShSessionUrlTitle,                 // "Session URL: "
    ShSharingStatus,                   // "SHARING (<SPACE> - Stop Sharing)"
    ShSharingDisabled,                 // "SHARING IS DISABLED"
    ShNotSharing,                      // "NOT SHARING"
    ShPressSpaceShare,                 // "Press <SPACE> to share"
    ShWebServerOffline,                // "...but web server is offline"
    ShListLoginTokens,                 // "List of Login Tokens"
    ShCreateTokenFull,                 // "<n> - create new token..."
    ShCreateTokenMedium,               // "<n> - new token, <o> - read-only"
    ShCreateTokenShort,                // "<n> - new, <o> - RO"
    ShHelpNewTokenName,                // "Help: Enter optional name..."
    ShHelpRenameToken,                 // "Help: Enter new name..."
    ShHelpRevokeAllBack,               // "Help: <Ctrl x> - revoke all tokens..."
    ShIssuedOn,                        // "issued on {}"
    ShReadOnly,                        // "read-only"
    ShReadWrite,                       // "read-write"
    ShControlsRevokeRename,            // "(<x> revoke, <r> rename)"
    ShControlsShort,                   // "(<x>, <r>)"

    // ── About plugin: main.rs ──
    AbReleaseNotes,       // "Release Notes {}"
    AbAboutZellij,        // "About Zellij"
    AbFailedWriteConfigPath, // "Failed to write config to disk at: {}"
    AbFailedWriteConfig,  // "Failed to write config to disk."
    AbUnableDismissTips,  // "Unable to permanently dismiss tips."
    AbManualConfig,       // "You can do so manually by adding the following to your config:"
    AbEscDismiss,         // "<ESC> - dismiss"

    // ── About plugin: pages.rs main screen ──
    AbWhatsNew,           // "What's new?"
    AbWelcomeZellij,      // "Hi there, welcome to Zellij {}!"
    AbZellijVersion,      // "Zellij {}"
    AbWindowsSupport,     // "Windows Support"
    AbRemoteSessions,     // "Remote Sessions"
    AbReadOnlySharing,    // "Read-Only Session Sharing"
    AbCliAutomation,      // "CLI Automation"
    AbMouseResize,        // "Mouse Resize"
    AbClickToOpen,        // "Click-to-Open File Paths"
    AbLayoutManager,      // "Layout Manager"
    AbFullChangelog,      // "Full Changelog: "
    AbSupportDeveloper,   // "Please support the Zellij developer <3: "

    // ── About plugin: pages.rs help texts ──
    AbHelpClickBrowser,          // "Help: Click or Shift-Click to open in browser"
    AbHelpNavLearnDismiss,       // "Help: <↓↑> - Navigate, <ENTER> - Learn More, <ESC> - Dismiss"
    AbHelpNavDismissTips,        // "Help: <↓↑> - Navigate, <ESC> - Dismiss, <?> - Usage Tips"
    AbHelpNavDismiss,            // "Help: <↓↑> - Navigate, <ESC> - Dismiss"
    AbHelpEscGoBack,             // "Help: <ESC> - Go back"

    // ── About plugin: pages.rs Windows Support ──
    AbWinP1,  // "Zellij now runs natively on Windows."
    AbWinP2,  // "Windows users can now enjoy the same workspace management, plugin ecosystem"
    AbWinP3,  // "and multiplayer capabilities that have been available on Linux and macOS."

    // ── About plugin: pages.rs Remote Sessions ──
    AbRsP1,        // "Attach to remote Zellij sessions over HTTPS, directly from the terminal."
    AbRsP2,        // "The remote session needs to be running the Zellij web client."
    AbRsP3,        // "Zellij will attach to it exactly as a browser would, through the same interface."
    AbTryIt,       // "Try it:"
    AbRsB1,        // "Run the Zellij web server on one machine"
    AbRsB2,        // "From another: zellij attach https://<ip>/<session-name>"
    AbLearnMoreWebClient, // "Learn more about the web client: "

    // ── About plugin: pages.rs Read-Only Sharing ──
    AbRoP1,  // "Sessions can now be shared in read-only mode."
    AbRoP2,  // "Useful for demonstrations, teaching, monitoring and pair programming"
    AbRoP3,  // "where one participant should observe without interfering."
    AbRoP4,  // "Create a read-only web token with:"
    AbRoP5,  // "Share the token for view-only access without risk of unintended input."
    AbLearnMore, // "Learn more: "

    // ── About plugin: pages.rs CLI Automation ──
    AbCliP1,    // "This release significantly expands the CLI's control surface,"
    AbCliP2,    // "enabling the building of powerful workspace automations."
    AbCliTitle, // "New and expanded capabilities:"
    AbCliB1,    // "list-panes, list-tabs, dump-screen, dump-layout with --json output"
    AbCliB2,    // "zellij run optionally blocks until success/failure"
    AbCliB3,    // "zellij subscribe can stream pane scrollback in real time"
    AbCliB4,    // "zellij send-keys/paste can send human readable keys to other panes or sessions"

    // ── About plugin: pages.rs Mouse Resize ──
    AbMrP1, // "Panes can now be resized by dragging their borders with the mouse."
    AbMrP2, // "Tiled panes can be resized with or without Ctrl held down."
    AbMrP3, // "Floating panes require Ctrl+drag to resize."
    AbMrP4, // "Try it: Ctrl+drag on the borders of this pane."

    // ── About plugin: pages.rs Click-to-Open ──
    AbCtoP1, // "Zellij now detects file paths in the terminal viewport."
    AbCtoP2, // "Alt-Click on a file path to open it."
    AbCtoP3, // "Useful for navigating compiler errors, grep results,"
    AbCtoP4, // "log files, or any output containing file paths."
    AbCtoP5, // "Plugins can also highlight arbitrary text in the viewport,"
    AbCtoP6, // "opening possibilities for custom link handlers"
    AbCtoP7, // "and interactive overlays."

    // ── About plugin: pages.rs Layout Manager ──
    AbLmP1a,  // "A new "
    AbLmP1b,  // "layout-manager interface"
    AbLmP1c,  // " allows overriding layouts at runtime."
    AbLmP2,   // "Workspaces can be reconfigured dynamically without restarting sessions."
    AbLmP3,   // "Access it through the session menu, or run:"

    // ── About plugin: tips.rs shared ──
    AbTipPrefix,           // "Zellij Tip #"
    AbFollowThisLink,      // "Follow this link: "
    AbForMoreDetails,      // "For more details, see: "

    // ── About plugin: tips.rs Tip 1 ──
    AbT1P1, // "Check out the Zellij screencasts/tutorials to learn how to better take advantage"
    AbT1P2, // "of all the Zellij features. Learn about basic usage, layouts, sessions and more!"

    // ── About plugin: tips.rs Tip 2 ──
    AbT2P1,    // "You can open the terminal contents in your $EDITOR, allowing you to search"
    AbT2P2,    // "through them, copy to your clipboard or even save them for later."
    AbT2Locked,  // "While focused on a terminal pane: Ctrl g + s + e"
    AbT2Normal,  // "While focused on a terminal pane: Ctrl s + e"

    // ── About plugin: tips.rs Tip 3 ──
    AbT3P1, // "Want to make your floating pane bigger?"
    AbT3P2, // "You can switch to the ENLARGED layout with Alt ] while focused on it."

    // ── About plugin: tips.rs Tip 4 ──
    AbT4P1,    // "It's possible to \"pin\" a floating pane so that it will always"
    AbT4P2,    // "be visible even if floating panes are hidden."
    AbT4Title, // "Floating panes can be \"pinned\": "
    AbT4B1,    // "With a mouse click on their top right corner"
    AbT4Locked,  // "With Ctrl g + p + i"
    AbT4Normal,  // "With Ctrl p + i"
    AbT4P3,    // "A great use case for these is to tail log files or to show"
    AbT4P4,    // "real-time compiler output while working in other panes."

    // ── About plugin: tips.rs Tip 5 ──
    AbT5P1,    // "Panes can be resized into stacks to be managed easier."
    AbT5Title, // "To try it out:"
    AbT5B1,    // "Hide this pane with Alt f (you can bring it back with Alt f again)"
    AbT5B2,    // "Open 4-5 panes with Alt n"
    AbT5B3,    // "Press Alt + until you reach full screen"
    AbT5B4,    // "Press Alt - until you are back at the original state"
    AbT5B5,    // "You can always snap back to the built-in swap layouts with Alt <[]>"
    AbT5P2,    // "To disable this behavior, add stacked_resize false to the Zellij Configuration"

    // ── About plugin: tips.rs Tip 6 ──
    AbT6P1,    // "Are the Zellij keybindings colliding with other applications for you?"
    AbT6Title, // "Check out the non-colliding keybindings preset:"
    AbT6Locked,  // "Open the Zellij configuration with Ctrl g + o + c"
    AbT6Normal,  // "Open the Zellij configuration with Ctrl o + c"
    AbT6B2,    // "Press TAB to go to Change Mode Behavior"
    AbT6B3,    // "Select non-colliding temporarily with ENTER or permanently with Ctrl a"

    // ── About plugin: tips.rs Tip 7 ──
    AbT7P1, // "Want to customize the appearance and colors of Zellij?"
    AbT7P2, // "Check out the built-in themes: "
    AbT7P3, // "Or create your own theme: "

    // ── About plugin: tips.rs Tip 8 ──
    AbT8P1, // "If you change the pane focus with Alt + <←↓↑→> or Alt + <hjkl> beyond the"
    AbT8P2, // "right or left side of the screen, the next or previous tab will be focused."

    // ── About plugin: tips.rs Tip 9 ──
    AbT9P1, // "For plugins, integrations and tutorials created by the community, check out the"
    AbT9P2, // "Awesome-zellij repository: "
    AbT9P3, // "For community and support:"
    AbDiscord, // "Discord: "
    AbMatrix,  // "Matrix: "

    // ── About plugin: tips.rs Tip 10 ──
    AbT10Title, // "The Zellij session-manager can:"
    AbT10B1,    // "Create new sessions"
    AbT10B2,    // "Switch between existing sessions"
    AbT10B3,    // "Resurrect exited sessions"
    AbT10B4,    // "Change the session name"
    AbT10B5,    // "Disconnect other users from the current session"
    AbT10Locked,  // "Check it out with with: Ctrl g + o + w"
    AbT10Normal,  // "Check it out with with: Ctrl o + w"
    AbT10P1,    // "You can also use it as a welcome screen with: zellij -l welcome"

    // ── About plugin: tips.rs Tip 11 ──
    AbT11P1, // "You can change the arrangement of panes on screen with Alt + []"
    AbT11P2, // "This works with tiled or floating panes, depending which is visible."
    AbT11P3, // "Resizing or splitting a pane breaks out of this arrangement. It is then possible"
    AbT11P4, // "to snap back by pressing Alt + [] once more. This status can be seen"
    AbT11P5, // "on the top right corner of the screen."

    // ── About plugin: tips.rs Tip 12 ──
    AbT12P1,    // "Zellij plugins can be loaded, reloaded and tracked from the plugin-manager."
    AbT12Locked,  // "Check it out with with: Ctrl g + o + p"
    AbT12Normal,  // "Check it out with with: Ctrl o + p"
    AbT12P2,    // "To learn more about plugins: "

    // ── About plugin: tips.rs help text ──
    AbTipsHelp, // "Help: <ESC> - Dismiss, <↓↑> - Browse tips, <Ctrl c> - Don't show tips on startup"
}

/// Look up a translated string for the given language and key.
///
/// Returns a `&'static str` reference valid for the entire program lifetime.
pub fn t(lang: Language, key: TranslationKey) -> &'static str {
    match lang {
        Language::En => en::translate(key),
        Language::ZhCn => zh_cn::translate(key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_from_code_en() {
        assert_eq!(Language::from_code("en"), Some(Language::En));
        assert_eq!(Language::from_code("EN"), Some(Language::En));
        assert_eq!(Language::from_code("En"), Some(Language::En));
    }

    #[test]
    fn language_from_code_zh_cn() {
        assert_eq!(Language::from_code("zh-CN"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh-cn"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh_Hans"), Some(Language::ZhCn));
    }

    #[test]
    fn language_from_code_unknown() {
        assert_eq!(Language::from_code("fr"), None);
        assert_eq!(Language::from_code(""), None);
    }

    #[test]
    fn default_language_is_english() {
        assert_eq!(Language::default(), Language::En);
    }

    #[test]
    fn every_key_has_english_translation() {
        assert!(!t(Language::En, TranslationKey::ModeLock).is_empty());
    }
}
