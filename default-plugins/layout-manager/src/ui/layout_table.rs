use super::text_utils::{
    get_last_modified_string, get_layout_display_info, truncate_with_ellipsis,
};
use crate::DisplayLayout;
use zellij_i18n::{Language, TranslationKey as K, t};
use zellij_tile::prelude::*;

fn create_table_row(
    language: Language,
    name: &str,
    metadata: Option<&LayoutMetadata>,
    is_error: bool,
    is_builtin: bool,
    max_name_width: Option<usize>,
    matched_indices: Option<&Vec<usize>>,
) -> Vec<Text> {
    let display_name = if let Some(max_width) = max_name_width {
        truncate_with_ellipsis(name, max_width)
    } else {
        name.to_string()
    };

    let name_text = if let Some(indices) = matched_indices {
        // Create text with highlighted matched characters
        let mut text = Text::new(&display_name);

        // Apply base color to entire text
        text = if is_error {
            text.error_color_all()
        } else {
            text.color_all(1)
        };

        text = text.color_indices(3, indices.iter().cloned().collect());

        text
    } else {
        // No matches, use original coloring
        if is_error {
            Text::new(&display_name).error_color_all()
        } else {
            Text::new(&display_name).color_all(1)
        }
    };

    let last_modified_string = get_last_modified_string(metadata, is_builtin, language);
    let last_modified = if is_builtin {
        Text::new(&last_modified_string).color_all(0)
    } else {
        Text::new(&last_modified_string)
    };

    vec![name_text, last_modified]
}

fn apply_selection(mut row: Vec<Text>) -> Vec<Text> {
    for cell in &mut row {
        *cell = std::mem::take(cell).selected();
    }
    row
}

pub struct LayoutsTable {
    display_layouts: Vec<DisplayLayout>,
    selected_layout_index: usize,
    hidden_above: usize,
    hidden_below: usize,
    matched_indices: Vec<Option<Vec<usize>>>,
}

impl LayoutsTable {
    pub fn new(
        display_layouts: Vec<DisplayLayout>,
        selected_layout_index: usize,
        hidden_above: usize,
        hidden_below: usize,
    ) -> Self {
        Self {
            display_layouts,
            selected_layout_index,
            hidden_above,
            hidden_below,
            matched_indices: Vec::new(),
        }
    }

    pub fn with_matched_indices(mut self, matched_indices: Vec<Option<Vec<usize>>>) -> Self {
        self.matched_indices = matched_indices;
        self
    }

    pub fn render(&self, language: Language, x: usize, y: usize, _max_rows: usize, max_cols: usize) {
        let mut table = match self.overflow_indicator(self.hidden_above) {
            Some(overflow_indicator) => {
                Table::new().add_styled_row(vec![Text::new(" "), overflow_indicator])
            },
            None => Table::new().add_row(vec![" ", " "]),
        };

        // Calculate the actual width needed for the "last modified" column
        let max_last_modified_width = self
            .display_layouts
            .iter()
            .map(|layout| {
                let (_, metadata_opt) = get_layout_display_info(layout);
                get_last_modified_string(metadata_opt, layout.is_builtin(), language).len()
            })
            .max()
            .unwrap_or(1);

        let table_padding = 2;
        let max_name_width = if max_cols > max_last_modified_width + table_padding {
            Some(max_cols.saturating_sub(max_last_modified_width + table_padding))
        } else {
            Some(max_cols.saturating_div(2))
        };

        for (i, layout) in self.display_layouts.iter().enumerate() {
            let (name, metadata_opt) = get_layout_display_info(layout);
            let matched_indices = self.matched_indices.get(i).and_then(|opt| opt.as_ref());
            let mut row = create_table_row(
                language,
                &name,
                metadata_opt,
                layout.is_error(),
                layout.is_builtin(),
                max_name_width,
                matched_indices,
            );

            if i == self.selected_layout_index {
                row = apply_selection(row);
            }

            table = table.add_styled_row(row);
        }

        if let Some(overflow_indicator) = self.overflow_indicator(self.hidden_below) {
            table = table.add_styled_row(vec![Text::new(" "), overflow_indicator]);
        }

        print_table_with_coordinates(table, x, y, Some(max_cols), None);
    }
    fn overflow_indicator(&self, count: usize) -> Option<Text> {
        if count > 0 {
            Some(Text::new(format!("[+{}]", count)).color_all(2))
        } else {
            None
        }
    }
}

