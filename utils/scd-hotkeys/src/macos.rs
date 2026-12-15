use std::collections::HashMap;
use std::ffi::{c_int, c_ulong, c_void};
use std::mem::size_of;
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, mpsc as std_mpsc};

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use tokio::sync::mpsc;

use crate::platform::MainThread;
use crate::registrar::{
    HotkeyBackend, KeyEvent, KeyState, RegisterError, Registrar, UnsupportedRegistrar,
};

type OsStatus = i32;
type FourCharCode = u32;
type OptionBits = u32;
type EventRef = *mut c_void;
type EventHandlerCallRef = *mut c_void;
type EventHandlerRef = *mut c_void;
type EventTargetRef = *mut c_void;
type EventHotKeyRef = *mut c_void;
type EventHandlerProcPtr =
    Option<unsafe extern "C" fn(EventHandlerCallRef, EventRef, *mut c_void) -> OsStatus>;

const HOTKEY_SIGNATURE: FourCharCode = u32::from_be_bytes(*b"scdh");
const K_EVENT_CLASS_KEYBOARD: FourCharCode = u32::from_be_bytes(*b"keyb");
const K_EVENT_PARAM_DIRECT_OBJECT: FourCharCode = u32::from_be_bytes(*b"----");
const TYPE_EVENT_HOT_KEY_ID: FourCharCode = u32::from_be_bytes(*b"hkid");
const K_EVENT_HOT_KEY_PRESSED: u32 = 5;
const K_EVENT_HOT_KEY_RELEASED: u32 = 6;
const K_EVENT_HOT_KEY_EXCLUSIVE: OptionBits = 1 << 0;
const NO_ERR: OsStatus = 0;
const EVENT_NOT_HANDLED_ERR: OsStatus = -9874;
const EVENT_HOT_KEY_EXISTS_ERR: OsStatus = -9878;

const CMD_KEY: u32 = 1 << 8;
const SHIFT_KEY: u32 = 1 << 9;
const OPTION_KEY: u32 = 1 << 11;
const CONTROL_KEY: u32 = 1 << 12;

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
struct EventHotKeyID {
    signature: FourCharCode,
    id: u32,
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
struct EventTypeSpec {
    event_class: FourCharCode,
    event_kind: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetEventDispatcherTarget() -> EventTargetRef;
    fn InstallEventHandler(
        in_target: EventTargetRef,
        in_handler: EventHandlerProcPtr,
        in_num_types: c_ulong,
        in_list: *const EventTypeSpec,
        in_user_data: *mut c_void,
        out_ref: *mut EventHandlerRef,
    ) -> OsStatus;
    fn RemoveEventHandler(in_handler_ref: EventHandlerRef) -> OsStatus;
    fn RegisterEventHotKey(
        in_hot_key_code: u32,
        in_hot_key_modifiers: u32,
        in_hot_key_id: EventHotKeyID,
        in_target: EventTargetRef,
        in_options: OptionBits,
        out_ref: *mut EventHotKeyRef,
    ) -> OsStatus;
    fn UnregisterEventHotKey(in_hot_key: EventHotKeyRef) -> OsStatus;
    fn GetEventParameter(
        in_event: EventRef,
        in_name: FourCharCode,
        in_desired_type: FourCharCode,
        out_actual_type: *mut FourCharCode,
        in_buffer_size: c_ulong,
        out_actual_size: *mut c_ulong,
        out_data: *mut c_void,
    ) -> OsStatus;
    fn GetEventKind(in_event: EventRef) -> u32;
}

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct CarbonPtr(*mut c_void);

unsafe impl Send for CarbonPtr {}

struct MacState {
    handler: Option<CarbonPtr>,
    hotkeys: HashMap<u32, CarbonPtr>,
    dropped: bool,
}

impl MacState {
    fn new() -> Self {
        Self {
            handler: None,
            hotkeys: HashMap::new(),
            dropped: false,
        }
    }
}

type SenderSlot = Mutex<Option<(u64, mpsc::UnboundedSender<KeyEvent>)>>;

static NEXT_GEN: AtomicU64 = AtomicU64::new(1);
static SENDER: OnceLock<SenderSlot> = OnceLock::new();

fn sender_slot() -> &'static SenderSlot {
    SENDER.get_or_init(|| Mutex::new(None))
}

