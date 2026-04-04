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
        TranslationKey::StatusTextCopiedToPrimarySelection => {
            "Text copied to system primary selection"
        }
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
    }
}
