use zellij_tile::prelude::*;
use zellij_i18n::{Language, TranslationKey as K, t};

use std::cell::RefCell;
use std::rc::Rc;

use crate::active_component::{ActiveComponent, ClickAction};
use crate::pages::{BulletinList, ComponentLine, Page, TextOrCustomRender};

pub const MAX_TIP_INDEX: usize = 11;

impl Page {
    pub fn new_tip_screen(
        link_executable: Rc<RefCell<String>>,
        base_mode: Rc<RefCell<InputMode>>,
        tip_index: usize,
        lang: Language,
    ) -> Self {
        if tip_index == 0 {
            Page::tip_1(link_executable, lang)
        } else if tip_index == 1 {
            Page::tip_2(link_executable, base_mode, lang)
        } else if tip_index == 2 {
            Page::tip_3(link_executable, lang)
        } else if tip_index == 3 {
            Page::tip_4(link_executable, base_mode, lang)
        } else if tip_index == 4 {
            Page::tip_5(link_executable, lang)
        } else if tip_index == 5 {
            Page::tip_6(link_executable, base_mode, lang)
        } else if tip_index == 6 {
            Page::tip_7(link_executable, lang)
        } else if tip_index == 7 {
            Page::tip_8(link_executable, lang)
        } else if tip_index == 8 {
            Page::tip_9(link_executable, lang)
        } else if tip_index == 9 {
            Page::tip_10(link_executable, base_mode, lang)
        } else if tip_index == 10 {
            Page::tip_11(link_executable, lang)
        } else if tip_index == 11 {
            Page::tip_12(link_executable, base_mode, lang)
        } else {
            Page::tip_1(link_executable, lang)
        }
    }
    pub fn tip_1(link_executable: Rc<RefCell<String>>, lang: Language) -> Self {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}1", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT1P1))
                    ))
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT1P2))
                    ))
                ])
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(Text::new(t(lang, K::AbFollowThisLink)).color_range(2, ..))),
                ActiveComponent::new(TextOrCustomRender::Text(Text::new("https://zellij.dev/screencasts")))
                .with_hover(TextOrCustomRender::CustomRender(
                    Box::new(screencasts_link_selected()),
                    Box::new(screencasts_link_selected_len()),
                ))
                .with_left_click_action(ClickAction::new_open_link(
                    format!("https://zellij.dev/screencasts"),
                    link_executable.clone(),
                )),
            ])])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_2(link_executable: Rc<RefCell<String>>, base_mode: Rc<RefCell<InputMode>>, lang: Language) -> Self {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}2", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT2P1))
                    ))
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT2P2))
                    ))
                ])
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                match *base_mode.borrow() {
                    InputMode::Locked => {
                        ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT2Locked))
                        ))
                    },
                    _ => {
                        ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT2Normal))
                        ))
                    }
                }
            ])])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_3(link_executable: Rc<RefCell<String>>, lang: Language) -> Self {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}3", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![ActiveComponent::new(TextOrCustomRender::Text(
                    Text::new(t(lang, K::AbT3P1)),
                ))]),
                ComponentLine::new(vec![ActiveComponent::new(TextOrCustomRender::Text(
                    Text::new(t(lang, K::AbT3P2)),
                ))]),
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    fn tip_4(link_executable: Rc<RefCell<String>>, base_mode: Rc<RefCell<InputMode>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}4", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![ActiveComponent::new(TextOrCustomRender::Text(
                    Text::new(t(lang, K::AbT4P1)),
                ))]),
                ComponentLine::new(vec![ActiveComponent::new(TextOrCustomRender::Text(
                    Text::new(t(lang, K::AbT4P2)),
                ))]),
            ])
            .with_bulletin_list(
                BulletinList::new(
                    Text::new(t(lang, K::AbT4Title)).color_range(2, ..),
                )
                .with_items(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT4B1)),
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(match *base_mode.borrow() {
                        InputMode::Locked => Text::new(t(lang, K::AbT4Locked)),
                        _ => Text::new(t(lang, K::AbT4Normal)),
                    })),
                ]),
            )
            .with_paragraph(vec![
                ComponentLine::new(vec![ActiveComponent::new(TextOrCustomRender::Text(
                    Text::new(t(lang, K::AbT4P3)),
                ))]),
                ComponentLine::new(vec![ActiveComponent::new(TextOrCustomRender::Text(
                    Text::new(t(lang, K::AbT4P4)),
                ))]),
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_5(link_executable: Rc<RefCell<String>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}5", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(t(lang, K::AbT5P1)))),
                ]),
            ])
            .with_bulletin_list(BulletinList::new(Text::new(t(lang, K::AbT5Title)).color_range(2, ..))
                .with_items(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT5B1))
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT5B2))
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT5B3))
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT5B4))
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT5B5))
                    )),
                ])
            )
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT5P2))
                    )),
                ])
            ])
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbForMoreDetails))
                            .color_range(2, ..)
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new("https://zellij.dev/tutorials/stacked-resize")))
                        .with_hover(TextOrCustomRender::CustomRender(Box::new(stacked_resize_screencast_link_selected), Box::new(stacked_resize_screencast_link_selected_len)))
                        .with_left_click_action(ClickAction::new_open_link("https://zellij.dev/tutorials/stacked-resize".to_owned(), link_executable.clone()))
                ])
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_6(link_executable: Rc<RefCell<String>>, base_mode: Rc<RefCell<InputMode>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}6", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(t(lang, K::AbT6P1))))
                ]),
            ])
            .with_bulletin_list(BulletinList::new(Text::new(t(lang, K::AbT6Title)))
                .with_items(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            match *base_mode.borrow() {
                                InputMode::Locked => {
                                    Text::new(t(lang, K::AbT6Locked))
                                },
                                _ => {
                                    Text::new(t(lang, K::AbT6Normal))
                                }
                            }
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT6B2))
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbT6B3))
                    )),
                ])
            )
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            Text::new(t(lang, K::AbForMoreDetails))
                            .color_range(2, ..)
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new("https://zellij.dev/tutorials/colliding-keybindings")))
                        .with_hover(TextOrCustomRender::CustomRender(Box::new(colliding_keybindings_link_selected), Box::new(colliding_keybindings_link_selected_len)))
                        .with_left_click_action(ClickAction::new_open_link("https://zellij.dev/tutorials/colliding-keybindings".to_owned(), link_executable.clone()))
                ])
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_7(link_executable: Rc<RefCell<String>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}7", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![ComponentLine::new(vec![ActiveComponent::new(
                TextOrCustomRender::Text(Text::new(
                    t(lang, K::AbT7P1),
                )),
            )])])
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT7P2)).color_range(2, ..),
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(
                        "https://zellij.dev/documentation/theme-list",
                    )))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(theme_list_selected),
                        Box::new(theme_list_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://zellij.dev/documentation/theme-list".to_owned(),
                        link_executable.clone(),
                    )),
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT7P3)).color_range(2, ..),
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(
                        "https://zellij.dev/documentation/themes",
                    )))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(theme_link_selected),
                        Box::new(theme_link_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://zellij.dev/documentation/themes".to_owned(),
                        link_executable.clone(),
                    )),
                ]),
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_8(link_executable: Rc<RefCell<String>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}8", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT8P1))
                    ))
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(t(lang, K::AbT8P2))))
                ]),
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_9(link_executable: Rc<RefCell<String>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}9", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT9P1))
                    ))
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT9P2))
                            .color_range(2, ..)
                    )),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new("https://github.com/zellij-org/awesome-zellij")))
                        .with_hover(TextOrCustomRender::CustomRender(
                            Box::new(awesome_zellij_link_text_selected),
                            Box::new(awesome_zellij_link_text_selected_len),
                        ))
                        .with_left_click_action(ClickAction::new_open_link(
                            "https://github.com/zellij-org/awesome-zellij".to_owned(),
                            link_executable.clone(),
                        )),
                ]),
            ])
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT9P3))
                            .color_range(2, ..)
                    ))
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(t(lang, K::AbDiscord)))),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new("https://discord.com/invite/CrUAFH3")))
                        .with_hover(TextOrCustomRender::CustomRender(
                            Box::new(discord_link_text_selected),
                            Box::new(discord_link_text_selected_len),
                        ))
                        .with_left_click_action(ClickAction::new_open_link(
                            "https://discord.com/invite/CrUAFH3".to_owned(),
                            link_executable.clone(),
                        )),
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(t(lang, K::AbMatrix)))),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new("https://matrix.to/#/#zellij_general:matrix.org")))
                        .with_hover(TextOrCustomRender::CustomRender(
                            Box::new(matrix_link_text_selected),
                            Box::new(matrix_link_text_selected_len),
                        ))
                        .with_left_click_action(ClickAction::new_open_link(
                            "https://matrix.to/#/#zellij_general:matrix.org".to_owned(),
                            link_executable.clone(),
                        )),
                ])
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_10(link_executable: Rc<RefCell<String>>, base_mode: Rc<RefCell<InputMode>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}10", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_bulletin_list(
                BulletinList::new(
                    Text::new(t(lang, K::AbT10Title)).color_range(2, ..),
                )
                .with_items(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(
                        t(lang, K::AbT10B1),
                    ))),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(
                        t(lang, K::AbT10B2),
                    ))),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(
                        t(lang, K::AbT10B3),
                    ))),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(
                        t(lang, K::AbT10B4),
                    ))),
                    ActiveComponent::new(TextOrCustomRender::Text(Text::new(
                        t(lang, K::AbT10B5),
                    ))),
                ]),
            )
            .with_paragraph(vec![ComponentLine::new(vec![ActiveComponent::new(
                TextOrCustomRender::Text(match *base_mode.borrow() {
                    InputMode::Locked => Text::new(t(lang, K::AbT10Locked)),
                    _ => Text::new(t(lang, K::AbT10Normal)),
                }),
            )])])
            .with_paragraph(vec![ComponentLine::new(vec![ActiveComponent::new(
                TextOrCustomRender::Text(
                    Text::new(t(lang, K::AbT10P1)),
                ),
            )])])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_11(link_executable: Rc<RefCell<String>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}11", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT11P1))
                    )),
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT11P2))
                    ))
                ])
            ])
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT11P3))
                    )),
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT11P4))
                    )),
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT11P5))
                    )),
                ]),
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
    pub fn tip_12(link_executable: Rc<RefCell<String>>, base_mode: Rc<RefCell<InputMode>>, lang: Language) -> Page {
        Page::new()
            .main_screen()
            .with_title(Text::new(format!("{}12", t(lang, K::AbTipPrefix))).color_range(0, ..))
            .with_paragraph(vec![
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                        Text::new(t(lang, K::AbT12P1))
                    )),
                ]),
                ComponentLine::new(vec![
                    ActiveComponent::new(TextOrCustomRender::Text(
                            match *base_mode.borrow() {
                                InputMode::Locked => {
                                    Text::new(t(lang, K::AbT12Locked))
                                },
                                _ => {
                                    Text::new(t(lang, K::AbT12Normal))
                                }
                            }
                    )),
                ]),
            ])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(Text::new(t(lang, K::AbT12P2)).color_range(2, ..))),
                ActiveComponent::new(TextOrCustomRender::Text(Text::new("https://zellij.dev/documentation/plugins")))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(plugin_docs_link_text_selected),
                        Box::new(plugin_docs_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://zellij.dev/documentation/plugins".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_paragraph(vec![ComponentLine::new(vec![
                ActiveComponent::new(TextOrCustomRender::Text(support_the_developer_text(lang))),
                ActiveComponent::new(TextOrCustomRender::Text(sponsors_link_text_unselected()))
                    .with_hover(TextOrCustomRender::CustomRender(
                        Box::new(sponsors_link_text_selected),
                        Box::new(sponsors_link_text_selected_len),
                    ))
                    .with_left_click_action(ClickAction::new_open_link(
                        "https://github.com/sponsors/imsnif".to_owned(),
                        link_executable.clone(),
                    )),
            ])])
            .with_help(Box::new(move |hovering_over_link, _menu_item_is_selected| {
                tips_help_text(hovering_over_link, lang)
            }))
    }
}