fn set_sender(generation: u64, tx: mpsc::UnboundedSender<KeyEvent>) {
    *sender_slot().lock().unwrap_or_else(PoisonError::into_inner) = Some((generation, tx));
}

fn clear_sender(generation: u64) {
    let mut guard = sender_slot().lock().unwrap_or_else(PoisonError::into_inner);
    if guard.as_ref().is_some_and(|(cur, _)| *cur == generation) {
        *guard = None;
    }
}

unsafe extern "C" fn hotkey_handler(
    _next_handler: EventHandlerCallRef,
    event: EventRef,
    _user_data: *mut c_void,
) -> OsStatus {
    let mut hotkey_id = EventHotKeyID {
        signature: 0,
        id: 0,
    };
    let status = unsafe {
        GetEventParameter(
            event,
            K_EVENT_PARAM_DIRECT_OBJECT,
            TYPE_EVENT_HOT_KEY_ID,
            ptr::null_mut(),
            size_of::<EventHotKeyID>() as c_ulong,
            ptr::null_mut(),
            (&mut hotkey_id as *mut EventHotKeyID).cast::<c_void>(),
        )
    };
    if status != NO_ERR {
        return EVENT_NOT_HANDLED_ERR;
    }
    let sig = hotkey_id.signature;
    let id = hotkey_id.id;
    if sig != HOTKEY_SIGNATURE {
        return EVENT_NOT_HANDLED_ERR;
    }
    let state = match unsafe { GetEventKind(event) } {
        K_EVENT_HOT_KEY_PRESSED => KeyState::Pressed,
        K_EVENT_HOT_KEY_RELEASED => KeyState::Released,
        _ => return EVENT_NOT_HANDLED_ERR,
    };
    let guard = sender_slot().lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, tx)) = guard.as_ref() {
        let _ = tx.send(KeyEvent { id, state });
    }
    NO_ERR
}

fn ensure_handler(state: &mut MacState) -> Result<(), RegisterError> {
    if state.handler.is_some() {
        return Ok(());
    }
    let specs = [
        EventTypeSpec {
            event_class: K_EVENT_CLASS_KEYBOARD,
            event_kind: K_EVENT_HOT_KEY_PRESSED,
        },
        EventTypeSpec {
            event_class: K_EVENT_CLASS_KEYBOARD,
            event_kind: K_EVENT_HOT_KEY_RELEASED,
        },
    ];
    let mut handler_ref: EventHandlerRef = ptr::null_mut();
    let status = unsafe {
        InstallEventHandler(
            GetEventDispatcherTarget(),
            Some(hotkey_handler),
            specs.len() as c_ulong,
            specs.as_ptr(),
            ptr::null_mut(),
            &mut handler_ref,
        )
    };
    if status != NO_ERR || handler_ref.is_null() {
        tracing::warn!(status, "macos carbon hotkey handler install failed");
        return Err(RegisterError::Unsupported);
    }
    state.handler = Some(CarbonPtr(handler_ref));
    tracing::info!("macos carbon hotkey handler installed");
    Ok(())
}

fn cleanup_on_main(state: &mut MacState) {
    state.dropped = true;
    for (_, ptr) in state.hotkeys.drain() {
        unsafe {
            let _ = UnregisterEventHotKey(ptr.0);
        }
    }
    if let Some(handler) = state.handler.take() {
        unsafe {
            let _ = RemoveEventHandler(handler.0);
        }
    }
}

struct MacRegistrar {
    generation: u64,
    dispatch: MainThread,
    state: Arc<Mutex<MacState>>,
}

impl MacRegistrar {
    fn run_on_main<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut MacState) -> T + Send + 'static,
    ) -> Option<T> {
        let state = Arc::clone(&self.state);
        if is_main_thread() {
            let mut guard = state.lock().unwrap_or_else(PoisonError::into_inner);
            return Some(job(&mut guard));
        }
        let (tx, rx) = std_mpsc::channel();
        (self.dispatch)(Box::new(move || {
            let mut guard = state.lock().unwrap_or_else(PoisonError::into_inner);
            let _ = tx.send(job(&mut guard));
        }));
        rx.recv().ok()
    }
}

