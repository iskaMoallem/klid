mod keyboard_layout;
mod layout_converter;
#[cfg(test)]
pub mod test_layouts;

#[cfg_attr(
    not(test),
    expect(
        unused_imports,
        reason = "platform reads the Windows layouts in stage 2b"
    )
)]
pub use keyboard_layout::KeyStroke;
pub use keyboard_layout::{KeyboardLayout, LanguageId};
pub use layout_converter::LayoutConverter;
