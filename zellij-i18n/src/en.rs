//! English translations — these must match EXACTLY the hardcoded strings
//! currently found in the Zellij source code.

use crate::TranslationKey;

pub fn translate(key: TranslationKey) -> &'static str {
    match key {
        // ── first_line.rs: mode full-text labels ──────────────────────────
        TranslationKey::ModeLock => "LOCK",
        TranslationKey::ModeUnlock => "UNLOCK",
        TranslationKey::ModePane => "PANE",
        TranslationKey::ModeTab => "TAB",
        TranslationKey::ModeResize => "RESIZE",
        TranslationKey::ModeSearch => "SEARCH",
        TranslationKey::ModeQuit => "QUIT",
        TranslationKey::ModeSession => "SESSION",
        TranslationKey::ModeMove => "MOVE",
        TranslationKey::ModeTmux => "TMUX",

        // ── first_line.rs: mode short-text labels ─────────────────────────
        TranslationKey::ModeLockShort => "Lo",
        TranslationKey::ModeUnlockShort => "Un",
        TranslationKey::ModePaneShort => "Pa",
        TranslationKey::ModeTabShort => "Ta",
        TranslationKey::ModeResizeShort => "Re",
        TranslationKey::ModeSearchShort => "Se",
        TranslationKey::ModeQuitShort => "Qu",
        TranslationKey::ModeSessionShort => "Se",
        TranslationKey::ModeMoveShort => "Mo",
        TranslationKey::ModeTmuxShort => "Tm",

        // ── Pane mode keybinding hints (second_line.rs / one_line_ui.rs) ───
        TranslationKey::PaneNew => "New",
        TranslationKey::PaneChangeFocus => "Change Focus",
        TranslationKey::PaneClose => "Close",
        TranslationKey::PaneRename => "Rename",
        TranslationKey::PaneToggleFullscreen => "Toggle Fullscreen",
        TranslationKey::PaneToggleFloating => "Toggle Floating",
        TranslationKey::PaneToggleEmbed => "Toggle Embed",
        TranslationKey::PaneSplitRight => "Split Right",
        TranslationKey::PaneSplitDown => "Split Down",
        TranslationKey::PaneStack => "Stack",
        TranslationKey::PaneSelectPane => "Select pane",

        // ── Tab mode keybinding hints ──────────────────────────────────────
        TranslationKey::TabNew => "New",
        TranslationKey::TabChangeFocus => "Change focus",
        TranslationKey::TabClose => "Close",
        TranslationKey::TabRename => "Rename",
        TranslationKey::TabSync => "Sync",
        TranslationKey::TabBreakPaneToNewTab => "Break pane to new tab",
        TranslationKey::TabBreakPaneLeftRight => "Break pane left/right",
        TranslationKey::TabToggle => "Toggle",
        TranslationKey::TabSelectPane => "Select pane",

        // ── Resize mode keybinding hints ───────────────────────────────────
        TranslationKey::ResizeIncreaseDecreaseSize => "Increase/Decrease size",
        TranslationKey::ResizeIncreaseTo => "Increase to",
        TranslationKey::ResizeDecreaseFrom => "Decrease from",
        TranslationKey::ResizeSelectPane => "Select pane",

        // ── Move mode keybinding hints ─────────────────────────────────────
        TranslationKey::MoveSwitchLocation => "Switch Location",
        TranslationKey::MoveWhenDone => "When done",

        // ── Scroll mode keybinding hints ───────────────────────────────────
        TranslationKey::ScrollEnterSearchTerm => "Enter search term",
        TranslationKey::ScrollScroll => "Scroll",
        TranslationKey::ScrollScrollPage => "Scroll page",
        TranslationKey::ScrollScrollHalfPage => "Scroll half page",
        TranslationKey::ScrollEditScrollback => "Edit scrollback in default editor",
        TranslationKey::ScrollSelectPane => "Select pane",

        // ── EnterSearch mode keybinding hints ──────────────────────────────
        TranslationKey::EnterSearchWhenDone => "When done",
        TranslationKey::EnterSearchCancel => "Cancel",

        // ── Search mode keybinding hints ───────────────────────────────────
        TranslationKey::SearchEnterSearchTerm => "Enter Search term",
        TranslationKey::SearchScroll => "Scroll",
        TranslationKey::SearchScrollPage => "Scroll page",
        TranslationKey::SearchScrollHalfPage => "Scroll half page",
        TranslationKey::SearchDown => "Search down",
        TranslationKey::SearchUp => "Search up",
        TranslationKey::SearchCaseSensitive => "Case sensitive",
        TranslationKey::SearchWrap => "Wrap",
        TranslationKey::SearchWholeWords => "Whole words",

        // ── Session mode keybinding hints ──────────────────────────────────
        TranslationKey::SessionDetach => "Detach",
        TranslationKey::SessionSessionManager => "Session Manager",
        TranslationKey::SessionShare => "Share",
        TranslationKey::SessionConfigure => "Configure",
        TranslationKey::SessionLayoutManager => "Layout Manager",
        TranslationKey::SessionPluginManager => "Plugin Manager",
        TranslationKey::SessionAbout => "About",
        TranslationKey::SessionSelectPane => "Select pane",

        // ── Tmux mode keybinding hints ─────────────────────────────────────
        TranslationKey::TmuxMoveFocus => "Move focus",
        TranslationKey::TmuxSplitDown => "Split down",
        TranslationKey::TmuxSplitRight => "Split right",
        TranslationKey::TmuxFullscreen => "Fullscreen",
        TranslationKey::TmuxNewTab => "New tab",
        TranslationKey::TmuxRenameTab => "Rename tab",
        TranslationKey::TmuxPreviousTab => "Previous Tab",
        TranslationKey::TmuxNextTab => "Next Tab",
        TranslationKey::TmuxSelectPane => "Select pane",

        // ── RenamePane / RenameTab modes ───────────────────────────────────
        TranslationKey::RenameWhenDone => "When done",
        TranslationKey::RenameSelectPane => "Select pane",

        // ── Short hint labels ──────────────────────────────────────────────
        TranslationKey::ShortNew => "New",
        TranslationKey::ShortMove => "Move",
        TranslationKey::ShortClose => "Close",
        TranslationKey::ShortRename => "Rename",
        TranslationKey::ShortFullscreen => "Fullscreen",
        TranslationKey::ShortFloating => "Floating",
        TranslationKey::ShortEmbed => "Embed",
        TranslationKey::ShortSelect => "Select",
        TranslationKey::ShortBreakOut => "Break out",
        TranslationKey::ShortBreak => "Break",
        TranslationKey::ShortToggle => "Toggle",
        TranslationKey::ShortSync => "Sync",
        TranslationKey::ShortIncreaseDecrease => "Increase/Decrease",
        TranslationKey::ShortIncrease => "Increase",
        TranslationKey::ShortDecrease => "Decrease",
        TranslationKey::ShortSearch => "Search",
        TranslationKey::ShortScroll => "Scroll",
        TranslationKey::ShortEdit => "Edit",
        TranslationKey::ShortDone => "Done",
        TranslationKey::ShortCancel => "Cancel",
        TranslationKey::ShortDown => "Down",
        TranslationKey::ShortUp => "Up",
        TranslationKey::ShortCase => "Case",
        TranslationKey::ShortWrap => "Wrap",
        TranslationKey::ShortWhole => "Whole",
        TranslationKey::ShortDetach => "Detach",
        TranslationKey::ShortManager => "Manager",
        TranslationKey::ShortRight => "Right",
        TranslationKey::ShortStack => "Stack",
        TranslationKey::ShortPrevious => "Previous",
        TranslationKey::ShortNext => "Next",
        TranslationKey::ShortShare => "Share",
        TranslationKey::ShortConfig => "Config",
        TranslationKey::ShortLayouts => "Layouts",
        TranslationKey::ShortPlugins => "Plugins",
        TranslationKey::ShortAbout => "About",
        TranslationKey::ShortBack => "Back",

        // ── Status messages ────────────────────────────────────────────────
        TranslationKey::StatusInterfaceLocked => " -- INTERFACE LOCKED -- ",
        TranslationKey::StatusFullscreen => "FULLSCREEN",
        TranslationKey::StatusFloatingPanesVisible => "FLOATING PANES VISIBLE",
        TranslationKey::StatusHiddenPanes => " hidden panes",
        TranslationKey::StatusPress => "Press ",
        TranslationKey::StatusToHide => "to hide.",
        TranslationKey::StatusTextCopiedToClipboard => "Text copied to system clipboard",
        TranslationKey::StatusTextCopiedToPrimarySelection => "Text copied to system primary selection",
        TranslationKey::StatusTextPipedToCommand => "Text piped to external command",
        TranslationKey::StatusClipboardError => " Error using the system clipboard.",

        // ── One-line UI mode texts ─────────────────────────────────────────
        TranslationKey::OluNewPane => "New Pane",
        TranslationKey::OluChangeFocus => "Change Focus",
        TranslationKey::OluResize => "Resize",
        TranslationKey::OluFloating => "Floating",
        TranslationKey::OluFocus => "Focus",
        TranslationKey::OluRenamingPane => "RENAMING PANE",
        TranslationKey::OluRenamingTab => "RENAMING TAB",
        TranslationKey::OluEnteringSearchTerm => "ENTERING SEARCH TERM",
        TranslationKey::OluSearching => "SEARCHING",

        // ── Compact-bar action descriptions ────────────────────────────────
        TranslationKey::CbMoveFocus => "Move focus",
        TranslationKey::CbMovePane => "Move pane",
        TranslationKey::CbResizeIncrease => "Increase size in direction",
        TranslationKey::CbResizeDecrease => "Decrease size in direction",
        TranslationKey::CbResizeAny => "Increase or decrease size",
        TranslationKey::CbSearch => "Search",
        TranslationKey::CbSplitRightDown => "Split right/down",
        TranslationKey::CbNewPane => "New pane",
        TranslationKey::CbBreakPaneAdjacent => "Break pane to adjacent tab",
        TranslationKey::CbMoveTabFocus => "Move tab focus",
        TranslationKey::CbScroll => "Scroll",
        TranslationKey::CbScrollPage => "Scroll page",
        TranslationKey::CbScrollHalfPage => "Scroll half Page",
        TranslationKey::CbSessionManager => "Session manager",
        TranslationKey::CbPluginManager => "Plugin manager",
        TranslationKey::CbConfiguration => "Configuration",
        TranslationKey::CbAboutZellij => "About Zellij",
        TranslationKey::CbRenamePane => "Rename pane",
        TranslationKey::CbRenameTab => "Rename tab",
        TranslationKey::CbLock => "Lock",
        TranslationKey::CbUnlock => "Unlock",
        TranslationKey::CbFloatOrEmbed => "Float or embed",
        TranslationKey::CbNewStackedPane => "New stacked pane",
        TranslationKey::CbToggleFullscreen => "Toggle fullscreen",
        TranslationKey::CbShowHideFloatingPanes => "Show/hide floating panes",
        TranslationKey::CbClosePane => "Close pane",
        TranslationKey::CbCloseTab => "Close tab",
        TranslationKey::CbSyncPanesInTab => "Sync panes in tab",
        TranslationKey::CbCircleTabFocus => "Circle tab focus",
        TranslationKey::CbBreakPaneToNewTab => "Break pane to new tab",
        TranslationKey::CbEditScrollback => "Open pane scrollback in editor",
        TranslationKey::CbNewTab => "New tab",
        TranslationKey::CbDetach => "Detach",
        TranslationKey::CbQuit => "Quit",
        TranslationKey::CbOtherAction => "Other action",

        // ── Compact-bar tooltip.rs (EnterSearch/RenameTab/RenamePane) ──────
        TranslationKey::CbEnteringSearchTerm => "Entering search term...",
        TranslationKey::CbRenamingTab => "Renaming tab...",
        TranslationKey::CbRenamingPane => "Renaming pane...",

        // ── Tab-bar ────────────────────────────────────────────────────────
        TranslationKey::TbZellij => " Zellij ",
        TranslationKey::TbFullscreen => " (FULLSCREEN)",
        TranslationKey::TbSync => " (SYNC)",
        TranslationKey::TbEnterName => "Enter name...",

        // ── Multiple-select ───────────────────────────────────────────────
        TranslationKey::MsPanesSelectedOtherClient => "PANES SELECTED FOR OTHER CLIENT",
        TranslationKey::MsEscClose => "<ESC> - close",
        TranslationKey::MsEscCancelTabMove => "<ESC> - cancel, <TAB> - move",
        TranslationKey::MsGroupActionsSingular => "GROUP ACTIONS ({} SELECTED PANE)",
        TranslationKey::MsGroupActionsPlural => "GROUP ACTIONS ({} SELECTED PANES)",
        TranslationKey::MsBreakOutStackClose => "<b> - break out, <s> - stack, <c> - close",
        TranslationKey::MsBreakLeftRight => "<l> - break left, <r> - break right",
        TranslationKey::MsEmbedFloat => "<e> - embed, <f> - float",
        TranslationKey::MsMultiplePaneSelect => "Multiple Pane Select",
        TranslationKey::MsToggle => "Toggle",
        TranslationKey::MsFollowFocus => "Follow Focus",

        // ── Strider (file browser) ────────────────────────────────────────
        TranslationKey::StHelpFull => "Help: go back with <Ctrl c>, go to root with /, <Ctrl e> - toggle hidden files",
        TranslationKey::StHelpMedium => "Help: <Ctrl c> - back, / - root, <Ctrl e> - hidden files",
        TranslationKey::StHelpShort => "<Ctrl c> - back, / - root",
        TranslationKey::StNavSelect => "(<↓↑> - Navigate, <TAB> - Select)",
        TranslationKey::StFind => "FIND: ",
        TranslationKey::StPath => "PATH: ",
        TranslationKey::StComputer => "Computer",
        TranslationKey::StSelect => "Select",
        TranslationKey::StOpenTerminal => "Open terminal here",
        TranslationKey::StOpenEditor => "Open in editor",

        // ── Link ──────────────────────────────────────────────────────────
        TranslationKey::LkBrowse => "Browse: {}",
        TranslationKey::LkOpen => "Open"

        // ── Session Manager ─────────────────────────────────────────────
        // title
        TranslationKey::SmSessionManagerTitle => "Session Manager",
        // screen toggle
        TranslationKey::SmNewSessionFull => "New Session",
        TranslationKey::SmAttachSessionFull => "Attach to Session";
        TranslationKey::SmResurrectSessionFull => "Resurrect Session";
        TranslationKey::SmNewSessionShort => "New";
        TranslationKey::SmAttachSessionShort => "Attach";
        TranslationKey::SmResurrectSessionShort => "Resurrect";
        // action labels
        TranslationKey::SmActionAttach => "Attach";
        TranslationKey::SmActionResurrect => "Resurrect";
        TranslationKey::SmActionCreateNew => "Create new";
        // prompts
        TranslationKey::SmSessionPrompt => "Session:";
        TranslationKey::SmSearchPrompt => "Search:";
        TranslationKey::SmNewSessionNameFull => "New session name:";
        TranslationKey::SmNewSessionLayoutFull => "New session layout: {} (Search and select from list, <ENTER> when done)";
        TranslationKey::SmNewSessionLayoutShort => "New session layout: {} <ENTER>";
        TranslationKey::SmNewSessionFolderFull => "New session folder:";
        TranslationKey::SmNewSessionFolderShort => "Folder:";
        TranslationKey::SmFolderLabel => "Folder:";
        // instructions
        TranslationKey::SmWhenDone => "when done";
        TranslationKey::SmWhenDoneBlank => "when done, blank for random";
        TranslationKey::SmToCorrect => "to correct";
        TranslationKey::SmToGoBack => "to go back";
        TranslationKey::SmToChange => "to change";
        TranslationKey::SmToReset => "to reset";
        TranslationKey::SmToSet => "to set";
        // tags
        TranslationKey::SmAttachTag => "[ATTACH]";
        TranslationKey::SmResurrectTag => "[RESURRECT]";
        TranslationKey::SmAttachTagAbbr => "[A]";
        TranslationKey::SmResurrectTagAbbr => "[R]";
        // session list labels
        TranslationKey::SmConnectedUsersFull => " connected users";
        TranslationKey::SmConnectedUsersShort => " ";
        TranslationKey::SmCurrentSessionFull => " <CURRENT SESSION>";
        TranslationKey::SmCurrentSessionMedium => " <CURRENT>";
        TranslationKey::SmCurrentSessionShort => " <C>";
        // unified results
        TranslationKey::SmTabComplete => "Complete";
        TranslationKey::SmActiveLabel => "Active";
        TranslationKey::SmExitedLabel => "Exited";
        // resurrectable sessions
        TranslationKey::SmResurrectSessionHint => "<ENTER> - Resurrect Session";
        TranslationKey::SmMoreResults => "+ {} more";
        TranslationKey::SmSearchLabel => "Search: {}_";
        TranslationKey::SmCreatedAgoFull => "Created {} ago";
        TranslationKey::SmCreatedAgoAbbr => "{} ago";
        // warnings
        TranslationKey::SmKillWarningActiveFull => "This will kill {} active sessions";
        TranslationKey::SmKillWarningActiveShort => "Kill {} sessions?";
        TranslationKey::SmKillWarningResurrectFull => "This will delete {} resurrectable sessions";
        TranslationKey::SmAreYouSure => "Are you sure? (y/n)";
        TranslationKey::SmSureKillAll => "Sure? Kill all {} sessions? (y/n)";
        // rename session
        TranslationKey::SmRenameCurrentSessionFull => "New name for current session: {} (<ENTER> when done)";
        TranslationKey::SmRenameCurrentSessionShort => "New name: {} (<ENTER> when done)";
        TranslationKey::SmErrorSessionNameSlash => "Error: session name cannot contain '/'";
        TranslationKey::SmErrorSessionSlash => "session name cannot contain '/'";
        // help lines
        TranslationKey::SmHelpNewSession => "Help: Fill in the form to start a new session.";
        TranslationKey::SmHelpRenameFull => "Rename";
        TranslationKey::SmHelpRenameShort => "Rename";
        TranslationKey::SmHelpDisconnectOthers => "Disconnect others";
        TranslationKey::SmHelpDisconnect => "Disconnect";
        TranslationKey::SmHelpKill => "Kill";
        TranslationKey::SmHelpKillAll => "Kill all";
        TranslationKey::SmHelpNavigate => "Navigate";
        TranslationKey::SmHelpResurrect => "Resurrect";
        TranslationKey::SmHelpDelete => "Delete";
        TranslationKey::SmHelpDeleteAll => "Delete all";
        TranslationKey::SmHelpKillDelete => "Kill/Delete";
        TranslationKey::SmHelpRenameAction => "Rename";
        // unsaved changes
        TranslationKey::SmSaveFull => "Save current session for resurrection";
        TranslationKey::SmSaveMedium => "Save session";
        TranslationKey::SmSaveShort => "Save";
        TranslationKey::SmSavedAgo => "saved {}";
        TranslationKey::SmNotSaved => "not saved";
        TranslationKey::SmJustNow => "just now";
        TranslationKey::SmAgo => "{} ago";
        // error messages
        TranslationKey::SmErrorPrefix => "Error: {}";
        TranslationKey::SmErrorAlreadyAttached => "Already attached...";
        TranslationKey::SmErrorSessionNameTooLong => "Session name must be shorter than 108 bytes";
        TranslationKey::SmErrorSessionNameSlash => "Session name cannot contain '/'";
        TranslationKey::SmErrorNewNameEmpty => "New name must not be empty.";
        TranslationKey::SmErrorSessionExists => "A session by this name already exists.";
        TranslationKey::SmErrorResurrectableExists => "A resurrectable session by this name already exists.";
        TranslationKey::SmErrorSessionNamesSlash => "Session names cannot contain '/'";
        TranslationKey::SmErrorWebClients => "This session exists and web clients cannot attach to it.";
        TranslationKey::SmErrorNoOtherSessions => "No other sessions to kill. Quit to kill the current one.";
        TranslationKey::SmErrorMustSelect => "Must select session before killing it.";
        TranslationKey::SmErrorCouldNotSave => "Couldn't save session: {}";
        // file picker
        TranslationKey::SmSelectFolderFull => "Select folder for the new session...";
        TranslationKey::SmSelectFolderShort => "Select folder...";
        // exit code
        TranslationKey::SmExitCodeFull => " (EXIT CODE: {})";
        TranslationKey::SmExitCodeAbbr => " ({})";

        // ── Share plugin ──────────────────────────────────────────────────
        TranslationKey::ShTitle => "Share Session Locally in the Browser",
        TranslationKey::ShWarningUnencrypted => "[*] Connection unencrypted. Consider using an SSL certificate.",
        TranslationKey::ShMoreInfo => "More info: ",
        TranslationKey::ShHelpClick => "Help: Click or Shift-Click to open in browser",
        TranslationKey::ShHelpShiftOnly => "Help: Shift-Click to open in browser",
        TranslationKey::ShPluginTitle => "Share Session",
        TranslationKey::ShNoCapabilityFull => "This version of Zellij was compiled without web sharing capabilities",
        TranslationKey::ShNoCapabilityShort => "No web server capabilities",
        TranslationKey::ShRevokedInfo => "Revoked. Connected clients not affected.",
        TranslationKey::ShFailedRetrieveTokens => "Failed to retrieve login tokens: {}",
        TranslationKey::ShTokenLabelLong => "New log-in token: ",
        TranslationKey::ShTokenLabelShort => "Token: ",
        TranslationKey::ShExplanation1Long => "Use this token to log-in from the browser.",
        TranslationKey::ShExplanation1Short => "Use to log-in from the browser.",
        TranslationKey::ShExplanation2Long => "Copy this token, because it will not be saved and can't be retrieved.",
        TranslationKey::ShExplanation2Short => "It will not be saved and can't be retrieved.",
        TranslationKey::ShExplanation3Long => "If lost, it can always be revoked and a new one generated.",
        TranslationKey::ShExplanation3Short => "It can always be revoked and a regenerated.",
        TranslationKey::ShTokenEscBack => "<Esc> - go back",
        TranslationKey::ShUsageTitle => "How it works:",
        TranslationKey::ShFirstTimeTitle => "Before logging in for the first time:",
        TranslationKey::ShFirstTimeBulletin1 => "- Press <t> to generate a login token",
        TranslationKey::ShBulletin1Full => "- Visit base URL to start a new session",
        TranslationKey::ShBulletin1Short => "- Base URL: new session",
        TranslationKey::ShBulletin2Full => "- Follow base URL with a session name to attach to or create it",
        TranslationKey::ShBulletin2Short => "- Base URL + session name: attach or create",
        TranslationKey::ShBulletin3Full => "- By default sessions not started from the web must be explicitly shared",
        TranslationKey::ShBulletin3Short => "- Sessions not started from the web must be explicitly shared",
        TranslationKey::ShBulletin4 => "- <t> manage login tokens",
        TranslationKey::ShWebServerTitle => "Web server: ",
        TranslationKey::ShWebServerRunning => "RUNNING ",
        TranslationKey::ShWebServerNotRunning => "NOT RUNNING",
        TranslationKey::ShWebServerIncompatiblePrefix => "RUNNING INCOMPATIBLE VERSION ",
        TranslationKey::ShCtrlCStop => "(<Ctrl c> - Stop)",
        TranslationKey::ShCtrlCStopOther => "<Ctrl c> - Stop other server",
        TranslationKey::ShPressEnterStart => "Press <ENTER> to start",
        TranslationKey::ShErrorPrefix => "ERROR: ",
        TranslationKey::ShUrlTitle => "URL: ",
        TranslationKey::ShCurrentSessionTitle => "Current session: ",
        TranslationKey::ShSessionUrlTitle => "Session URL: ",
        TranslationKey::ShSharingStatus => "SHARING (<SPACE> - Stop Sharing)",
        TranslationKey::ShSharingDisabled => "SHARING IS DISABLED",
        TranslationKey::ShNotSharing => "NOT SHARING",
        TranslationKey::ShPressSpaceShare => "Press <SPACE> to share",
        TranslationKey::ShWebServerOffline => "...but web server is offline",
        TranslationKey::ShListLoginTokens => "List of Login Tokens",
        TranslationKey::ShCreateTokenFull => "<n> - create new token, <o> - create read-only token",
        TranslationKey::ShCreateTokenMedium => "<n> - new token, <o> - read-only",
        TranslationKey::ShCreateTokenShort => "<n> - new, <o> - RO",
        TranslationKey::ShHelpNewTokenName => "Help: Enter optional name for new token, <Enter> to submit",
        TranslationKey::ShHelpRenameToken => "Help: Enter new name for this token, <Enter> to submit",
        TranslationKey::ShHelpRevokeAllBack => "Help: <Ctrl x> - revoke all tokens, <Esc> - go back",
        TranslationKey::ShIssuedOn => "issued on {}",
        TranslationKey::ShReadOnly => "read-only",
        TranslationKey::ShReadWrite => "read-write",
        TranslationKey::ShControlsRevokeRename => "(<x> revoke, <r> rename)",
        TranslationKey::ShControlsShort => "(<x>, <r>)",

        // ── About plugin: main.rs ──────────────────────────────────────────
        TranslationKey::AbReleaseNotes => "Release Notes {}",
        TranslationKey::AbAboutZellij => "About Zellij",
        TranslationKey::AbFailedWriteConfigPath => "Failed to write config to disk at: {}",
        TranslationKey::AbFailedWriteConfig => "Failed to write config to disk.",
        TranslationKey::AbUnableDismissTips => "Unable to permanently dismiss tips.",
        TranslationKey::AbManualConfig => "You can do so manually by adding the following to your config:",
        TranslationKey::AbEscDismiss => "<ESC> - dismiss",

        // ── About plugin: pages.rs main screen ─────────────────────────────
        TranslationKey::AbWhatsNew => "What's new?",
        TranslationKey::AbWelcomeZellij => "Hi there, welcome to Zellij {}!",
        TranslationKey::AbZellijVersion => "Zellij {}",
        TranslationKey::AbWindowsSupport => "Windows Support",
        TranslationKey::AbRemoteSessions => "Remote Sessions",
        TranslationKey::AbReadOnlySharing => "Read-Only Session Sharing",
        TranslationKey::AbCliAutomation => "CLI Automation",
        TranslationKey::AbMouseResize => "Mouse Resize",
        TranslationKey::AbClickToOpen => "Click-to-Open File Paths",
        TranslationKey::AbLayoutManager => "Layout Manager",
        TranslationKey::AbFullChangelog => "Full Changelog: ",
        TranslationKey::AbSupportDeveloper => "Please support the Zellij developer <3: ",

        // ── About plugin: pages.rs help texts ──────────────────────────────
        TranslationKey::AbHelpClickBrowser => "Help: Click or Shift-Click to open in browser",
        TranslationKey::AbHelpNavLearnDismiss => "Help: <↓↑> - Navigate, <ENTER> - Learn More, <ESC> - Dismiss",
        TranslationKey::AbHelpNavDismissTips => "Help: <↓↑> - Navigate, <ESC> - Dismiss, <?> - Usage Tips",
        TranslationKey::AbHelpNavDismiss => "Help: <↓↑> - Navigate, <ESC> - Dismiss",
        TranslationKey::AbHelpEscGoBack => "Help: <ESC> - Go back",

        // ── About plugin: pages.rs Windows Support ─────────────────────────
        TranslationKey::AbWinP1 => "Zellij now runs natively on Windows.",
        TranslationKey::AbWinP2 => "Windows users can now enjoy the same workspace management, plugin ecosystem",
        TranslationKey::AbWinP3 => "and multiplayer capabilities that have been available on Linux and macOS.",

        // ── About plugin: pages.rs Remote Sessions ─────────────────────────
        TranslationKey::AbRsP1 => "Attach to remote Zellij sessions over HTTPS, directly from the terminal.",
        TranslationKey::AbRsP2 => "The remote session needs to be running the Zellij web client.",
        TranslationKey::AbRsP3 => "Zellij will attach to it exactly as a browser would, through the same interface.",
        TranslationKey::AbTryIt => "Try it:",
        TranslationKey::AbRsB1 => "Run the Zellij web server on one machine",
        TranslationKey::AbRsB2 => "From another: zellij attach https://<ip>/<session-name>",
        TranslationKey::AbLearnMoreWebClient => "Learn more about the web client: ",

        // ── About plugin: pages.rs Read-Only Sharing ───────────────────────
        TranslationKey::AbRoP1 => "Sessions can now be shared in read-only mode.",
        TranslationKey::AbRoP2 => "Useful for demonstrations, teaching, monitoring and pair programming",
        TranslationKey::AbRoP3 => "where one participant should observe without interfering.",
        TranslationKey::AbRoP4 => "Create a read-only web token with:",
        TranslationKey::AbRoP5 => "Share the token for view-only access without risk of unintended input.",
        TranslationKey::AbLearnMore => "Learn more: ",

        // ── About plugin: pages.rs CLI Automation ──────────────────────────
        TranslationKey::AbCliP1 => "This release significantly expands the CLI's control surface,",
        TranslationKey::AbCliP2 => "enabling the building of powerful workspace automations.",
        TranslationKey::AbCliTitle => "New and expanded capabilities:",
        TranslationKey::AbCliB1 => "list-panes, list-tabs, dump-screen, dump-layout with --json output",
        TranslationKey::AbCliB2 => "zellij run optionally blocks until success/failure",
        TranslationKey::AbCliB3 => "zellij subscribe can stream pane scrollback in real time",
        TranslationKey::AbCliB4 => "zellij send-keys/paste can send human readable keys to other panes or sessions",

        // ── About plugin: pages.rs Mouse Resize ────────────────────────────
        TranslationKey::AbMrP1 => "Panes can now be resized by dragging their borders with the mouse.",
        TranslationKey::AbMrP2 => "Tiled panes can be resized with or without Ctrl held down.",
        TranslationKey::AbMrP3 => "Floating panes require Ctrl+drag to resize.",
        TranslationKey::AbMrP4 => "Try it: Ctrl+drag on the borders of this pane.",

        // ── About plugin: pages.rs Click-to-Open ──────────────────────────
        TranslationKey::AbCtoP1 => "Zellij now detects file paths in the terminal viewport.",
        TranslationKey::AbCtoP2 => "Alt-Click on a file path to open it.",
        TranslationKey::AbCtoP3 => "Useful for navigating compiler errors, grep results,",
        TranslationKey::AbCtoP4 => "log files, or any output containing file paths.",
        TranslationKey::AbCtoP5 => "Plugins can also highlight arbitrary text in the viewport,",
        TranslationKey::AbCtoP6 => "opening possibilities for custom link handlers",
        TranslationKey::AbCtoP7 => "and interactive overlays.",

        // ── About plugin: pages.rs Layout Manager ─────────────────────────
        TranslationKey::AbLmP1a => "A new ",
        TranslationKey::AbLmP1b => "layout-manager interface",
        TranslationKey::AbLmP1c => " allows overriding layouts at runtime.",
        TranslationKey::AbLmP2 => "Workspaces can be reconfigured dynamically without restarting sessions.",
        TranslationKey::AbLmP3 => "Access it through the session menu, or run:",

        // ── About plugin: tips.rs shared ──────────────────────────────────
        TranslationKey::AbTipPrefix => "Zellij Tip #",
        TranslationKey::AbFollowThisLink => "Follow this link: ",
        TranslationKey::AbForMoreDetails => "For more details, see: ",

        // ── About plugin: tips.rs Tip 1 ───────────────────────────────────
        TranslationKey::AbT1P1 => "Check out the Zellij screencasts/tutorials to learn how to better take advantage",
        TranslationKey::AbT1P2 => "of all the Zellij features. Learn about basic usage, layouts, sessions and more!",

        // ── About plugin: tips.rs Tip 2 ───────────────────────────────────
        TranslationKey::AbT2P1 => "You can open the terminal contents in your $EDITOR, allowing you to search",
        TranslationKey::AbT2P2 => "through them, copy to your clipboard or even save them for later.",
        TranslationKey::AbT2Locked => "While focused on a terminal pane: Ctrl g + s + e",
        TranslationKey::AbT2Normal => "While focused on a terminal pane: Ctrl s + e",

        // ── About plugin: tips.rs Tip 3 ───────────────────────────────────
        TranslationKey::AbT3P1 => "Want to make your floating pane bigger?",
        TranslationKey::AbT3P2 => "You can switch to the ENLARGED layout with Alt ] while focused on it.",

        // ── About plugin: tips.rs Tip 4 ───────────────────────────────────
        TranslationKey::AbT4P1 => "It's possible to \"pin\" a floating pane so that it will always",
        TranslationKey::AbT4P2 => "be visible even if floating panes are hidden.",
        TranslationKey::AbT4Title => "Floating panes can be \"pinned\": ",
        TranslationKey::AbT4B1 => "With a mouse click on their top right corner",
        TranslationKey::AbT4Locked => "With Ctrl g + p + i",
        TranslationKey::AbT4Normal => "With Ctrl p + i",
        TranslationKey::AbT4P3 => "A great use case for these is to tail log files or to show",
        TranslationKey::AbT4P4 => "real-time compiler output while working in other panes.",

        // ── About plugin: tips.rs Tip 5 ───────────────────────────────────
        TranslationKey::AbT5P1 => "Panes can be resized into stacks to be managed easier.",
        TranslationKey::AbT5Title => "To try it out:",
        TranslationKey::AbT5B1 => "Hide this pane with Alt f (you can bring it back with Alt f again)",
        TranslationKey::AbT5B2 => "Open 4-5 panes with Alt n",
        TranslationKey::AbT5B3 => "Press Alt + until you reach full screen",
        TranslationKey::AbT5B4 => "Press Alt - until you are back at the original state",
        TranslationKey::AbT5B5 => "You can always snap back to the built-in swap layouts with Alt <[]>",
        TranslationKey::AbT5P2 => "To disable this behavior, add stacked_resize false to the Zellij Configuration",

        // ── About plugin: tips.rs Tip 6 ───────────────────────────────────
        TranslationKey::AbT6P1 => "Are the Zellij keybindings colliding with other applications for you?",
        TranslationKey::AbT6Title => "Check out the non-colliding keybindings preset:",
        TranslationKey::AbT6Locked => "Open the Zellij configuration with Ctrl g + o + c",
        TranslationKey::AbT6Normal => "Open the Zellij configuration with Ctrl o + c",
        TranslationKey::AbT6B2 => "Press TAB to go to Change Mode Behavior",
        TranslationKey::AbT6B3 => "Select non-colliding temporarily with ENTER or permanently with Ctrl a",

        // ── About plugin: tips.rs Tip 7 ───────────────────────────────────
        TranslationKey::AbT7P1 => "Want to customize the appearance and colors of Zellij?",
        TranslationKey::AbT7P2 => "Check out the built-in themes: ",
        TranslationKey::AbT7P3 => "Or create your own theme: ",

        // ── About plugin: tips.rs Tip 8 ───────────────────────────────────
        TranslationKey::AbT8P1 => "If you change the pane focus with Alt + <←↓↑→> or Alt + <hjkl> beyond the",
        TranslationKey::AbT8P2 => "right or left side of the screen, the next or previous tab will be focused.",

        // ── About plugin: tips.rs Tip 9 ───────────────────────────────────
        TranslationKey::AbT9P1 => "For plugins, integrations and tutorials created by the community, check out the",
        TranslationKey::AbT9P2 => "Awesome-zellij repository: ",
        TranslationKey::AbT9P3 => "For community and support:",
        TranslationKey::AbDiscord => "Discord: ",
        TranslationKey::AbMatrix => "Matrix: ",

        // ── About plugin: tips.rs Tip 10 ──────────────────────────────────
        TranslationKey::AbT10Title => "The Zellij session-manager can:",
        TranslationKey::AbT10B1 => "Create new sessions",
        TranslationKey::AbT10B2 => "Switch between existing sessions",
        TranslationKey::AbT10B3 => "Resurrect exited sessions",
        TranslationKey::AbT10B4 => "Change the session name",
        TranslationKey::AbT10B5 => "Disconnect other users from the current session",
        TranslationKey::AbT10Locked => "Check it out with with: Ctrl g + o + w",
        TranslationKey::AbT10Normal => "Check it out with with: Ctrl o + w",
        TranslationKey::AbT10P1 => "You can also use it as a welcome screen with: zellij -l welcome",

        // ── About plugin: tips.rs Tip 11 ──────────────────────────────────
        TranslationKey::AbT11P1 => "You can change the arrangement of panes on screen with Alt + []",
        TranslationKey::AbT11P2 => "This works with tiled or floating panes, depending which is visible.",
        TranslationKey::AbT11P3 => "Resizing or splitting a pane breaks out of this arrangement. It is then possible",
        TranslationKey::AbT11P4 => "to snap back by pressing Alt + [] once more. This status can be seen",
        TranslationKey::AbT11P5 => "on the top right corner of the screen.",

        // ── About plugin: tips.rs Tip 12 ──────────────────────────────────
        TranslationKey::AbT12P1 => "Zellij plugins can be loaded, reloaded and tracked from the plugin-manager.",
        TranslationKey::AbT12Locked => "Check it out with with: Ctrl g + o + p",
        TranslationKey::AbT12Normal => "Check it out with with: Ctrl o + p",
        TranslationKey::AbT12P2 => "To learn more about plugins: ",

        // ── About plugin: tips.rs help text ───────────────────────────────
        TranslationKey::AbTipsHelp => "Help: <ESC> - Dismiss, <↓↑> - Browse tips, <Ctrl c> - Don't show tips on startup",
    }
}
