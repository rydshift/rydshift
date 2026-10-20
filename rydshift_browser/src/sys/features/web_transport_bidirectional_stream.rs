// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WebTransportBidirectionalStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportBidirectionalStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportBidirectionalStream {
    _detected: (),
}

impl WebTransportBidirectionalStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WebTransportBidirectionalStream")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportError`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportError {
    _detected: (),
}

impl WebTransportError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WebTransportError"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialToJson {
    _detected: (),
}

impl PublicKeyCredentialToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PublicKeyCredential.toJSON"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.getClientCapabilities`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.getClientCapabilities_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialGetClientCapabilities {
    _detected: (),
}

impl PublicKeyCredentialGetClientCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.getClientCapabilities")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.parseCreationOptionsFromJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.parseCreationOptionsFromJSON_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialParseCreationOptionsFromJson {
    _detected: (),
}

impl PublicKeyCredentialParseCreationOptionsFromJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.parseCreationOptionsFromJSON")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.parseRequestOptionsFromJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.parseRequestOptionsFromJSON_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialParseRequestOptionsFromJson {
    _detected: (),
}

impl PublicKeyCredentialParseRequestOptionsFromJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.parseRequestOptionsFromJSON")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.signalUnknownCredential`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalUnknownCredential_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialSignalUnknownCredential {
    _detected: (),
}

impl PublicKeyCredentialSignalUnknownCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.signalUnknownCredential")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.signalAllAcceptedCredentials`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalAllAcceptedCredentials_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialSignalAllAcceptedCredentials {
    _detected: (),
}

impl PublicKeyCredentialSignalAllAcceptedCredentials {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.signalAllAcceptedCredentials")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.signalCurrentUserDetails`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalCurrentUserDetails_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PublicKeyCredentialSignalCurrentUserDetails {
    _detected: (),
}

impl PublicKeyCredentialSignalCurrentUserDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.signalCurrentUserDetails")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceElementTiming {
    _detected: (),
}

impl PerformanceElementTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceElementTiming"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