fn color_control_text(text: &str, keys: &[&str]) -> Text {
    let mut colored_text = Text::new(text);
    for key in keys {
        colored_text = colored_text.color_substring(3, key)
    }
    colored_text
}

pub struct Controls {
    retain_terminal_panes: bool,
    retain_plugin_panes: bool,
    apply_only_to_active_tab: bool,
    show_more_options: bool,
    typing_filter: bool,
    filter_active: bool,
}

impl Controls {
    pub fn new(
        retain_terminal_panes: bool,
        retain_plugin_panes: bool,
        apply_only_to_active_tab: bool,
        show_more_options: bool,
        typing_filter: bool,
        filter_active: bool,
    ) -> Self {
        Self {
            retain_terminal_panes,
            retain_plugin_panes,
            apply_only_to_active_tab,
            show_more_options,
            typing_filter,
            filter_active,
        }
    }

    fn get_typing_filter_controls(&self, language: Language, max_cols: usize) -> (&str, &[&str]) {
        let long_text = t(language, K::LmTypingFilterLong);
        let short_text = t(language, K::LmTypingFilterShort);
        let minimum_text = t(language, K::LmTypingFilterMin);
        let text = if max_cols >= long_text.chars().count() {
            long_text
        } else if max_cols >= short_text.chars().count() {
            short_text
        } else {
            minimum_text
        };
        (text, &["<↑↓>", "<Tab>", "<Enter>", "<Alt+w>", "<Esc>"])
    }

    fn get_filter_active_controls(&self, language: Language, max_cols: usize) -> (&str, &[&str]) {
        let long_text = t(language, K::LmFilterActiveLong);
        let short_text = t(language, K::LmFilterActiveShort);
        let minimum_text = t(language, K::LmFilterActiveMin);
        let text = if max_cols >= long_text.chars().count() {
            long_text
        } else if max_cols >= short_text.chars().count() {
            short_text
        } else {
            minimum_text
        };
        (text, &["<Enter>", "<↓↑>", "<e>", "<r>", "<Del>"])
    }

    fn get_default_controls(&self, language: Language, max_cols: usize) -> (&str, &[&str]) {
        let long_text = t(language, K::LmDefaultControlsLong);
        let short_text = t(language, K::LmDefaultControlsShort);
        let minimum_text = t(language, K::LmDefaultControlsMin);
        let text = if max_cols >= long_text.chars().count() {
            long_text
        } else if max_cols >= short_text.chars().count() {
            short_text
        } else {
            minimum_text
        };
        (text, &["<Enter>", "<↓↑>", "</>", "<e>", "<r>", "<Del>"])
    }

    fn get_basic_controls_text_and_keys(&self, language: Language, max_cols: usize) -> (&str, &[&str]) {
        if self.filter_active {
            self.get_filter_active_controls(language, max_cols)
        } else {
            self.get_default_controls(language, max_cols)
        }
    }

    fn get_override_text_and_keys(&self, language: Language, max_cols: usize) -> (String, &[&str]) {
        let toggle_word = if self.show_more_options {
            t(language, K::LmLess)
        } else {
            t(language, K::LmMore)
        };
        let long_text = t(language, K::LmOverrideLong).replace("{}", toggle_word);
        let short_text = t(language, K::LmOverrideShort).replace("{}", toggle_word);
        let minimum_text = t(language, K::LmOverrideMin).to_string();
        let text = if max_cols >= long_text.chars().count() {
            long_text
        } else if max_cols >= short_text.chars().count() {
            short_text
        } else {
            minimum_text
        };
        (text, &["<Alt+w>", "<?>"])
    }

    fn get_new_layout_text_and_keys(&self, language: Language, max_cols: usize) -> (&str, &[&str]) {
        let long_text = t(language, K::LmNewLayoutLong);
        let short_text = t(language, K::LmNewLayoutShort);
        let minimum_text = t(language, K::LmNewLayoutMin);
        let text = if max_cols >= long_text.chars().count() {
            long_text
        } else if max_cols >= short_text.chars().count() {
            short_text
        } else {
            minimum_text
        };
        (text, &["<n>", "<i>"])
    }

