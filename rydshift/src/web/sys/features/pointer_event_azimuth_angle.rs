// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PointerEvent.azimuthAngle`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.azimuthAngle`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PointerEventAzimuthAngle {
    _detected: (),
}

impl PointerEventAzimuthAngle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PointerEvent.azimuthAngle")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PointerEvent.persistentDeviceId`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PointerEvent.persistentDeviceId`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PointerEventPersistentDeviceId {
    _detected: (),
}

impl PointerEventPersistentDeviceId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PointerEvent.persistentDeviceId")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PointerEvent.getCoalescedEvents`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.getCoalescedEvents`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PointerEventGetCoalescedEvents {
    _detected: (),
}

impl PointerEventGetCoalescedEvents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PointerEvent.getCoalescedEvents")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PointerEvent.getPredictedEvents`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.getPredictedEvents`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PointerEventGetPredictedEvents {
    _detected: (),
}

impl PointerEventGetPredictedEvents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PointerEvent.getPredictedEvents")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MouseEvent.initMouseEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.initMouseEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MouseEventInitMouseEvent {
    _detected: (),
}

impl MouseEventInitMouseEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MouseEvent.initMouseEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MouseEvent.movementX`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.movementX`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MouseEventMovementX {
    _detected: (),
}

impl MouseEventMovementX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "MouseEvent.movementX"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MouseEvent.movementY`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.movementY`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MouseEventMovementY {
    _detected: (),
}

impl MouseEventMovementY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "MouseEvent.movementY"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WheelEvent.momentum`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WheelEvent.momentum`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WheelEventMomentum {
    _detected: (),
}

impl WheelEventMomentum {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "WheelEvent.momentum"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Presentation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Presentation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Presentation {
    _detected: (),
}

impl Presentation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Presentation"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationReceiver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationReceiver`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationReceiver {
    _detected: (),
}

impl PresentationReceiver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PresentationReceiver"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationRequest`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationRequest {
    _detected: (),
}

impl PresentationRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PresentationRequest"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