impl Registrar for MacRegistrar {
    fn backend(&self) -> HotkeyBackend {
        HotkeyBackend::Native
    }

    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let Some(scancode) = key_to_scancode(hotkey.key) else {
            return Err(RegisterError::Unsupported);
        };
        let mods = modifiers_to_carbon(hotkey.mods);
        let id = hotkey.id();
        let Some(result) = self.run_on_main(move |state| {
            if state.dropped {
                return Err(RegisterError::Unsupported);
            }
            ensure_handler(state)?;
            if state.hotkeys.contains_key(&id) {
                return Err(RegisterError::Taken);
            }
            let hotkey_id = EventHotKeyID {
                signature: HOTKEY_SIGNATURE,
                id,
            };
            let mut hotkey_ref: EventHotKeyRef = ptr::null_mut();
            let status = unsafe {
                RegisterEventHotKey(
                    scancode,
                    mods,
                    hotkey_id,
                    GetEventDispatcherTarget(),
                    K_EVENT_HOT_KEY_EXCLUSIVE,
                    &mut hotkey_ref,
                )
            };
            if status == EVENT_HOT_KEY_EXISTS_ERR {
                tracing::warn!(id, scancode, mods, "macos hotkey already taken");
                return Err(RegisterError::Taken);
            }
            if status != NO_ERR || hotkey_ref.is_null() {
                tracing::warn!(id, scancode, mods, status, "macos hotkey register failed");
                return Err(RegisterError::Taken);
            }
            state.hotkeys.insert(id, CarbonPtr(hotkey_ref));
            Ok(())
        }) else {
            return Err(RegisterError::Unsupported);
        };
        result
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let id = hotkey.id();
        let _ = self.run_on_main(move |state| {
            if let Some(ptr) = state.hotkeys.remove(&id) {
                let status = unsafe { UnregisterEventHotKey(ptr.0) };
                if status != NO_ERR {
                    tracing::warn!(id, status, "macos hotkey unregister failed");
                }
            }
        });
        Ok(())
    }
}

impl Drop for MacRegistrar {
    fn drop(&mut self) {
        clear_sender(self.generation);
        let state = Arc::clone(&self.state);
        if is_main_thread() {
            let mut guard = state.lock().unwrap_or_else(PoisonError::into_inner);
            cleanup_on_main(&mut guard);
            return;
        }
        (self.dispatch)(Box::new(move || {
            let mut guard = state.lock().unwrap_or_else(PoisonError::into_inner);
            cleanup_on_main(&mut guard);
        }));
    }
}

pub(crate) fn create(
    dispatch: Option<MainThread>,
) -> (
    Box<dyn Registrar>,
    Option<mpsc::UnboundedReceiver<KeyEvent>>,
) {
    let Some(dispatch) = dispatch else {
        tracing::info!("global hotkeys unavailable on macos without a main event loop");
        return (
            Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable)),
            None,
        );
    };
    let (tx, rx) = mpsc::unbounded_channel();
    let generation = NEXT_GEN.fetch_add(1, Ordering::Relaxed);
    set_sender(generation, tx);
    let registrar = MacRegistrar {
        generation,
        dispatch,
        state: Arc::new(Mutex::new(MacState::new())),
    };
    (Box::new(registrar), Some(rx))
}

fn modifiers_to_carbon(mods: Modifiers) -> u32 {
    let mut out = 0u32;
    if mods.contains(Modifiers::SHIFT) {
        out |= SHIFT_KEY;
    }
    #[allow(deprecated)]
    if mods.intersects(Modifiers::META | Modifiers::SUPER) {
        out |= CMD_KEY;
    }
    if mods.contains(Modifiers::ALT) {
        out |= OPTION_KEY;
    }
    if mods.contains(Modifiers::CONTROL) {
        out |= CONTROL_KEY;
    }
    out
}

