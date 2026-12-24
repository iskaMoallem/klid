use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, MutexGuard, PoisonError, RwLock};
use std::thread::{self, JoinHandle};

use ::windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use ::windows::Win32::System::LibraryLoader::GetModuleHandleW;
use ::windows::Win32::System::Threading::GetCurrentThreadId;
use ::windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG,
    PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use super::keyboard;
use super::virtual_keys::key_from_virtual_key;
use crate::domain::{Hotkey, Interception, InterceptionTarget, Modifier};
use crate::error::{AppError, AppResult};
use crate::services::ports::SystemHotkeyInterceptor;

const BLOCK: LRESULT = LRESULT(1);

struct Hit {
    interception: Interception,
    masks_menu: bool,
}

struct Table {
    targets: HashMap<Hotkey, InterceptionTarget>,
    hits: Sender<Hit>,
}

static TABLE: RwLock<Option<Table>> = RwLock::new(None);
static BLOCKED_KEYS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

struct HookThread {
    thread_id: u32,
    handle: JoinHandle<()>,
}

pub struct KeyboardHookInterceptor {
    hook_thread: Mutex<Option<HookThread>>,
    hits: Sender<Hit>,
}

impl KeyboardHookInterceptor {
    pub fn new(on_hit: impl Fn(Interception) + Send + 'static) -> Self {
        let (hits, received) = mpsc::channel::<Hit>();
        thread::spawn(move || {
            for hit in received {
                if hit.masks_menu {
                    let _ = keyboard::send_menu_mask();
                }
                on_hit(hit.interception);
            }
        });
        Self {
            hook_thread: Mutex::new(None),
            hits,
        }
    }

    fn hook_thread(&self) -> MutexGuard<'_, Option<HookThread>> {
        self.hook_thread
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl SystemHotkeyInterceptor for KeyboardHookInterceptor {
    fn set_interceptions(&self, interceptions: Vec<Interception>) -> AppResult<()> {
        let mut hook_thread = self.hook_thread();
        if interceptions.is_empty() {
            set_table(None);
            return hook_thread.take().map_or(Ok(()), stop);
        }
        set_table(Some(Table {
            targets: interceptions
                .into_iter()
                .map(|item| (item.hotkey, item.target))
                .collect(),
            hits: self.hits.clone(),
        }));
        if hook_thread.is_none() {
            *hook_thread = Some(start().inspect_err(|_| set_table(None))?);
        }
        Ok(())
    }
}

fn set_table(table: Option<Table>) {
    *TABLE.write().unwrap_or_else(PoisonError::into_inner) = table;
}

fn blocked_keys() -> MutexGuard<'static, Vec<u32>> {
    BLOCKED_KEYS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn start() -> AppResult<HookThread> {
    let (ready, installed) = mpsc::channel::<AppResult<u32>>();
    let handle = thread::spawn(move || run_hook_thread(&ready));
    match installed.recv() {
        Ok(Ok(thread_id)) => Ok(HookThread { thread_id, handle }),
        Ok(Err(error)) => {
            let _ = handle.join();
            Err(error)
        }
        Err(error) => Err(AppError::platform(&error)),
    }
}

fn stop(hook_thread: HookThread) -> AppResult<()> {
    let posted =
        unsafe { PostThreadMessageW(hook_thread.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) };
    posted.map_err(|error| AppError::platform(&error))?;
    let _ = hook_thread.handle.join();
    blocked_keys().clear();
    Ok(())
}

fn run_hook_thread(ready: &Sender<AppResult<u32>>) {
    create_message_queue();
    let hook = match install_hook() {
        Ok(hook) => hook,
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    wait_for_quit();
    let _ = unsafe { UnhookWindowsHookEx(hook) };
}

fn create_message_queue() {
    let mut message = MSG::default();
    let _ = unsafe { PeekMessageW(&raw mut message, None, 0, 0, PM_NOREMOVE) };
}

fn install_hook() -> AppResult<HHOOK> {
    let module = unsafe { GetModuleHandleW(None) }.map_err(|error| AppError::platform(&error))?;
    unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook_procedure),
            Some(HINSTANCE::from(module)),
            0,
        )
    }
    .map_err(|error| AppError::platform(&error))
}

fn wait_for_quit() {
    let mut message = MSG::default();
    while unsafe { GetMessageW(&raw mut message, None, 0, 0) }.0 > 0 {}
}

unsafe extern "system" fn hook_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if u32::try_from(code).is_ok_and(|code| code == HC_ACTION) {
        let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if should_block(wparam.0, event) {
            return BLOCK;
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn should_block(message: usize, event: &KBDLLHOOKSTRUCT) -> bool {
    let is_injected = event.flags.0 & LLKHF_INJECTED.0 != 0;
    if keyboard::is_sent_by_klid(is_injected, event.dwExtraInfo) {
        return false;
    }
    let Ok(message) = u32::try_from(message) else {
        return false;
    };
    match message {
        WM_KEYDOWN | WM_SYSKEYDOWN => on_key_down(event.vkCode),
        WM_KEYUP | WM_SYSKEYUP => on_key_up(event.vkCode),
        _ => false,
    }
}

fn on_key_down(virtual_key: u32) -> bool {
    let mut blocked = blocked_keys();
    if blocked.contains(&virtual_key) {
        return true;
    }
    let Some(key) = key_from_virtual_key(virtual_key) else {
        return false;
    };
    let Ok(hotkey) = Hotkey::new(keyboard::pressed_modifiers(), key) else {
        return false;
    };
    let table = TABLE.read().unwrap_or_else(PoisonError::into_inner);
    let Some(table) = table.as_ref() else {
        return false;
    };
    let Some(&target) = table.targets.get(&hotkey) else {
        return false;
    };
    blocked.push(virtual_key);
    let modifiers = hotkey.modifiers();
    let _ = table.hits.send(Hit {
        interception: Interception { hotkey, target },
        masks_menu: modifiers.contains(Modifier::Win) || modifiers.contains(Modifier::Alt),
    });
    true
}

fn on_key_up(virtual_key: u32) -> bool {
    let mut blocked = blocked_keys();
    let Some(index) = blocked.iter().position(|&key| key == virtual_key) else {
        return false;
    };
    blocked.swap_remove(index);
    true
}
