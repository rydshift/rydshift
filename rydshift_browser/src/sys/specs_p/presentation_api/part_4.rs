// What `presentation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PresentationConnectionList {
    /// `PresentationConnectionList.connections`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList.connections`).
    #[cfg_attr(rydshift, rydshift::host(getter = "connections"))]
    pub fn connections(&self) -> Vec<PresentationConnection> {
        match self.absent {}
    }

    /// `PresentationConnectionList.onconnectionavailable`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList.connectionavailable_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onconnectionavailable"))]
    pub fn onconnectionavailable(&self) -> JsValue {
        match self.absent {}
    }

    /// `PresentationConnectionList.onconnectionavailable`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList.connectionavailable_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onconnectionavailable"))]
    pub fn set_onconnectionavailable(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.presentation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.presentation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "presentation", throws))]
    pub fn presentation(
        &self,
        feature: crate::features::NavigatorPresentation,
    ) -> Result<Presentation, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `PresentationConnectionAvailableEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PresentationConnectionAvailableEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "connection"))]
    pub connection: PresentationConnection,
}

/// The enumeration `PresentationConnectionState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PresentationConnectionState {
    #[cfg_attr(rydshift, rydshift::host(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift::host(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::host(value = "terminated"))]
    Terminated,
}

/// The dictionary `PresentationConnectionCloseEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PresentationConnectionCloseEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "reason"))]
    pub reason: PresentationConnectionCloseReason,
    #[cfg_attr(rydshift, rydshift::host(member = "message"))]
    pub message: Option<String>,
}

/// The enumeration `PresentationConnectionCloseReason`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PresentationConnectionCloseReason {
    #[cfg_attr(rydshift, rydshift::host(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::host(value = "wentaway"))]
    Wentaway,
}
