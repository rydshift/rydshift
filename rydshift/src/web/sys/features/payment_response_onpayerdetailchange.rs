// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PaymentResponse.onpayerdetailchange`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerdetailchange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentResponseOnpayerdetailchange {
    _detected: (),
}

impl PaymentResponseOnpayerdetailchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PaymentResponse.onpayerdetailchange")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentMethodChangeEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentMethodChangeEvent {
    _detected: (),
}

impl PaymentMethodChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PaymentMethodChangeEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestUpdateEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestUpdateEvent {
    _detected: (),
}

impl PaymentRequestUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PaymentRequestUpdateEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceEntry.navigationId`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceEntry.navigationId`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceEntryNavigationId {
    _detected: (),
}

impl PerformanceEntryNavigationId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceEntry.navigationId")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PeriodicSyncManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PeriodicSyncManager {
    _detected: (),
}

impl PeriodicSyncManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PeriodicSyncManager"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PeriodicSyncEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PeriodicSyncEvent {
    _detected: (),
}

impl PeriodicSyncEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PeriodicSyncEvent"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PermissionStatus.onchange`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PermissionStatus.change_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PermissionStatusOnchange {
    _detected: (),
}

impl PermissionStatusOnchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PermissionStatus.onchange")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PermissionsPolicy`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PermissionsPolicy {
    _detected: (),
}

impl PermissionsPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PermissionsPolicy"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PictureInPictureWindow`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PictureInPictureWindow {
    _detected: (),
}

impl PictureInPictureWindow {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PictureInPictureWindow"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PictureInPictureEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PictureInPictureEvent {
    _detected: (),
}

impl PictureInPictureEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "PictureInPictureEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PointerEvent.altitudeAngle`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PointerEvent.altitudeAngle`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PointerEventAltitudeAngle {
    _detected: (),
}

impl PointerEventAltitudeAngle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PointerEvent.altitudeAngle")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
