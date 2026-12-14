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
}
