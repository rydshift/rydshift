// What `websockets` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebSocket {
    /// `WebSocket.send`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "send", throws))]
    pub fn send(&self, data: BufferSourceOrBlobOrString) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }
}

impl WebSocket {
    /// `WebSocket.CONNECTING`.
    pub const CONNECTING: u16 = 0;

    /// `WebSocket.OPEN`.
    pub const OPEN: u16 = 1;

    /// `WebSocket.CLOSING`.
    pub const CLOSING: u16 = 2;

    /// `WebSocket.CLOSED`.
    pub const CLOSED: u16 = 3;
}

/// `CloseEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CloseEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "CloseEvent"))]
pub struct CloseEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for CloseEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for CloseEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CloseEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CloseEvent {}

impl Handle for CloseEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CloseEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CloseEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CloseEvent {
    /// `new CloseEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "CloseEvent", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<CloseEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new CloseEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "CloseEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &CloseEventInit,
    ) -> Result<CloseEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `CloseEvent.wasClean`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "wasClean"))]
    pub fn was_clean(&self) -> bool {
        match self.absent {}
    }

    /// `CloseEvent.code`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "code"))]
    pub fn code(&self) -> u16 {
        match self.absent {}
    }

    /// `CloseEvent.reason`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "reason"))]
    pub fn reason(&self) -> String {
        match self.absent {}
    }
}

/// The enumeration `BinaryType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BinaryType {
    #[cfg_attr(rydshift, rydshift::host(value = "blob"))]
    Blob,
    #[cfg_attr(rydshift, rydshift::host(value = "arraybuffer"))]
    Arraybuffer,
}

/// The dictionary `CloseEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CloseEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "wasClean"))]
    pub was_clean: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "code"))]
    pub code: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "reason"))]
    pub reason: Option<String>,
}
