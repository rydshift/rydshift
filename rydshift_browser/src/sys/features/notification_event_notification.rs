// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `NotificationEvent.notification`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NotificationEvent.notification`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationEventNotification {
    _detected: (),
}

impl NotificationEventNotification {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NotificationEvent.notification")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotificationEvent.action`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NotificationEvent.action`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationEventAction {
    _detected: (),
}

impl NotificationEventAction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NotificationEvent.action"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Subscriber`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Subscriber`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Subscriber {
    _detected: (),
}

impl Subscriber {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Subscriber"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Observable`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Observable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Observable {
    _detected: (),
}

impl Observable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Observable"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceOrientationEvent.absolute`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.absolute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceOrientationEventAbsolute {
    _detected: (),
}

impl DeviceOrientationEventAbsolute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "DeviceOrientationEvent.absolute")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceOrientationEvent.requestPermission`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceOrientationEvent.requestPermission_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceOrientationEventRequestPermission {
    _detected: (),
}

impl DeviceOrientationEventRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "DeviceOrientationEvent.requestPermission")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEventAcceleration`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventAcceleration`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventAcceleration {
    _detected: (),
}

impl DeviceMotionEventAcceleration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "DeviceMotionEventAcceleration")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEventRotationRate`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventRotationRate {
    _detected: (),
}

impl DeviceMotionEventRotationRate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "DeviceMotionEventRotationRate")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEvent.requestPermission`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEvent.requestPermission_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventRequestPermission {
    _detected: (),
}

impl DeviceMotionEventRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "DeviceMotionEvent.requestPermission")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OrientationSensor {
    _detected: (),
}

impl OrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "OrientationSensor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AbsoluteOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AbsoluteOrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AbsoluteOrientationSensor {
    _detected: (),
}

impl AbsoluteOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AbsoluteOrientationSensor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
