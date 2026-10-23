// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PaymentResponse.toJSON`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentResponseToJson {
    _detected: (),
}

impl PaymentResponseToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.toJSON"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.requestId`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.requestId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentResponseRequestId {
    _detected: (),
}

impl PaymentResponseRequestId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.requestId"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.payerName`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerName`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentResponsePayerName {
    _detected: (),
}

impl PaymentResponsePayerName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.payerName"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.retry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.retry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentResponseRetry {
    _detected: (),
}

impl PaymentResponseRetry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.retry"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.onpayerdetailchange`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerdetailchange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentResponseOnpayerdetailchange {
    _detected: (),
}

impl PaymentResponseOnpayerdetailchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentResponse.onpayerdetailchange")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentMethodChangeEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentMethodChangeEvent {
    _detected: (),
}

impl PaymentMethodChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentMethodChangeEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestUpdateEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestUpdateEvent {
    _detected: (),
}

impl PaymentRequestUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentRequestUpdateEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceEntry.navigationId`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceEntry.navigationId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceEntryNavigationId {
    _detected: (),
}

impl PerformanceEntryNavigationId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceEntry.navigationId")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PeriodicSyncManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PeriodicSyncManager {
    _detected: (),
}

impl PeriodicSyncManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PeriodicSyncManager"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PeriodicSyncEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PeriodicSyncEvent {
    _detected: (),
}

impl PeriodicSyncEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PeriodicSyncEvent"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PermissionStatus.onchange`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PermissionStatus.change_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PermissionStatusOnchange {
    _detected: (),
}

impl PermissionStatusOnchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PermissionStatus.onchange"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
