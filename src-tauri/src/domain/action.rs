use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    PasteText {
        text: String,
    },
    FixLayout {
        #[serde(rename = "switchLanguage")]
        switch_language: bool,
    },
    Unsupported {
        original: String,
    },
}

impl Action {
    #[must_use]
    pub const fn is_supported(&self) -> bool {
        !matches!(self, Self::Unsupported { .. })
    }
}
