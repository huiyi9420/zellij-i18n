use zellij_tile::prelude::actions::Action;
use zellij_tile::prelude::*;
use zellij_i18n::{Language, TranslationKey as K, t};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ActionType {
    MoveFocus,
    MovePaneWithDirection,
    MovePaneWithoutDirection,
    ResizeIncrease,
    ResizeDecrease,
    ResizeAny,
    Search,
    NewPaneWithDirection,
    NewPaneWithoutDirection,
    BreakPaneLeftOrRight,
    GoToAdjacentTab,
    Scroll,
    PageScroll,
    HalfPageScroll,
    SessionManager,
    Configuration,
    PluginManager,
    About,
    SwitchToMode(InputMode),
    TogglePaneEmbedOrFloating,
    ToggleFocusFullscreen,
    ToggleFloatingPanes,
    CloseFocus,
    CloseTab,
    ToggleActiveSyncTab,
    ToggleTab,
    BreakPane,
    EditScrollback,
    NewTab,
    Detach,
    Quit,
    NewStackedPane,
    Other(String), // Fallback for unhandled actions
}

impl ActionType {
    pub fn description(&self, lang: Language) -> String {
        match self {
            ActionType::MoveFocus => t(lang, K::CbMoveFocus).to_string(),
            ActionType::MovePaneWithDirection | ActionType::MovePaneWithoutDirection => {
                t(lang, K::CbMovePane).to_string()
            },
            ActionType::ResizeIncrease => t(lang, K::CbResizeIncrease).to_string(),
            ActionType::ResizeDecrease => t(lang, K::CbResizeDecrease).to_string(),
            ActionType::ResizeAny => t(lang, K::CbResizeAny).to_string(),
            ActionType::Search => t(lang, K::CbSearch).to_string(),
            ActionType::NewPaneWithDirection => t(lang, K::CbSplitRightDown).to_string(),
            ActionType::NewPaneWithoutDirection => t(lang, K::CbNewPane).to_string(),
            ActionType::BreakPaneLeftOrRight => t(lang, K::CbBreakPaneAdjacent).to_string(),
            ActionType::GoToAdjacentTab => t(lang, K::CbMoveTabFocus).to_string(),
            ActionType::Scroll => t(lang, K::CbScroll).to_string(),
            ActionType::PageScroll => t(lang, K::CbScrollPage).to_string(),
            ActionType::HalfPageScroll => t(lang, K::CbScrollHalfPage).to_string(),
            ActionType::SessionManager => t(lang, K::CbSessionManager).to_string(),
            ActionType::Configuration => t(lang, K::CbConfiguration).to_string(),
            ActionType::PluginManager => t(lang, K::CbPluginManager).to_string(),
            ActionType::About => t(lang, K::CbAboutZellij).to_string(),
            ActionType::SwitchToMode(InputMode::RenamePane) => {
                t(lang, K::CbRenamePane).to_string()
            },
            ActionType::SwitchToMode(InputMode::RenameTab) => t(lang, K::CbRenameTab).to_string(),
            ActionType::SwitchToMode(InputMode::EnterSearch) => t(lang, K::CbSearch).to_string(),
            ActionType::SwitchToMode(InputMode::Locked) => t(lang, K::CbLock).to_string(),
            ActionType::SwitchToMode(InputMode::Normal) => t(lang, K::CbUnlock).to_string(),
            ActionType::SwitchToMode(other) => format!("{:?}", other),
            ActionType::TogglePaneEmbedOrFloating => t(lang, K::CbFloatOrEmbed).to_string(),
            ActionType::NewStackedPane => t(lang, K::CbNewStackedPane).to_string(),
            ActionType::ToggleFocusFullscreen => t(lang, K::CbToggleFullscreen).to_string(),
            ActionType::ToggleFloatingPanes => t(lang, K::CbShowHideFloatingPanes).to_string(),
            ActionType::CloseFocus => t(lang, K::CbClosePane).to_string(),
            ActionType::CloseTab => t(lang, K::CbCloseTab).to_string(),
            ActionType::ToggleActiveSyncTab => t(lang, K::CbSyncPanesInTab).to_string(),
            ActionType::ToggleTab => t(lang, K::CbCircleTabFocus).to_string(),
            ActionType::BreakPane => t(lang, K::CbBreakPaneToNewTab).to_string(),
            ActionType::EditScrollback => t(lang, K::CbEditScrollback).to_string(),
            ActionType::NewTab => t(lang, K::CbNewTab).to_string(),
            ActionType::Detach => t(lang, K::CbDetach).to_string(),
            ActionType::Quit => t(lang, K::CbQuit).to_string(),
            ActionType::Other(_) => t(lang, K::CbOtherAction).to_string(),
        }
    }

    pub fn from_action(action: &Action) -> Self {
        match action {
            Action::MoveFocus { .. } => ActionType::MoveFocus,
            Action::MovePane { direction: Some(_) } => ActionType::MovePaneWithDirection,
            Action::MovePane { direction: None } => ActionType::MovePaneWithoutDirection,
            Action::Resize {
                resize: Resize::Increase,
                direction: Some(_),
            } => ActionType::ResizeIncrease,
            Action::Resize {
                resize: Resize::Decrease,
                direction: Some(_),
            } => ActionType::ResizeDecrease,
            Action::Resize {
                resize: _,
                direction: None,
            } => ActionType::ResizeAny,
            Action::Search { .. } => ActionType::Search,
            Action::NewPane {
                direction: Some(_), ..
            } => ActionType::NewPaneWithDirection,
            Action::NewPane {
                direction: None, ..
            } => ActionType::NewPaneWithoutDirection,
            Action::NewStackedPane { .. } => ActionType::NewStackedPane,
            Action::BreakPaneLeft | Action::BreakPaneRight => ActionType::BreakPaneLeftOrRight,
            Action::GoToPreviousTab | Action::GoToNextTab => ActionType::GoToAdjacentTab,
            Action::ScrollUp | Action::ScrollDown => ActionType::Scroll,
            Action::PageScrollUp | Action::PageScrollDown => ActionType::PageScroll,
            Action::HalfPageScrollUp | Action::HalfPageScrollDown => ActionType::HalfPageScroll,
            Action::SwitchToMode { input_mode } => ActionType::SwitchToMode(*input_mode),
            Action::TogglePaneEmbedOrFloating => ActionType::TogglePaneEmbedOrFloating,
            Action::ToggleFocusFullscreen => ActionType::ToggleFocusFullscreen,
            Action::ToggleFloatingPanes => ActionType::ToggleFloatingPanes,
            Action::CloseFocus => ActionType::CloseFocus,
            Action::CloseTab => ActionType::CloseTab,
            Action::ToggleActiveSyncTab => ActionType::ToggleActiveSyncTab,
            Action::ToggleTab => ActionType::ToggleTab,
            Action::BreakPane => ActionType::BreakPane,
            Action::EditScrollback { .. } => ActionType::EditScrollback,
            Action::Detach => ActionType::Detach,
            Action::Quit => ActionType::Quit,
            action if action.launches_plugin("session-manager") => ActionType::SessionManager,
            action if action.launches_plugin("configuration") => ActionType::Configuration,
            action if action.launches_plugin("plugin-manager") => ActionType::PluginManager,
            action if action.launches_plugin("zellij:about") => ActionType::About,
            action if matches!(action, Action::NewTab { .. }) => ActionType::NewTab,
            _ => ActionType::Other(format!("{:?}", action)),
        }
    }
}
