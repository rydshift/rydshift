//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{AnimationEvent, Global, Performance, Window};

/// Proof that the scope has `USBDevice.forget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.forget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbDeviceForget {
    _detected: (),
}

impl UsbDeviceForget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "USBDevice.forget"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBConfiguration`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBConfiguration`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbConfiguration {
    _detected: (),
}

impl UsbConfiguration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBConfiguration"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBInterface`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbInterface {
    _detected: (),
}

impl UsbInterface {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBInterface"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBAlternateInterface`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbAlternateInterface {
    _detected: (),
}

impl UsbAlternateInterface {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBAlternateInterface"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBEndpoint`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UsbEndpoint {
    _detected: (),
}

impl UsbEndpoint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "USBEndpoint"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedHTML`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedHTML`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedHtml {
    _detected: (),
}

impl TrustedHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TrustedHTML"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedHTML.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedHTML.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedHtmlToJson {
    _detected: (),
}

impl TrustedHtmlToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "TrustedHTML.toJSON"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedScript`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScript`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedScript {
    _detected: (),
}

impl TrustedScript {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TrustedScript"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedScript.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScript.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedScriptToJson {
    _detected: (),
}

impl TrustedScriptToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "TrustedScript.toJSON"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedScriptURL`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScriptURL`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedScriptUrl {
    _detected: (),
}

impl TrustedScriptUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TrustedScriptURL"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedScriptURL.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedScriptURL.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedScriptUrlToJson {
    _detected: (),
}

impl TrustedScriptUrlToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "TrustedScriptURL.toJSON"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedTypePolicyFactory`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicyFactory`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedTypePolicyFactory {
    _detected: (),
}

impl TrustedTypePolicyFactory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TrustedTypePolicyFactory"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TrustedTypePolicy`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TrustedTypePolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TrustedTypePolicy {
    _detected: (),
}

impl TrustedTypePolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TrustedTypePolicy"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AnimationEvent.animation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AnimationEvent.animation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AnimationEventAnimation {
    _detected: (),
}

impl AnimationEventAnimation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AnimationEvent.animation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `QuotaExceededError`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct QuotaExceededError {
    _detected: (),
}

impl QuotaExceededError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "QuotaExceededError"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Viewport`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Viewport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    _detected: (),
}

impl Viewport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Viewport"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Performance.measureUserAgentSpecificMemory`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Performance.measureUserAgentSpecificMemory`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceMeasureUserAgentSpecificMemory {
    _detected: (),
}

impl PerformanceMeasureUserAgentSpecificMemory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Performance.measureUserAgentSpecificMemory")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