    pub fn calculate_width(&self, language: Language, max_cols: usize) -> usize {
        let mut width = 0;

        // Line 1: Basic controls
        let (basic_text, _) = self.get_default_controls(language, max_cols);
        width = width.max(basic_text.chars().count());

        // Line 2: Override and toggle
        let (override_text, _) = self.get_override_text_and_keys(language, max_cols);
        width = width.max(override_text.chars().count());

        // Line 3 (or 5 if show_more_options): New layout controls
        let (new_layout_text, _) = self.get_new_layout_text_and_keys(language, max_cols);
        width = width.max(new_layout_text.chars().count());

        // Lines 4-5: Advanced options (only if show_more_options)
        if self.show_more_options {
            let (retain_text, _) = self.get_retain_text_and_highlight(language, max_cols);
            width = width.max(retain_text.chars().count());

            let (target_text, _) = self.get_target_text_and_highlight(language, max_cols);
            width = width.max(target_text.chars().count());
        }

        width
    }

    pub fn render(&self, language: Language, x: usize, y: usize, max_cols: usize) {
        if self.typing_filter {
            self.render_typing_filter_controls(language, x, y, max_cols);
        } else {
            self.render_basic_controls(language, x, y, max_cols);
            self.render_override_and_toggle(language, x, y + 1, max_cols);

            let new_layout_y = if self.show_more_options { y + 4 } else { y + 2 };
            self.render_new_layout_controls(language, x, new_layout_y, max_cols);

            if self.show_more_options {
                self.render_advanced_options(language, x, y + 2, max_cols);
            }
        }
    }

    fn render_basic_controls(&self, language: Language, x: usize, y: usize, max_width: usize) {
        let (text, keys) = self.get_basic_controls_text_and_keys(language, max_width);
        let controls_line = color_control_text(text, keys);
        print_text_with_coordinates(controls_line, x, y, None, None);
    }

    fn render_override_and_toggle(&self, language: Language, x: usize, y: usize, max_cols: usize) {
        let (text, keys) = self.get_override_text_and_keys(language, max_cols);
        let override_line = color_control_text(&text, keys);
        print_text_with_coordinates(override_line, x, y, None, None);
    }

    fn render_new_layout_controls(&self, language: Language, x: usize, y: usize, max_cols: usize) {
        let (text, keys) = self.get_new_layout_text_and_keys(language, max_cols);
        let new_layout_label = t(language, K::LmNewLayoutLabel);
        let new_layout_line = color_control_text(text, keys).color_substring(2, new_layout_label);
        print_text_with_coordinates(new_layout_line, x, y, None, None);
    }

    fn render_typing_filter_controls(&self, language: Language, x: usize, y: usize, max_cols: usize) {
        let (text, keys) = self.get_typing_filter_controls(language, max_cols);
        let controls_line = color_control_text(text, keys);
        print_text_with_coordinates(controls_line, x, y, None, None);
    }

    fn render_advanced_options(&self, language: Language, x: usize, y: usize, max_cols: usize) {
        self.render_retain_option(language, x, y, max_cols);
        self.render_target_option(language, x, y + 1, max_cols);
    }

    fn render_retain_option(&self, language: Language, x: usize, y: usize, max_cols: usize) {
        let (retain_text, retain_substring) = self.get_retain_text_and_highlight(language, max_cols);
        let retain_line =
            color_control_text(&retain_text, &["<t>"]).color_substring(0, retain_substring);
        print_text_with_coordinates(retain_line, x, y, None, None);
    }