fn sponsors_link_text_unselected() -> Text {
    Text::new("https://github.com/sponsors/imsnif")
}

fn sponsors_link_text_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://github.com/sponsors/imsnif",
        y + 1,
        x + 1
    );
    34
}

fn sponsors_link_text_selected_len() -> usize {
    34
}

fn plugin_docs_link_text_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://zellij.dev/documentation/plugins",
        y + 1,
        x + 1
    );
    40
}

fn plugin_docs_link_text_selected_len() -> usize {
    40
}

fn awesome_zellij_link_text_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://github.com/zellij-org/awesome-zellij",
        y + 1,
        x + 1
    );
    44
}

fn awesome_zellij_link_text_selected_len() -> usize {
    44
}

fn discord_link_text_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://discord.com/invite/CrUAFH3",
        y + 1,
        x + 1
    );
    34
}

fn discord_link_text_selected_len() -> usize {
    34
}

fn matrix_link_text_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://matrix.to/#/#zellij_general:matrix.org",
        y + 1,
        x + 1
    );
    46
}

fn matrix_link_text_selected_len() -> usize {
    46
}

fn stacked_resize_screencast_link_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://zellij.dev/tutorials/stacked-resize",
        y + 1,
        x + 1
    );
    45
}

fn stacked_resize_screencast_link_selected_len() -> usize {
    45
}

