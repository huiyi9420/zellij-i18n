use crate::LinePart;
use zellij_i18n::{Language, TranslationKey as K, t};
use zellij_tile::prelude::*;

pub fn text_copied_hint(copy_destination: CopyDestination, lang: Language) -> LinePart {
    let hint = match copy_destination {
        CopyDestination::Command => t(lang, K::StatusTextPipedToCommand),
        #[cfg(not(target_os = "macos"))]
        CopyDestination::Primary => t(lang, K::StatusTextCopiedToPrimarySelection),
        #[cfg(target_os = "macos")] // primary selection does not exist on macos
        CopyDestination::Primary => t(lang, K::StatusTextCopiedToClipboard),
        CopyDestination::System => t(lang, K::StatusTextCopiedToClipboard),
    };
    LinePart {
        part: serialize_text(&Text::new(&hint).color_range(2, ..).opaque()),
        len: hint.len(),
        tab_index: None,
    }
}

pub fn system_clipboard_error(lang: Language) -> LinePart {
    let hint = t(lang, K::StatusClipboardError);
    LinePart {
        part: serialize_text(&Text::new(&hint).color_range(2, ..).opaque()),
        len: hint.len(),
        tab_index: None,
    }
}
