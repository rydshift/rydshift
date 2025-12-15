
use super::dom::EventTarget;

#[derive(Debug, Clone)]
pub struct Event {
    pub type_: String,
    pub target: Option<EventTarget>,
    pub current_target: Option<EventTarget>,
    pub bubbles: bool,
    pub cancelable: bool,
    pub default_prevented: bool,
    pub is_trusted: bool,
    pub time_stamp: f64,
}
impl Event {
    pub fn new(type_: &str) -> Self {
        Self {
            type_: type_.to_string(),
            target: None,
            current_target: None,
            bubbles: false,
            cancelable: false,
            default_prevented: false,
            is_trusted: false,
            time_stamp: 0.0,
        }
    }
    pub fn prevent_default(&self) {}
    pub fn stop_propagation(&self) {}
    pub fn stop_immediate_propagation(&self) {}
}

#[derive(Debug, Clone)]
pub struct UIEvent {
    pub event: Event,
    pub detail: i64,
    pub view: Option<super::window_types::Window>,
}

#[derive(Debug, Clone)]
pub struct MouseEvent {
    pub ui_event: UIEvent,
    pub client_x: f64,
    pub client_y: f64,
    pub screen_x: f64,
    pub screen_y: f64,
    pub movement_x: f64,
    pub movement_y: f64,
    pub button: i16,
    pub buttons: u16,
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
}

#[derive(Debug, Clone)]
pub struct KeyboardEvent {
    pub ui_event: UIEvent,
    pub key: String,
    pub code: String,
    pub location: u32,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    pub repeat: bool,
    pub is_composing: bool,
}

#[derive(Debug, Clone)]
pub struct FocusEvent {
    pub ui_event: UIEvent,
    pub related_target: Option<EventTarget>,
}

#[derive(Debug, Clone)]
pub struct WheelEvent {
    pub mouse_event: MouseEvent,
    pub delta_x: f64,
    pub delta_y: f64,
    pub delta_z: f64,
    pub delta_mode: u32,
}

// Specialized Events
#[derive(Debug, Clone, Default)]
pub struct BeforeUnloadEvent;
#[derive(Debug, Clone, Default)]
pub struct ErrorEvent;
#[derive(Debug, Clone, Default)]
pub struct HashChangeEvent;
#[derive(Debug, Clone, Default)]
pub struct MessageEvent;
#[derive(Debug, Clone, Default)]
pub struct PageTransitionEvent;
#[derive(Debug, Clone, Default)]
pub struct PromiseRejectionEvent;
