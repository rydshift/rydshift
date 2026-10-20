// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSSViewTransitionRule`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSViewTransitionRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssViewTransitionRule {
    _detected: (),
}

impl CssViewTransitionRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSViewTransitionRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DOMMatrixReadOnly.scaleNonUniform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMMatrixReadOnly.scaleNonUniform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DomMatrixReadOnlyScaleNonUniform {
    _detected: (),
}

impl DomMatrixReadOnlyScaleNonUniform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "DOMMatrixReadOnly.scaleNonUniform")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPropertyRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPropertyRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPropertyRule {
    _detected: (),
}

impl CssPropertyRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPropertyRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.pose`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.pose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadPose {
    _detected: (),
}

impl GamepadPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Gamepad.pose"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaKeys.getStatusForPolicy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaKeys.getStatusForPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaKeysGetStatusForPolicy {
    _detected: (),
}

impl MediaKeysGetStatusForPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaKeys.getStatusForPolicy")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorManagedData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorManagedData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorManagedData {
    _detected: (),
}

impl NavigatorManagedData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigatorManagedData"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.periodicSync`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.periodicSync`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationPeriodicSync {
    _detected: (),
}

impl ServiceWorkerRegistrationPeriodicSync {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerRegistration.periodicSync")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.cookies`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.cookies`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationCookies {
    _detected: (),
}

impl ServiceWorkerRegistrationCookies {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerRegistration.cookies")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.sync`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.sync`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationSync {
    _detected: (),
}

impl ServiceWorkerRegistrationSync {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerRegistration.sync")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.index`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.index`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationIndex {
    _detected: (),
}

impl ServiceWorkerRegistrationIndex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerRegistration.index")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.backgroundFetch`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.backgroundFetch`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationBackgroundFetch {
    _detected: (),
}

impl ServiceWorkerRegistrationBackgroundFetch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerRegistration.backgroundFetch")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
