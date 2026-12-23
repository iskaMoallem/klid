use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::domain::{
    Action, Hotkey, InterceptionTarget, Shortcut, ShortcutId, active_overrides,
    recording_interceptions,
};
use crate::error::{AppError, AppResult};
use crate::services::ports::{HotkeyRegistrar, SystemHotkeyInterceptor};
use crate::services::shared_settings::SharedSettings;

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutDraft {
    pub label: String,
    pub hotkey: Hotkey,
    pub action: Action,
    pub overrides_system: bool,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RegistrationFailure {
    pub shortcut_id: ShortcutId,
    pub error: AppError,
}

pub struct ShortcutService {
    settings: Arc<SharedSettings>,
    registrar: Arc<dyn HotkeyRegistrar>,
    interceptor: Arc<dyn SystemHotkeyInterceptor>,
    state: Mutex<State>,
}

struct State {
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
        settings: Arc<SharedSettings>,
        registrar: Arc<dyn HotkeyRegistrar>,
        interceptor: Arc<dyn SystemHotkeyInterceptor>,
    ) -> Self {
        Self {
            settings,
            registrar,
            interceptor,
            state: Mutex::new(State {
                is_paused: false,
                failures: Vec::new(),
            }),
        }
    }

    pub fn list(&self) -> Vec<Shortcut> {
        self.settings.snapshot().shortcuts
    }

    pub fn get(&self, id: ShortcutId) -> AppResult<Shortcut> {
        let mut shortcuts = self.list();
        let index = position_of(&shortcuts, id)?;
        Ok(shortcuts.swap_remove(index))
    }

    pub fn register_enabled(&self) {
        let mut state = self.lock();
        state.failures = self.register_each(&self.list());
        self.sync_overrides(&mut state);
    }

    pub fn registration_failures(&self) -> Vec<RegistrationFailure> {
        self.lock().failures.clone()
    }

    pub fn add(&self, draft: ShortcutDraft) -> AppResult<Shortcut> {
        let mut state = self.lock();
        let mut shortcuts = self.list();
        ensure_hotkey_is_available(&shortcuts, draft.hotkey, None)?;
        let shortcut = Shortcut {
            id: ShortcutId::generate(),
            label: draft.label,
            hotkey: draft.hotkey,
            action: draft.action,
            is_enabled: true,
            overrides_system: draft.overrides_system,
        };
        let is_paused = state.is_paused;
        self.activate(is_paused, &shortcut)?;

        shortcuts.push(shortcut.clone());
        self.save_or_undo(shortcuts, || {
            self.deactivate_quietly(is_paused, &shortcut);
        })?;
        self.sync_overrides(&mut state);
        Ok(shortcut)
    }

    pub fn update(&self, id: ShortcutId, draft: ShortcutDraft) -> AppResult<Shortcut> {
        let mut state = self.lock();
        let mut shortcuts = self.list();
        let index = position_of(&shortcuts, id)?;
        ensure_hotkey_is_available(&shortcuts, draft.hotkey, Some(id))?;
        let current = shortcuts[index].clone();
        let updated = Shortcut {
            id,
            label: draft.label,
            hotkey: draft.hotkey,
            action: draft.action,
            is_enabled: current.is_enabled,
            overrides_system: draft.overrides_system,
        };
        let is_paused = state.is_paused;
        let is_moving = current.hotkey != updated.hotkey
            || current.overrides_system != updated.overrides_system;
        let is_rebinding = current.is_enabled && (is_moving || !current.action.is_supported());
        if is_rebinding {
            self.rebind(is_paused, &current, &updated)?;
        }

        shortcuts[index] = updated.clone();
        self.save_or_undo(shortcuts, || {
            if is_rebinding {
                let _ = self.rebind(is_paused, &updated, &current);
            }
        })?;
        if is_rebinding || is_moving {
            state.forget_failure(id);
        }
        self.sync_overrides(&mut state);
        Ok(updated)
    }

    pub fn remove(&self, id: ShortcutId) -> AppResult<()> {
        let mut state = self.lock();
        let mut shortcuts = self.list();
        let index = position_of(&shortcuts, id)?;
        let removed = shortcuts.remove(index);
        let is_paused = state.is_paused;
        if removed.is_enabled {
            self.deactivate(is_paused, &removed)?;
        }

        self.save_or_undo(shortcuts, || {
            if removed.is_enabled {
                self.activate_quietly(is_paused, &removed);
            }
        })?;
        state.forget_failure(id);
        self.sync_overrides(&mut state);
        Ok(())
    }

    pub fn set_enabled(&self, id: ShortcutId, is_enabled: bool) -> AppResult<Shortcut> {
        let mut state = self.lock();
        let mut shortcuts = self.list();
        let index = position_of(&shortcuts, id)?;
        let current = shortcuts[index].clone();
        if current.is_enabled == is_enabled {
            return Ok(current);
        }
        let toggled = Shortcut {
            is_enabled,
            ..current.clone()
        };
        let is_paused = state.is_paused;
        self.apply_enabled_state(is_paused, &toggled)?;

        shortcuts[index] = toggled.clone();
        self.save_or_undo(shortcuts, || {
            let _ = self.apply_enabled_state(is_paused, &current);
        })?;
        state.forget_failure(id);
        self.sync_overrides(&mut state);
        Ok(toggled)
    }

    pub fn pause_all(&self) -> AppResult<()> {
        let mut state = self.lock();
        if state.is_paused {
            return Ok(());
        }
        state.is_paused = true;
        let released = enabled(&self.list()).try_for_each(|shortcut| self.release(shortcut));
        let intercepted = self
            .interceptor
            .set_interceptions(recording_interceptions());
        released.and(intercepted)
    }

    pub fn resume_all(&self) -> Vec<RegistrationFailure> {
        let mut state = self.lock();
        if !state.is_paused {
            return Vec::new();
        }
        state.is_paused = false;
        state.failures = self.register_each(&self.list());
        self.sync_overrides(&mut state);
        state.failures.clone()
    }

    pub fn check_hotkey(&self, hotkey: Hotkey, owner: Option<ShortcutId>) -> AppResult<()> {
        let _state = self.lock();
        let shortcuts = self.list();
        ensure_hotkey_is_available(&shortcuts, hotkey, owner)?;
        if shortcuts.iter().any(|shortcut| shortcut.hotkey == hotkey) {
            return Ok(());
        }
        self.registrar.register(hotkey, ShortcutId::generate())?;
        self.registrar.unregister(hotkey)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save_or_undo(&self, shortcuts: Vec<Shortcut>, undo: impl FnOnce()) -> AppResult<()> {
        self.settings
            .update(|settings| settings.shortcuts = shortcuts)
            .inspect_err(|_| undo())
    }

    fn register_each(&self, shortcuts: &[Shortcut]) -> Vec<RegistrationFailure> {
        enabled(shortcuts)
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

    fn sync_overrides(&self, state: &mut State) {
        if state.is_paused {
            return;
        }
        let overrides = active_overrides(&self.list());
        let ids: Vec<ShortcutId> = overrides
            .iter()
            .filter_map(|item| match item.target {
                InterceptionTarget::Shortcut(shortcut_id) => Some(shortcut_id),
                InterceptionTarget::Recorder => None,
            })
            .collect();
        state
            .failures
            .retain(|failure| !ids.contains(&failure.shortcut_id));
        if let Err(error) = self.interceptor.set_interceptions(overrides) {
            state
                .failures
                .extend(ids.into_iter().map(|shortcut_id| RegistrationFailure {
                    shortcut_id,
                    error: error.clone(),
                }));
        }
    }

    fn register(&self, shortcut: &Shortcut) -> AppResult<()> {
        ensure_action_is_supported(&shortcut.action)?;
        ensure_hotkey_is_not_reserved(shortcut.hotkey)?;
        if shortcut.overrides_system {
            Ok(())
        } else {
            self.registrar.register(shortcut.hotkey, shortcut.id)
        }
    }

    fn release(&self, shortcut: &Shortcut) -> AppResult<()> {
        if shortcut.overrides_system {
            Ok(())
        } else {
            self.registrar.unregister(shortcut.hotkey)
        }
    }

    fn activate(&self, is_paused: bool, shortcut: &Shortcut) -> AppResult<()> {
        self.register(shortcut)?;
        if is_paused {
            self.release(shortcut)
        } else {
            Ok(())
        }
    }

    fn deactivate(&self, is_paused: bool, shortcut: &Shortcut) -> AppResult<()> {
        if is_paused {
            Ok(())
        } else {
            self.release(shortcut)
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

fn position_of(shortcuts: &[Shortcut], id: ShortcutId) -> AppResult<usize> {
    shortcuts
        .iter()
        .position(|shortcut| shortcut.id == id)
        .ok_or_else(|| AppError::ShortcutNotFound(id.to_string()))
}

fn ensure_hotkey_is_available(
    shortcuts: &[Shortcut],
    hotkey: Hotkey,
    owner: Option<ShortcutId>,
) -> AppResult<()> {
    ensure_hotkey_is_not_reserved(hotkey)?;
    ensure_hotkey_is_free(shortcuts, hotkey, owner)
}

fn ensure_action_is_supported(action: &Action) -> AppResult<()> {
    if action.is_supported() {
        Ok(())
    } else {
        Err(AppError::UnsupportedAction)
    }
}

fn ensure_hotkey_is_not_reserved(hotkey: Hotkey) -> AppResult<()> {
    if hotkey.is_reserved_by_system() {
        Err(AppError::ReservedHotkey(hotkey.to_string()))
    } else {
        Ok(())
    }
}

fn ensure_hotkey_is_free(
    shortcuts: &[Shortcut],
    hotkey: Hotkey,
    owner: Option<ShortcutId>,
) -> AppResult<()> {
    let is_used = shortcuts
        .iter()
        .any(|shortcut| shortcut.hotkey == hotkey && Some(shortcut.id) != owner);
    if is_used {
        Err(AppError::DuplicateHotkey(hotkey.to_string()))
    } else {
        Ok(())
    }
}

fn enabled(shortcuts: &[Shortcut]) -> impl Iterator<Item = &Shortcut> {
    shortcuts.iter().filter(|shortcut| shortcut.is_enabled)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{ShortcutDraft, ShortcutService};
    use crate::domain::{
        Action, Hotkey, InterceptionTarget, Settings, Shortcut, ShortcutId, recording_interceptions,
    };
    use crate::error::AppError;
    use crate::services::fakes::{FakeInterceptor, FakeRegistrar, FakeStore};
    use crate::services::shared_settings::SharedSettings;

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
            overrides_system: false,
        }
    }

    fn overriding_draft(text: &str) -> ShortcutDraft {
        ShortcutDraft {
            overrides_system: true,
            ..draft(text)
        }
    }

    fn service_intercepting(
        store: &Arc<FakeStore>,
        registrar: &Arc<FakeRegistrar>,
        interceptor: &Arc<FakeInterceptor>,
        settings: Settings,
    ) -> ShortcutService {
        ShortcutService::new(
            Arc::new(SharedSettings::new(store.clone(), settings)),
            registrar.clone(),
            interceptor.clone(),
        )
    }

    fn service_with(
        store: &Arc<FakeStore>,
        registrar: &Arc<FakeRegistrar>,
        settings: Settings,
    ) -> ShortcutService {
        service_intercepting(
            store,
            registrar,
            &Arc::new(FakeInterceptor::new()),
            settings,
        )
    }

    fn service(store: &Arc<FakeStore>, registrar: &Arc<FakeRegistrar>) -> ShortcutService {
        service_with(store, registrar, Settings::default())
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
            overrides_system: false,
        };
        let settings = Settings {
            shortcuts: vec![reserved.clone()],
            ..Settings::default()
        };
        let service = service_with(&store, &registrar, settings);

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
            overrides_system: false,
        };
        let settings = Settings {
            shortcuts: vec![reserved.clone()],
            ..Settings::default()
        };
        let service = service_with(&store, &registrar, settings);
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
        let restarted = service_with(&store, &blocked, store.saved().unwrap());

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
        let restarted = service_with(&store, &blocked, store.saved().unwrap());
        restarted.register_enabled();

        restarted.set_enabled(shortcut.id, false).unwrap();

        assert!(restarted.registration_failures().is_empty());
    }

    fn unsupported_shortcut() -> Shortcut {
        Shortcut {
            id: ShortcutId::generate(),
            label: "Future".to_owned(),
            hotkey: hotkey("Ctrl+Shift+KeyF"),
            action: Action::Unsupported {
                original: r#"{"type":"future"}"#.to_owned(),
            },
            is_enabled: true,
            overrides_system: false,
        }
    }

    #[test]
    fn an_unsupported_shortcut_stays_inactive_and_is_reported() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let unsupported = unsupported_shortcut();
        let settings = Settings {
            shortcuts: vec![unsupported.clone()],
            ..Settings::default()
        };
        let service = service_with(&store, &registrar, settings);

        service.register_enabled();

        assert!(registrar.registered().is_empty());
        let failures = service.registration_failures();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].shortcut_id, unsupported.id);
        assert!(matches!(failures[0].error, AppError::UnsupportedAction));
    }

    #[test]
    fn an_unsupported_shortcut_can_be_replaced_by_a_supported_action() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let unsupported = unsupported_shortcut();
        let settings = Settings {
            shortcuts: vec![unsupported.clone()],
            ..Settings::default()
        };
        let service = service_with(&store, &registrar, settings);
        service.register_enabled();

        service
            .update(unsupported.id, draft("Ctrl+Shift+KeyF"))
            .unwrap();

        assert!(service.registration_failures().is_empty());
        assert_eq!(registrar.registered().len(), 1);
    }

    fn intercepted(interceptor: &FakeInterceptor) -> Vec<(Hotkey, InterceptionTarget)> {
        interceptor
            .interceptions()
            .into_iter()
            .map(|item| (item.hotkey, item.target))
            .collect()
    }

    fn for_shortcut(shortcut: &Shortcut) -> (Hotkey, InterceptionTarget) {
        (shortcut.hotkey, InterceptionTarget::Shortcut(shortcut.id))
    }

    #[test]
    fn a_normal_shortcut_is_registered_and_not_intercepted() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());

        service.add(draft("Ctrl+Alt+KeyE")).unwrap();

        assert_eq!(registrar.registered().len(), 1);
        assert_eq!(interceptor.interceptions(), []);
    }

    #[test]
    fn an_overriding_shortcut_is_intercepted_and_not_registered() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::with_taken(hotkey("Win+KeyV")));
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());

        let shortcut = service.add(overriding_draft("Win+KeyV")).unwrap();

        assert!(registrar.registered().is_empty());
        assert_eq!(intercepted(&interceptor), [for_shortcut(&shortcut)]);
        assert!(store.saved().unwrap().shortcuts[0].overrides_system);
    }

    #[test]
    fn a_hotkey_that_cannot_be_overridden_is_rejected() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());

        let error = service.add(overriding_draft("Win+KeyL")).unwrap_err();

        assert!(matches!(error, AppError::ReservedHotkey(_)));
        assert_eq!(interceptor.interceptions(), []);
        assert_eq!(store.saved(), None);
    }

    #[test]
    fn removing_the_last_override_removes_the_hook() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());
        let shortcut = service.add(overriding_draft("Win+KeyV")).unwrap();

        service.remove(shortcut.id).unwrap();

        assert_eq!(interceptor.interceptions(), []);
    }

    #[test]
    fn disabling_an_override_removes_it_from_the_hook() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());
        let shortcut = service.add(overriding_draft("Win+KeyV")).unwrap();

        service.set_enabled(shortcut.id, false).unwrap();

        assert_eq!(interceptor.interceptions(), []);
    }

    #[test]
    fn turning_an_override_into_a_normal_shortcut_moves_it_to_the_registrar() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());
        let shortcut = service.add(overriding_draft("Ctrl+Alt+KeyE")).unwrap();

        service.update(shortcut.id, draft("Ctrl+Alt+KeyE")).unwrap();

        assert_eq!(interceptor.interceptions(), []);
        assert_eq!(
            registrar.registered().get(&hotkey("Ctrl+Alt+KeyE")),
            Some(&shortcut.id)
        );
    }

    #[test]
    fn pausing_hands_the_windows_shortcuts_to_the_recorder_and_resuming_restores_overrides() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());
        let shortcut = service.add(overriding_draft("Win+KeyV")).unwrap();

        service.pause_all().unwrap();
        assert_eq!(interceptor.interceptions(), recording_interceptions());

        service.resume_all();
        assert_eq!(intercepted(&interceptor), [for_shortcut(&shortcut)]);
    }

    #[test]
    fn saving_an_override_while_recording_keeps_the_recorder_interceptions() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::new());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());
        service.pause_all().unwrap();

        let shortcut = service.add(overriding_draft("Win+KeyV")).unwrap();
        assert_eq!(interceptor.interceptions(), recording_interceptions());

        service.resume_all();
        assert_eq!(intercepted(&interceptor), [for_shortcut(&shortcut)]);
    }

    #[test]
    fn a_hook_that_cannot_be_installed_is_reported_for_each_override() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let interceptor = Arc::new(FakeInterceptor::failing());
        let service = service_intercepting(&store, &registrar, &interceptor, Settings::default());

        let shortcut = service.add(overriding_draft("Win+KeyV")).unwrap();

        let failures = service.registration_failures();
        assert_eq!(failures.len(), 1);
        assert_eq!(failures[0].shortcut_id, shortcut.id);
        assert!(matches!(failures[0].error, AppError::Platform(_)));
    }

    #[test]
    fn checking_a_hotkey_reports_one_taken_by_another_program() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::with_taken(hotkey("Ctrl+Alt+KeyT")));
        let service = service(&store, &registrar);

        let result = service.check_hotkey(hotkey("Ctrl+Alt+KeyT"), None);

        assert!(matches!(result, Err(AppError::HotkeyTaken(_))));
    }

    #[test]
    fn checking_a_free_hotkey_leaves_nothing_registered() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);

        service.check_hotkey(hotkey("Ctrl+Alt+KeyT"), None).unwrap();

        assert!(registrar.registered().is_empty());
    }

    #[test]
    fn checking_a_shortcut_against_its_own_hotkey_succeeds() {
        let store = Arc::new(FakeStore::new());
        let registrar = Arc::new(FakeRegistrar::new());
        let service = service(&store, &registrar);
        let shortcut = service.add(draft("Ctrl+Alt+KeyT")).unwrap();

        service
            .check_hotkey(shortcut.hotkey, Some(shortcut.id))
            .unwrap();
        let other = service.check_hotkey(shortcut.hotkey, None);

        assert!(matches!(other, Err(AppError::DuplicateHotkey(_))));
        assert_eq!(registrar.registered().len(), 1);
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