    fn get_retain_text_and_highlight(&self, language: Language, max_cols: usize) -> (String, String) {
        let retain_label = t(language, K::LmRetain);
        let terminals_full = t(language, K::LmTerminalsFull);
        let plugins = t(language, K::LmPlugins);
        let both = t(language, K::LmBoth);
        let none = t(language, K::LmNone);
        let term_short = t(language, K::LmTermShort);
        let pl_short = t(language, K::LmPlShort);

        let long_text = format!("  <t> {}:  {}  |  {}  |  {}  |  {} ", retain_label, terminals_full, plugins, both, none);
        let short_text = format!("  <t> {}:  {} | {} | {} | {} ", retain_label, term_short, pl_short, both, none);

        if max_cols >= long_text.chars().count() {
            match (self.retain_terminal_panes, self.retain_plugin_panes) {
                (true, false) => (
                    format!("  <t> {}: [{}] |  {}  |  {}  |  {}", retain_label, terminals_full, plugins, both, none),
                    format!("[{}]", terminals_full),
                ),
                (false, true) => (
                    format!("  <t> {}:  {}  | [{}] |  {}  |  {}", retain_label, terminals_full, plugins, both, none),
                    format!("[{}]", plugins),
                ),
                (true, true) => (
                    format!("  <t> {}:  {}  |  {}  | [{}] |  {}", retain_label, terminals_full, plugins, both, none),
                    format!("[{}]", both),
                ),
                (false, false) => (
                    format!("  <t> {}:  {}  |  {}  |  {}  | [{}]", retain_label, terminals_full, plugins, both, none),
                    format!("[{}]", none),
                ),
            }
        } else if max_cols >= short_text.chars().count() {
            match (self.retain_terminal_panes, self.retain_plugin_panes) {
                (true, false) => (format!("  <t> {}: [{}]| {} | {} | {}", retain_label, term_short, pl_short, both, none), format!("[{}]", term_short)),
                (false, true) => (format!("  <t> {}:  {} |[{}]| {} | {}", retain_label, term_short, pl_short, both, none), format!("[{}]", pl_short)),
                (true, true) => (format!("  <t> {}:  {} | {} |[{}]| {}", retain_label, term_short, pl_short, both, none), format!("[{}]", both)),
                (false, false) => (format!("  <t> {}:  {} | {} | {} |[{}]", retain_label, term_short, pl_short, both, none), format!("[{}]", none)),
            }
        } else {
            match (self.retain_terminal_panes, self.retain_plugin_panes) {
                (true, false) => ("  <t> R: [T] | P | B | N ...".to_string(), "[T]".to_string()),
                (false, true) => ("  <t> R:  T  |[P]| B | N ...".to_string(), "[P]".to_string()),
                (true, true) => ("  <t> R:  T  | P |[B]| N ...".to_string(), "[B]".to_string()),
                (false, false) => ("  <t> R:  T  | P | B |[N]...".to_string(), "[N]".to_string()),
            }
        }
    }

    fn render_target_option(&self, language: Language, x: usize, y: usize, max_cols: usize) {
        let (target_text, target_substring) = self.get_target_text_and_highlight(language, max_cols);
        let target_line =
            color_control_text(&target_text, &["<a>"]).color_substring(2, &target_substring);
        print_text_with_coordinates(target_line, x, y, None, None);
    }

    fn get_target_text_and_highlight(&self, language: Language, max_cols: usize) -> (String, String) {
        let target_label = t(language, K::LmTarget);
        let all_tabs_full = t(language, K::LmAllTabsFull);
        let current_full = t(language, K::LmCurrentFull);
        let all_short = t(language, K::LmAllShort);
        let current_short = t(language, K::LmCurrentTabShort);

        if self.apply_only_to_active_tab {
            let long_text = format!("  <a> {}:  {}   | [{}]", target_label, all_tabs_full, current_full);
            let short_text = format!("  <a> {}:  {}|[{}]", target_label, all_short, current_short);
            if max_cols >= long_text.chars().count() {
                (long_text, format!("[{}]", current_full))
            } else {
                (short_text, format!("[{}]", current_short))
            }
        } else {
            let long_text = format!("  <a> {}: [{}]  |  {} ", target_label, all_tabs_full, current_full);
            let short_text = format!("  <a> {}: [{}]| {} ", target_label, all_short, current_short);
            if max_cols >= long_text.chars().count() {
                (long_text, format!("[{}]", all_tabs_full))
            } else {
                (short_text, format!("[{}]", all_short))
            }
        }
    }
}

pub struct Title<'a> {
    text: &'a str,
}

impl<'a> Title<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text }
    }

    pub fn render(&self, x: usize, y: usize) {
        let title = Text::new(self.text).color_all(2);
        print_text_with_coordinates(title, x, y, None, None);
    }
}

pub struct ErrorMessage<'a> {
    message: &'a str,
}

impl<'a> ErrorMessage<'a> {
    pub fn new(message: &'a str) -> Self {
        Self { message }
    }

    pub fn render(&self, language: Language, x: usize, y: usize) {
        let title = Text::new(t(language, K::LmError)).error_color_all();
        print_text_with_coordinates(title, x, y, None, None);

        let message = Text::new(self.message).error_color_all();
        print_text_with_coordinates(message, x, y + 2, None, None);

        let help = Text::new(t(language, K::LmPressAnyKey));
        print_text_with_coordinates(help, x, y + 4, None, None);
    }
}
