// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MouseEvent.movementY`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.movementY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MouseEventMovementY {
    _detected: (),
}

impl MouseEventMovementY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MouseEvent.movementY"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WheelEvent.momentum`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WheelEvent.momentum`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WheelEventMomentum {
    _detected: (),
}

impl WheelEventMomentum {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WheelEvent.momentum"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Presentation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Presentation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Presentation {
    _detected: (),
}

impl Presentation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Presentation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationReceiver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationReceiver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationReceiver {
    _detected: (),
}

impl PresentationReceiver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationReceiver"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationRequest`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationRequest {
    _detected: (),
}

impl PresentationRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationRequest"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationAvailability`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationAvailability`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationAvailability {
    _detected: (),
}

impl PresentationAvailability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationAvailability"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionAvailableEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionAvailableEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionAvailableEvent {
    _detected: (),
}

impl PresentationConnectionAvailableEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PresentationConnectionAvailableEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnection {
    _detected: (),
}

impl PresentationConnection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationConnection"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.url`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.url`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionUrl {
    _detected: (),
}

impl PresentationConnectionUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PresentationConnection.url"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.close`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionClose {
    _detected: (),
}

impl PresentationConnectionClose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PresentationConnection.close")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.terminate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionTerminate {
    _detected: (),
}

impl PresentationConnectionTerminate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PresentationConnection.terminate")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.onconnect`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.connect_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionOnconnect {
    _detected: (),
}

impl PresentationConnectionOnconnect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PresentationConnection.onconnect")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
