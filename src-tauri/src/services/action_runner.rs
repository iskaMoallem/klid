use std::sync::Arc;

use crate::domain::layout::LayoutConverter;
use crate::domain::{Action, ShortcutId};
use crate::error::{AppError, AppResult};
use crate::services::ports::{KeyboardLayouts, TextOutput, TextSelection};
use crate::services::shortcut_service::ShortcutService;

pub struct ActionPorts {
    pub output: Arc<dyn TextOutput>,
    pub selection: Arc<dyn TextSelection>,
    pub layouts: Arc<dyn KeyboardLayouts>,
}

pub struct ActionRunner {
    shortcuts: Arc<ShortcutService>,
    ports: ActionPorts,
}

impl ActionRunner {
    pub const fn new(shortcuts: Arc<ShortcutService>, ports: ActionPorts) -> Self {
        Self { shortcuts, ports }
    }

    pub fn run(&self, id: ShortcutId) -> AppResult<()> {
        match self.shortcuts.get(id)?.action {
            Action::PasteText { text } => self.ports.output.send_text(&text),
            Action::FixLayout { switch_language } => self.fix_layout(switch_language),
            Action::Unsupported { .. } => Err(AppError::UnsupportedAction),
        }
    }

    fn fix_layout(&self, switch_language: bool) -> AppResult<()> {
        let (first, second) = self.ports.layouts.conversion_pair()?;
        let Some(selected) = self.ports.selection.read()? else {
            return Ok(());
        };
        let Some(conversion) = LayoutConverter::new(first, second).convert(&selected) else {
            return Ok(());
        };
        self.ports.selection.replace(&conversion.text)?;
        if switch_language {
            self.ports.layouts.activate(conversion.target)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{ActionPorts, ActionRunner};
    use crate::domain::layout::test_layouts::HEBREW;
    use crate::domain::{Action, Settings, ShortcutId};
    use crate::error::AppError;
    use crate::services::fakes::{
        FakeInterceptor, FakeLayouts, FakeOutput, FakeRegistrar, FakeSelection, FakeStore,
    };
    use crate::services::shared_settings::SharedSettings;
    use crate::services::shortcut_service::{ShortcutDraft, ShortcutService};

    struct Harness {
        runner: ActionRunner,
        shortcuts: Arc<ShortcutService>,
        output: Arc<FakeOutput>,
        selection: Arc<FakeSelection>,
        layouts: Arc<FakeLayouts>,
    }

    fn harness(selected: Option<&str>) -> Harness {
        let settings = SharedSettings::new(Arc::new(FakeStore::new()), Settings::default());
        let shortcuts = Arc::new(ShortcutService::new(
            Arc::new(settings),
            Arc::new(FakeRegistrar::new()),
            Arc::new(FakeInterceptor::new()),
        ));
        let output = Arc::new(FakeOutput::new());
        let selection = Arc::new(FakeSelection::with(selected));
        let layouts = Arc::new(FakeLayouts::new());
        let runner = ActionRunner::new(
            shortcuts.clone(),
            ActionPorts {
                output: output.clone(),
                selection: selection.clone(),
                layouts: layouts.clone(),
            },
        );
        Harness {
            runner,
            shortcuts,
            output,
            selection,
            layouts,
        }
    }

    fn add(shortcuts: &ShortcutService, action: Action) -> ShortcutId {
        shortcuts
            .add(ShortcutDraft {
                label: "Test".to_owned(),
                hotkey: "Ctrl+Shift+Digit2".parse().unwrap(),
                action,
                overrides_system: false,
            })
            .unwrap()
            .id
    }

    #[test]
    fn paste_text_sends_the_text() {
        let harness = harness(None);
        let id = add(
            &harness.shortcuts,
            Action::PasteText {
                text: "שלום me@example.com".to_owned(),
            },
        );

        harness.runner.run(id).unwrap();

        assert_eq!(harness.output.sent(), ["שלום me@example.com"]);
    }

    #[test]
    fn unknown_shortcut_sends_nothing() {
        let harness = harness(None);

        let result = harness.runner.run(ShortcutId::generate());

        assert!(matches!(result, Err(AppError::ShortcutNotFound(_))));
        assert_eq!(harness.output.sent(), Vec::<String>::new());
    }

    const fn fix_layout(switch_language: bool) -> Action {
        Action::FixLayout { switch_language }
    }

    #[test]
    fn fix_layout_replaces_the_selection_and_switches_the_language() {
        let harness = harness(Some("akuo"));
        let id = add(&harness.shortcuts, fix_layout(true));

        harness.runner.run(id).unwrap();

        assert_eq!(harness.selection.replaced(), ["שלום"]);
        assert_eq!(harness.layouts.activated(), [HEBREW]);
    }

    #[test]
    fn fix_layout_keeps_the_language_when_asked_to() {
        let harness = harness(Some("akuo"));
        let id = add(&harness.shortcuts, fix_layout(false));

        harness.runner.run(id).unwrap();

        assert_eq!(harness.selection.replaced(), ["שלום"]);
        assert_eq!(harness.layouts.activated(), []);
    }

    #[test]
    fn fix_layout_without_a_selection_does_nothing() {
        let harness = harness(None);
        let id = add(&harness.shortcuts, fix_layout(true));

        harness.runner.run(id).unwrap();

        assert_eq!(harness.selection.replaced(), Vec::<String>::new());
        assert_eq!(harness.layouts.activated(), []);
    }

    #[test]
    fn fix_layout_leaves_undetectable_text_alone() {
        let harness = harness(Some("123"));
        let id = add(&harness.shortcuts, fix_layout(true));

        harness.runner.run(id).unwrap();

        assert_eq!(harness.selection.replaced(), Vec::<String>::new());
    }
}