fn key_to_scancode(code: Code) -> Option<u32> {
    Some(match code {
        Code::KeyA => 0x00,
        Code::KeyS => 0x01,
        Code::KeyD => 0x02,
        Code::KeyF => 0x03,
        Code::KeyH => 0x04,
        Code::KeyG => 0x05,
        Code::KeyZ => 0x06,
        Code::KeyX => 0x07,
        Code::KeyC => 0x08,
        Code::KeyV => 0x09,
        Code::KeyB => 0x0b,
        Code::KeyQ => 0x0c,
        Code::KeyW => 0x0d,
        Code::KeyE => 0x0e,
        Code::KeyR => 0x0f,
        Code::KeyY => 0x10,
        Code::KeyT => 0x11,
        Code::Digit1 => 0x12,
        Code::Digit2 => 0x13,
        Code::Digit3 => 0x14,
        Code::Digit4 => 0x15,
        Code::Digit6 => 0x16,
        Code::Digit5 => 0x17,
        Code::Equal => 0x18,
        Code::Digit9 => 0x19,
        Code::Digit7 => 0x1a,
        Code::Minus => 0x1b,
        Code::Digit8 => 0x1c,
        Code::Digit0 => 0x1d,
        Code::BracketRight => 0x1e,
        Code::KeyO => 0x1f,
        Code::KeyU => 0x20,
        Code::BracketLeft => 0x21,
        Code::KeyI => 0x22,
        Code::KeyP => 0x23,
        Code::Enter => 0x24,
        Code::KeyL => 0x25,
        Code::KeyJ => 0x26,
        Code::Quote => 0x27,
        Code::KeyK => 0x28,
        Code::Semicolon => 0x29,
        Code::Backslash => 0x2a,
        Code::Comma => 0x2b,
        Code::Slash => 0x2c,
        Code::KeyN => 0x2d,
        Code::KeyM => 0x2e,
        Code::Period => 0x2f,
        Code::Tab => 0x30,
        Code::Space => 0x31,
        Code::Backquote => 0x32,
        Code::Backspace => 0x33,
        Code::F17 => 0x40,
        Code::NumpadDecimal => 0x41,
        Code::NumpadMultiply => 0x43,
        Code::NumpadAdd => 0x45,
        Code::PrintScreen => 0x46,
        Code::NumpadDivide => 0x4b,
        Code::NumpadEnter => 0x4c,
        Code::NumpadSubtract => 0x4e,
        Code::F18 => 0x4f,
        Code::F19 => 0x50,
        Code::Numpad0 => 0x52,
        Code::Numpad1 => 0x53,
        Code::Numpad2 => 0x54,
        Code::Numpad3 => 0x55,
        Code::Numpad4 => 0x56,
        Code::Numpad5 => 0x57,
        Code::Numpad6 => 0x58,
        Code::Numpad7 => 0x59,
        Code::F20 => 0x5a,
        Code::Numpad8 => 0x5b,
        Code::Numpad9 => 0x5c,
        Code::F5 => 0x60,
        Code::F6 => 0x61,
        Code::F7 => 0x62,
        Code::F3 => 0x63,
        Code::F8 => 0x64,
        Code::F9 => 0x65,
        Code::F11 => 0x67,
        Code::F13 => 0x69,
        Code::F16 => 0x6a,
        Code::F14 => 0x6b,
        Code::F10 => 0x6d,
        Code::F12 => 0x6f,
        Code::F15 => 0x71,
        Code::Insert => 0x72,
        Code::Home => 0x73,
        Code::PageUp => 0x74,
        Code::Delete => 0x75,
        Code::F4 => 0x76,
        Code::End => 0x77,
        Code::F2 => 0x78,
        Code::PageDown => 0x79,
        Code::F1 => 0x7a,
        Code::ArrowLeft => 0x7b,
        Code::ArrowRight => 0x7c,
        Code::ArrowDown => 0x7d,
        Code::ArrowUp => 0x7e,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use std::mem::{align_of, size_of};

    use super::*;

    #[test]
    fn carbon_struct_abi_matches_sdk() {
        assert_eq!(size_of::<EventHotKeyID>(), 8);
        assert_eq!(align_of::<EventHotKeyID>(), 2);
        assert_eq!(size_of::<EventTypeSpec>(), 8);
        assert_eq!(align_of::<EventTypeSpec>(), 2);
    }

    #[test]
    fn modifier_and_scancode_mappings_match_carbon() {
        assert_eq!(
            modifiers_to_carbon(Modifiers::ALT | Modifiers::META),
            OPTION_KEY | CMD_KEY
        );
        assert_eq!(
            modifiers_to_carbon(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT),
            CONTROL_KEY | OPTION_KEY | SHIFT_KEY
        );
        assert_eq!(key_to_scancode(Code::KeyK), Some(0x28));
        assert_eq!(key_to_scancode(Code::KeyL), Some(0x25));
        assert_eq!(key_to_scancode(Code::BracketRight), Some(0x1e));
        assert_eq!(key_to_scancode(Code::Pause), None);
    }
}
