//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Gamepad, Global, MediaKeys, ServiceWorkerRegistration, Window};

/// Proof that the scope has `CSSPseudoElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPseudoElement {
    _detected: (),
}

impl CssPseudoElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPseudoElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BatteryManager {
    _detected: (),
}

impl BatteryManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BatteryManager"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager.chargingTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BatteryManagerChargingTime {
    _detected: (),
}

impl BatteryManagerChargingTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BatteryManager.chargingTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager.dischargingTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.dischargingTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BatteryManagerDischargingTime {
    _detected: (),
}

impl BatteryManagerDischargingTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BatteryManager.dischargingTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ViewTransition {
    _detected: (),
}

impl ViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ViewTransition"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition.types`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransition.types`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ViewTransitionTypes {
    _detected: (),
}

impl ViewTransitionTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ViewTransition.types"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition.transitionRoot`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ViewTransition.transitionRoot`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ViewTransitionTransitionRoot {
    _detected: (),
}

impl ViewTransitionTransitionRoot {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ViewTransition.transitionRoot")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransition.waitUntil`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ViewTransition.waitUntil`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ViewTransitionWaitUntil {
    _detected: (),
}

impl ViewTransitionWaitUntil {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ViewTransition.waitUntil"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTransitionTypeSet`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ViewTransitionTypeSet`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ViewTransitionTypeSet {
    _detected: (),
}

impl ViewTransitionTypeSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ViewTransitionTypeSet"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSViewTransitionRule`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssViewTransitionRule {
    _detected: (),
}

impl CssViewTransitionRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSViewTransitionRule"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DOMMatrixReadOnly.scaleNonUniform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMMatrixReadOnly.scaleNonUniform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DomMatrixReadOnlyScaleNonUniform {
    _detected: (),
}

impl DomMatrixReadOnlyScaleNonUniform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "DOMMatrixReadOnly.scaleNonUniform")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPropertyRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPropertyRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPropertyRule {
    _detected: (),
}

impl CssPropertyRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPropertyRule"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.pose`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.pose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GamepadPose {
    _detected: (),
}

impl GamepadPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Gamepad.pose"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaKeys.getStatusForPolicy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaKeys.getStatusForPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaKeysGetStatusForPolicy {
    _detected: (),
}

impl MediaKeysGetStatusForPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaKeys.getStatusForPolicy")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorManagedData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorManagedData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorManagedData {
    _detected: (),
}

impl NavigatorManagedData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigatorManagedData"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.periodicSync`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.periodicSync`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ServiceWorkerRegistrationPeriodicSync {
    _detected: (),
}

impl ServiceWorkerRegistrationPeriodicSync {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerRegistration.periodicSync")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.cookies`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.cookies`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ServiceWorkerRegistrationCookies {
    _detected: (),
}

impl ServiceWorkerRegistrationCookies {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerRegistration.cookies")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
