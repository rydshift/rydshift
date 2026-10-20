//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, PublicKeyCredential, Window};

/// Proof that the scope has `WebTransportSendStream`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportSendStream {
    _detected: (),
}

impl WebTransportSendStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WebTransportSendStream"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportSendStream.sendGroup`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendGroup`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportSendStreamSendGroup {
    _detected: (),
}

impl WebTransportSendStreamSendGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebTransportSendStream.sendGroup")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportSendStream.sendOrder`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendOrder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportSendStreamSendOrder {
    _detected: (),
}

impl WebTransportSendStreamSendOrder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebTransportSendStream.sendOrder")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportSendGroup`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendGroup`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportSendGroup {
    _detected: (),
}

impl WebTransportSendGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WebTransportSendGroup"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportReceiveStream`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportReceiveStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportReceiveStream {
    _detected: (),
}

impl WebTransportReceiveStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WebTransportReceiveStream"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportBidirectionalStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportBidirectionalStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportBidirectionalStream {
    _detected: (),
}

impl WebTransportBidirectionalStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WebTransportBidirectionalStream")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportError`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportError {
    _detected: (),
}

impl WebTransportError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WebTransportError"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PublicKeyCredentialToJson {
    _detected: (),
}

impl PublicKeyCredentialToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PublicKeyCredential.toJSON"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.getClientCapabilities`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.getClientCapabilities_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PublicKeyCredentialGetClientCapabilities {
    _detected: (),
}

impl PublicKeyCredentialGetClientCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.getClientCapabilities")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.parseCreationOptionsFromJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.parseCreationOptionsFromJSON_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PublicKeyCredentialParseCreationOptionsFromJson {
    _detected: (),
}

impl PublicKeyCredentialParseCreationOptionsFromJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.parseCreationOptionsFromJSON")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.parseRequestOptionsFromJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.parseRequestOptionsFromJSON_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PublicKeyCredentialParseRequestOptionsFromJson {
    _detected: (),
}

impl PublicKeyCredentialParseRequestOptionsFromJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.parseRequestOptionsFromJSON")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.signalUnknownCredential`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalUnknownCredential_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PublicKeyCredentialSignalUnknownCredential {
    _detected: (),
}

impl PublicKeyCredentialSignalUnknownCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.signalUnknownCredential")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.signalAllAcceptedCredentials`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalAllAcceptedCredentials_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PublicKeyCredentialSignalAllAcceptedCredentials {
    _detected: (),
}

impl PublicKeyCredentialSignalAllAcceptedCredentials {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.signalAllAcceptedCredentials")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PublicKeyCredential.signalCurrentUserDetails`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PublicKeyCredential.signalCurrentUserDetails_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PublicKeyCredentialSignalCurrentUserDetails {
    _detected: (),
}

impl PublicKeyCredentialSignalCurrentUserDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PublicKeyCredential.signalCurrentUserDetails")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceElementTiming {
    _detected: (),
}

impl PerformanceElementTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceElementTiming"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming.paintTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceElementTimingPaintTime {
    _detected: (),
}

impl PerformanceElementTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceElementTiming.paintTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceElementTimingPresentationTime {
    _detected: (),
}

impl PerformanceElementTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceElementTiming.presentationTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