fn colliding_keybindings_link_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://zellij.dev/tutorials/colliding-keybindings",
        y + 1,
        x + 1
    );
    51
}

fn colliding_keybindings_link_selected_len() -> usize {
    51
}

fn theme_link_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://zellij.dev/documentation/themes",
        y + 1,
        x + 1
    );
    39
}
fn theme_link_selected_len() -> usize {
    39
}

fn theme_list_selected(x: usize, y: usize) -> usize {
    print!(
        "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://zellij.dev/documentation/theme-list",
        y + 1,
        x + 1
    );
    43
}
fn theme_list_selected_len() -> usize {
    43
}

fn support_the_developer_text(lang: Language) -> Text {
    let support_text = t(lang, K::AbSupportDeveloper).to_owned();
    Text::new(support_text).color_range(3, ..)
}

fn screencasts_link_selected() -> Box<dyn Fn(usize, usize) -> usize> {
    Box::new(move |x, y| {
        print!(
            "\u{1b}[{};{}H\u{1b}[m\u{1b}[1;4mhttps://zellij.dev/screencasts",
            y + 1,
            x + 1,
        );
        30
    })
}

fn screencasts_link_selected_len() -> Box<dyn Fn() -> usize> {
    Box::new(move || 30)
}

fn tips_help_text(hovering_over_link: bool, lang: Language) -> Text {
    if hovering_over_link {
        Text::new(t(lang, K::AbHelpClickBrowser))
    } else {
        Text::new(t(lang, K::AbTipsHelp))
    }
}
