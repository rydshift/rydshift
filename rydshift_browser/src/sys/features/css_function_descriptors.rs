// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSSFunctionDescriptors`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFunctionDescriptors {
    _detected: (),
}

impl CssFunctionDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFunctionDescriptors"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFunctionDeclarations`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDeclarations`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFunctionDeclarations {
    _detected: (),
}

impl CssFunctionDeclarations {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFunctionDeclarations"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AnimationTrigger`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AnimationTrigger`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AnimationTrigger {
    _detected: (),
}

impl AnimationTrigger {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AnimationTrigger"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Credential.isConditionalMediationAvailable`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Credential.isConditionalMediationAvailable_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CredentialIsConditionalMediationAvailable {
    _detected: (),
}

impl CredentialIsConditionalMediationAvailable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "Credential.isConditionalMediationAvailable")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PasswordCredential`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PasswordCredential {
    _detected: (),
}

impl PasswordCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PasswordCredential"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PasswordCredential.password`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PasswordCredential.password`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PasswordCredentialPassword {
    _detected: (),
}

impl PasswordCredentialPassword {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PasswordCredential.password")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FederatedCredential`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FederatedCredential {
    _detected: (),
}

impl FederatedCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FederatedCredential"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WakeLock {
    _detected: (),
}

impl WakeLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WakeLock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLockSentinel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WakeLockSentinel {
    _detected: (),
}

impl WakeLockSentinel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WakeLockSentinel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLockSentinel.released`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.released`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WakeLockSentinelReleased {
    _detected: (),
}

impl WakeLockSentinelReleased {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WakeLockSentinel.released"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGElement.attributeStyleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGElement.attributeStyleMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgElementAttributeStyleMap {
    _detected: (),
}

impl SvgElementAttributeStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGElement.attributeStyleMap")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
