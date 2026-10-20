// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PaymentRequestEvent.changeShippingAddress`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingAddress`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEventChangeShippingAddress {
    _detected: (),
}

impl PaymentRequestEventChangeShippingAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changeShippingAddress")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.changeShippingOption`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingOption`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEventChangeShippingOption {
    _detected: (),
}

impl PaymentRequestEventChangeShippingOption {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changeShippingOption")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPseudoElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPseudoElement {
    _detected: (),
}

impl CssPseudoElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPseudoElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BatteryManager {
    _detected: (),
}

impl BatteryManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BatteryManager"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager.chargingTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BatteryManagerChargingTime {
    _detected: (),
}

impl BatteryManagerChargingTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BatteryManager.chargingTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager.dischargingTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.dischargingTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BatteryManagerDischargingTime {
    _detected: (),
}

impl BatteryManagerDischargingTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BatteryManager.dischargingTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewTransition {
    _detected: (),
}

impl ViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ViewTransition"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition.types`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition.types`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewTransitionTypes {
    _detected: (),
}

impl ViewTransitionTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ViewTransition.types"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition.transitionRoot`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ViewTransition.transitionRoot`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewTransitionTransitionRoot {
    _detected: (),
}

impl ViewTransitionTransitionRoot {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ViewTransition.transitionRoot")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition.waitUntil`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ViewTransition.waitUntil`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewTransitionWaitUntil {
    _detected: (),
}

impl ViewTransitionWaitUntil {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ViewTransition.waitUntil"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransitionTypeSet`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ViewTransitionTypeSet {
    _detected: (),
}

impl ViewTransitionTypeSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ViewTransitionTypeSet"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
