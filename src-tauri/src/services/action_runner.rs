use std::sync::Arc;

use crate::domain::{Action, ShortcutId};
use crate::error::AppResult;
use crate::services::ports::TextOutput;
use crate::services::shortcut_service::ShortcutService;

pub struct ActionRunner {
    shortcuts: Arc<ShortcutService>,
    output: Arc<dyn TextOutput>,
}

impl ActionRunner {
    pub fn new(shortcuts: Arc<ShortcutService>, output: Arc<dyn TextOutput>) -> Self {
        Self { shortcuts, output }
    }

    pub fn run(&self, id: ShortcutId) -> AppResult<()> {
        match self.shortcuts.get(id)?.action {
            Action::PasteText { text } => self.output.send_text(&text),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::ActionRunner;
    use crate::domain::{Action, Settings, ShortcutId};
    use crate::error::AppError;
    use crate::services::fakes::{FakeOutput, FakeRegistrar, FakeStore};
    use crate::services::shortcut_service::{ShortcutDraft, ShortcutService};

    fn runner_with_output() -> (ActionRunner, Arc<ShortcutService>, Arc<FakeOutput>) {
        let shortcuts = Arc::new(ShortcutService::new(
            Arc::new(FakeStore::new()),
            Arc::new(FakeRegistrar::new()),
            Settings::default(),
        ));
        let output = Arc::new(FakeOutput::new());
        let runner = ActionRunner::new(shortcuts.clone(), output.clone());
        (runner, shortcuts, output)
    }

    #[test]
    fn paste_text_sends_the_text() {
        let (runner, shortcuts, output) = runner_with_output();
        let shortcut = shortcuts
            .add(ShortcutDraft {
                label: "Email".to_owned(),
                hotkey: "Ctrl+Shift+Digit2".parse().unwrap(),
                action: Action::PasteText {
                    text: "שלום me@example.com".to_owned(),
                },
            })
            .unwrap();

        runner.run(shortcut.id).unwrap();

        assert_eq!(output.sent(), ["שלום me@example.com"]);
    }

    #[test]
    fn unknown_shortcut_sends_nothing() {
        let (runner, _, output) = runner_with_output();

        let result = runner.run(ShortcutId::generate());

        assert!(matches!(result, Err(AppError::ShortcutNotFound(_))));
        assert_eq!(output.sent(), Vec::<String>::new());
    }
}
