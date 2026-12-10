use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::domain::{Action, Hotkey, Settings, Shortcut, ShortcutId};
use crate::error::{AppError, AppResult};
use crate::services::ports::{HotkeyRegistrar, SettingsStore};

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutDraft {
    pub label: String,
    pub hotkey: Hotkey,
    pub action: Action,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationFailure {
    pub shortcut_id: ShortcutId,
    pub error: AppError,
}

pub struct ShortcutService {
    store: Arc<dyn SettingsStore>,
    registrar: Arc<dyn HotkeyRegistrar>,
    state: Mutex<State>,
}

struct State {
    settings: Settings,
    is_paused: bool,
    failures: Vec<RegistrationFailure>,
}

impl State {
    fn forget_failure(&mut self, id: ShortcutId) {
        self.failures.retain(|failure| failure.shortcut_id != id);
    }
}

impl ShortcutService {
    pub fn new(
        store: Arc<dyn SettingsStore>,
        registrar: Arc<dyn HotkeyRegistrar>,
        settings: Settings,
    ) -> Self {
        Self {
            store,
            registrar,
            state: Mutex::new(State {
                settings,
                is_paused: false,
                failures: Vec::new(),
            }),
        }
    }

    pub fn list(&self) -> Vec<Shortcut> {
        self.lock().settings.shortcuts.clone()
    }

    pub fn get(&self, id: ShortcutId) -> AppResult<Shortcut> {
        let state = self.lock();
        let index = position_of(&state.settings, id)?;
        Ok(state.settings.shortcuts[index].clone())
    }

    pub fn register_enabled(&self) {
        let mut guard = self.lock();
        let state = &mut *guard;
        state.failures = self.register_each(enabled_shortcuts(&state.settings));
    }

    pub fn registration_failures(&self) -> Vec<RegistrationFailure> {
        self.lock().failures.clone()
    }

    pub fn add(&self, draft: ShortcutDraft) -> AppResult<Shortcut> {
        let mut state = self.lock();
        ensure_hotkey_is_available(&state.settings, draft.hotkey, None)?;
        let shortcut = Shortcut {
            id: ShortcutId::generate(),
            label: draft.label,
            hotkey: draft.hotkey,
            action: draft.action,
            is_enabled: true,
        };
        let is_paused = state.is_paused;
        self.activate(is_paused, &shortcut)?;

        let mut next = state.settings.clone();
        next.shortcuts.push(shortcut.clone());
        self.save_or_undo(&mut state, next, || {
            self.deactivate_quietly(is_paused, &shortcut);
        })?;
        Ok(shortcut)
    }

    pub fn update(&self, id: ShortcutId, draft: ShortcutDraft) -> AppResult<Shortcut> {
        let mut state = self.lock();
        let index = position_of(&state.settings, id)?;
        ensure_hotkey_is_available(&state.settings, draft.hotkey, Some(id))?;
        let current = state.settings.shortcuts[index].clone();
        let updated = Shortcut {
            id,
            label: draft.label,
            hotkey: draft.hotkey,
            action: draft.action,
            is_enabled: current.is_enabled,
        };
        let is_paused = state.is_paused;
        let is_rebinding = current.is_enabled && current.hotkey != updated.hotkey;
        if is_rebinding {
            self.rebind(is_paused, &current, &updated)?;
        }

        let mut next = state.settings.clone();
        next.shortcuts[index] = updated.clone();
        self.save_or_undo(&mut state, next, || {
            if is_rebinding {
                let _ = self.rebind(is_paused, &updated, &current);
            }
        })?;
        if current.hotkey != updated.hotkey {
            state.forget_failure(id);
        }
        Ok(updated)
    }

    pub fn remove(&self, id: ShortcutId) -> AppResult<()> {
        let mut state = self.lock();
        let index = position_of(&state.settings, id)?;
        let removed = state.settings.shortcuts[index].clone();
        let is_paused = state.is_paused;
        if removed.is_enabled {
            self.deactivate(is_paused, &removed)?;
        }

        let mut next = state.settings.clone();
        next.shortcuts.remove(index);
        self.save_or_undo(&mut state, next, || {
            if removed.is_enabled {
                self.activate_quietly(is_paused, &removed);
            }
        })?;
        state.forget_failure(id);
        Ok(())
    }

    pub fn set_enabled(&self, id: ShortcutId, is_enabled: bool) -> AppResult<Shortcut> {
        let mut state = self.lock();
        let index = position_of(&state.settings, id)?;
        let current = state.settings.shortcuts[index].clone();
        if current.is_enabled == is_enabled {
            return Ok(current);
        }
        let toggled = Shortcut {
            is_enabled,
            ..current.clone()
        };
        let is_paused = state.is_paused;
        self.apply_enabled_state(is_paused, &toggled)?;

        let mut next = state.settings.clone();
        next.shortcuts[index] = toggled.clone();
        self.save_or_undo(&mut state, next, || {
            let _ = self.apply_enabled_state(is_paused, &current);
        })?;
        state.forget_failure(id);
        Ok(toggled)
    }

    pub fn pause_all(&self) -> AppResult<()> {
        let mut state = self.lock();
        if state.is_paused {
            return Ok(());
        }
        state.is_paused = true;
        enabled_shortcuts(&state.settings)
            .try_for_each(|shortcut| self.registrar.unregister(shortcut.hotkey))
    }

    pub fn resume_all(&self) -> Vec<RegistrationFailure> {
        let mut state = self.lock();
        if !state.is_paused {
            return Vec::new();
        }
        state.is_paused = false;
        let state = &mut *state;
        state.failures = self.register_each(enabled_shortcuts(&state.settings));
        state.failures.clone()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save_or_undo(
        &self,
        state: &mut State,
        next: Settings,
        undo: impl FnOnce(),
    ) -> AppResult<()> {
        if let Err(error) = self.store.save(&next) {
            undo();
            return Err(error);
        }
        state.settings = next;
        Ok(())
    }

    fn register_each<'a>(
        &self,
        shortcuts: impl Iterator<Item = &'a Shortcut>,
    ) -> Vec<RegistrationFailure> {
        shortcuts
            .filter_map(|shortcut| {
                self.register(shortcut)
                    .err()
                    .map(|error| RegistrationFailure {
                        shortcut_id: shortcut.id,
                        error,
                    })
            })
            .collect()
    }

    fn register(&self, shortcut: &Shortcut) -> AppResult<()> {
        ensure_hotkey_is_not_reserved(shortcut.hotkey)?;
        self.registrar.register(shortcut.hotkey, shortcut.id)
    }

    fn activate(&self, is_paused: bool, shortcut: &Shortcut) -> AppResult<()> {
        self.register(shortcut)?;
        if is_paused {
            self.registrar.unregister(shortcut.hotkey)
        } else {
            Ok(())
        }
    }

    fn deactivate(&self, is_paused: bool, shortcut: &Shortcut) -> AppResult<()> {
        if is_paused {
            Ok(())
        } else {
            self.registrar.unregister(shortcut.hotkey)
        }
    }

    fn activate_quietly(&self, is_paused: bool, shortcut: &Shortcut) {
        let _ = self.activate(is_paused, shortcut);
    }

    fn deactivate_quietly(&self, is_paused: bool, shortcut: &Shortcut) {
        let _ = self.deactivate(is_paused, shortcut);
    }

    fn apply_enabled_state(&self, is_paused: bool, shortcut: &Shortcut) -> AppResult<()> {
        if shortcut.is_enabled {
            self.activate(is_paused, shortcut)
        } else {
            self.deactivate(is_paused, shortcut)
        }
    }

    fn rebind(&self, is_paused: bool, from: &Shortcut, to: &Shortcut) -> AppResult<()> {
        self.deactivate(is_paused, from)?;
        self.activate(is_paused, to)
            .inspect_err(|_| self.activate_quietly(is_paused, from))
    }
}

fn position_of(settings: &Settings, id: ShortcutId) -> AppResult<usize> {
    settings
        .shortcuts
        .iter()
        .position(|shortcut| shortcut.id == id)
        .ok_or_else(|| AppError::ShortcutNotFound(id.to_string()))
}

fn ensure_hotkey_is_available(
    settings: &Settings,
    hotkey: Hotkey,
    owner: Option<ShortcutId>,
) -> AppResult<()> {
    ensure_hotkey_is_not_reserved(hotkey)?;
    ensure_hotkey_is_free(settings, hotkey, owner)
}

fn ensure_hotkey_is_not_reserved(hotkey: Hotkey) -> AppResult<()> {
    if hotkey.is_reserved_by_system() {
        Err(AppError::ReservedHotkey(hotkey.to_string()))
    } else {
        Ok(())
    }
}

fn ensure_hotkey_is_free(
    settings: &Settings,
    hotkey: Hotkey,
    owner: Option<ShortcutId>,
) -> AppResult<()> {
    let is_used = settings
        .shortcuts
        .iter()
        .any(|shortcut| shortcut.hotkey == hotkey && Some(shortcut.id) != owner);
    if is_used {
        Err(AppError::DuplicateHotkey(hotkey.to_string()))
    } else {
        Ok(())
    }
}

fn enabled_shortcuts(settings: &Settings) -> impl Iterator<Item = &Shortcut> {
    settings
        .shortcuts
        .iter()
        .filter(|shortcut| shortcut.is_enabled)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{ShortcutDraft, ShortcutService};
    use crate::domain::{Action, Hotkey, Settings, Shortcut, ShortcutId};
    use crate::error::AppError;
    use crate::services::fakes::{FakeRegistrar, FakeStore};

    fn hotkey(text: &str) -> Hotkey {
        text.parse().unwrap()
    }

    fn draft(text: &str) -> ShortcutDraft {
        ShortcutDraft {
            label: "Email".to_owned(),
            hotkey: hotkey(text),
            action: Action::PasteText {
                text: "me@example.com".to_owned(),
            },
        }
    }

    fn service(store: &Arc<FakeStore>, registrar: &Arc<FakeRegistrar>) -> ShortcutService {
        ShortcutService::new(store.clone(), registrar.clone(), Settings::default())
    }

    #[test]
    fn add_registers_and_saves() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);

        let shortcut = service.add(draft("Ctrl+Shift+Digit2")).unwrap();

        assert_eq!(
            registrar.registered().get(&hotkey("Ctrl+Shift+Digit2")),
            Some(&shortcut.id)
        );
        assert_eq!(store.saved().unwrap().shortcuts, [shortcut]);
    }

    #[test]
    fn add_rejects_reserved_hotkey_without_registering_or_saving() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);

        let error = service.add(draft("Ctrl+KeyC")).unwrap_err();

        assert!(matches!(error, AppError::ReservedHotkey(_)));
        assert!(registrar.registered().is_empty());
        assert_eq!(store.saved(), None);
    }

    #[test]
    fn register_enabled_skips_a_stored_reserved_hotkey_and_it_can_still_be_removed() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let reserved = Shortcut {
            id: ShortcutId::generate(),
            label: "Copy".to_owned(),
            hotkey: hotkey("Ctrl+KeyC"),
            action: Action::PasteText {
                text: "x".to_owned(),
            },
            is_enabled: true,
        };
        let settings = Settings {
            shortcuts: vec![reserved.clone()],
            ..Settings::default()
        };
        let service = ShortcutService::new(store.clone(), registrar.clone(), settings);

        service.register_enabled();

        let failures = service.registration_failures();
        assert_eq!(failures.len(), 1);
        assert!(matches!(failures[0].error, AppError::ReservedHotkey(_)));
        assert!(registrar.registered().is_empty());
        service.remove(reserved.id).unwrap();
        assert_eq!(service.list(), []);
        assert!(service.registration_failures().is_empty());
    }

    #[test]
    fn moving_a_failed_shortcut_to_a_free_hotkey_clears_its_failure() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let reserved = Shortcut {
            id: ShortcutId::generate(),
            label: "Copy".to_owned(),
            hotkey: hotkey("Ctrl+KeyC"),
            action: Action::PasteText {
                text: "x".to_owned(),
            },
            is_enabled: true,
        };
        let settings = Settings {
            shortcuts: vec![reserved.clone()],
            ..Settings::default()
        };
        let service = ShortcutService::new(store, registrar.clone(), settings);
        service.register_enabled();

        service
            .update(reserved.id, draft("Ctrl+Shift+KeyC"))
            .unwrap();

        assert!(service.registration_failures().is_empty());
        assert_eq!(
            registrar.registered().get(&hotkey("Ctrl+Shift+KeyC")),
            Some(&reserved.id)
        );
    }

    #[test]
    fn add_rejects_hotkey_already_used_in_klid() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);
        service.add(draft("Ctrl+Shift+Digit2")).unwrap();

        let result = service.add(draft("Ctrl+Shift+Digit2"));

        assert!(matches!(result, Err(AppError::DuplicateHotkey(_))));
        assert_eq!(service.list().len(), 1);
    }

    #[test]
    fn add_saves_nothing_when_registration_fails() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::with_taken(hotkey("Ctrl+Shift+Digit2")));
        let service = service(&store, &registrar);

        let result = service.add(draft("Ctrl+Shift+Digit2"));

        assert!(matches!(result, Err(AppError::HotkeyTaken(_))));
        assert!(store.saved().is_none());
        assert_eq!(service.list(), []);
    }

    #[test]
    fn add_releases_registration_when_save_fails() {
        let store = Arc::new(FakeStore::failing());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);

        let result = service.add(draft("Ctrl+Shift+Digit2"));

        assert!(matches!(result, Err(AppError::Storage(_))));
        assert!(registrar.registered().is_empty());
        assert_eq!(service.list(), []);
    }

    #[test]
    fn update_moves_registration_to_new_hotkey() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);
        let shortcut = service.add(draft("Ctrl+Shift+Digit2")).unwrap();

        service.update(shortcut.id, draft("Ctrl+Alt+KeyE")).unwrap();

        let registered = registrar.registered();
        assert_eq!(registered.len(), 1);
        assert_eq!(registered.get(&hotkey("Ctrl+Alt+KeyE")), Some(&shortcut.id));
    }

    #[test]
    fn update_keeps_old_registration_when_new_hotkey_is_taken() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::with_taken(hotkey("Ctrl+Alt+KeyE")));
        let service = service(&store, &registrar);
        let shortcut = service.add(draft("Ctrl+Shift+Digit2")).unwrap();

        let result = service.update(shortcut.id, draft("Ctrl+Alt+KeyE"));

        assert!(matches!(result, Err(AppError::HotkeyTaken(_))));
        assert_eq!(
            registrar.registered().get(&hotkey("Ctrl+Shift+Digit2")),
            Some(&shortcut.id)
        );
        assert_eq!(service.list(), [shortcut]);
    }

    #[test]
    fn remove_releases_registration() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);
        let shortcut = service.add(draft("Ctrl+Shift+Digit2")).unwrap();

        service.remove(shortcut.id).unwrap();

        assert!(registrar.registered().is_empty());
        assert_eq!(store.saved().unwrap().shortcuts, []);
    }

    #[test]
    fn set_enabled_releases_and_restores_registration() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);
        let shortcut = service.add(draft("Ctrl+Shift+Digit2")).unwrap();

        service.set_enabled(shortcut.id, false).unwrap();
        assert!(registrar.registered().is_empty());
        assert!(!store.saved().unwrap().shortcuts[0].is_enabled);

        service.set_enabled(shortcut.id, true).unwrap();
        assert_eq!(registrar.registered().len(), 1);
    }

    #[test]
    fn pause_then_resume_restores_previous_state() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);
        service.add(draft("Ctrl+Shift+Digit2")).unwrap();
        let disabled = service.add(draft("Ctrl+Shift+Digit3")).unwrap();
        service.set_enabled(disabled.id, false).unwrap();
        let before = registrar.registered();

        service.pause_all().unwrap();
        assert!(registrar.registered().is_empty());

        let failures = service.resume_all();
        assert!(failures.is_empty());
        assert_eq!(registrar.registered(), before);
    }

    #[test]
    fn add_while_paused_checks_availability_without_registering() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);
        service.pause_all().unwrap();

        service.add(draft("Ctrl+Shift+Digit2")).unwrap();
        assert!(registrar.registered().is_empty());

        service.resume_all();
        assert_eq!(registrar.registered().len(), 1);
    }

    #[test]
    fn register_enabled_reports_taken_hotkeys() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let shortcut = service(&store, &registrar)
            .add(draft("Ctrl+Shift+Digit2"))
            .unwrap();
        let blocked = Arc::new(FakeRegistrar::with_taken(shortcut.hotkey));
        let restarted = ShortcutService::new(store.clone(), blocked, store.saved().unwrap());

        restarted.register_enabled();

        let failures = restarted.registration_failures();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].shortcut_id, shortcut.id);
        assert!(matches!(failures[0].error, AppError::HotkeyTaken(_)));
    }

    #[test]
    fn disabling_a_failed_shortcut_clears_its_failure() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let shortcut = service(&store, &registrar)
            .add(draft("Ctrl+Shift+Digit2"))
            .unwrap();
        let blocked = Arc::new(FakeRegistrar::with_taken(shortcut.hotkey));
        let restarted = ShortcutService::new(store.clone(), blocked, store.saved().unwrap());
        restarted.register_enabled();

        restarted.set_enabled(shortcut.id, false).unwrap();

        assert!(restarted.registration_failures().is_empty());
    }

    #[test]
    fn unknown_id_is_reported() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);

        assert!(matches!(
            service.get(ShortcutId::generate()),
            Err(AppError::ShortcutNotFound(_))
        ));
    }
}
