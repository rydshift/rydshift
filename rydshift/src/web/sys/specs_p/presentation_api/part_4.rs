// What `presentation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PresentationConnectionList {
    /// `PresentationConnectionList.connections`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList.connections`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connections"))]
    pub fn connections(&self) -> Vec<PresentationConnection> {
        match self.absent {}
    }

    /// `PresentationConnectionList.onconnectionavailable`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList.connectionavailable_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnectionavailable"))]
    pub fn onconnectionavailable(&self) -> JsValue {
        match self.absent {}
    }

    /// `PresentationConnectionList.onconnectionavailable`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList.connectionavailable_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnectionavailable"))]
    pub fn set_onconnectionavailable(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The dictionary `PresentationConnectionAvailableEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PresentationConnectionAvailableEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "connection"))]
    pub connection: PresentationConnection,
}

/// The enumeration `PresentationConnectionState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PresentationConnectionState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "terminated"))]
    Terminated,
}

/// The dictionary `PresentationConnectionCloseEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PresentationConnectionCloseEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "reason"))]
    pub reason: PresentationConnectionCloseReason,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "message"))]
    pub message: Option<String>,
}

/// The enumeration `PresentationConnectionCloseReason`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PresentationConnectionCloseReason {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "wentaway"))]
    Wentaway,
}
