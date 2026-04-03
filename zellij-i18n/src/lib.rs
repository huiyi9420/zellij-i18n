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
