//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Event, EventTarget, Global, Window};

/// Proof that the scope has `WebGLRenderingContext.texImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texImage2D`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlRenderingContextTexImage2D {
    _detected: (),
}

impl WebGlRenderingContextTexImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGLRenderingContext.texImage2D")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.texSubImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.texSubImage2D`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlRenderingContextTexSubImage2D {
    _detected: (),
}

impl WebGlRenderingContextTexSubImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGLRenderingContext.texSubImage2D")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `URLPattern`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UrlPattern {
    _detected: (),
}

impl UrlPattern {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "URLPattern"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `URLPattern.hasRegExpGroups`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URLPattern.hasRegExpGroups`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UrlPatternHasRegExpGroups {
    _detected: (),
}

impl UrlPatternHasRegExpGroups {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "URLPattern.hasRegExpGroups"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NetworkInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NetworkInformation {
    _detected: (),
}

impl NetworkInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NetworkInformation"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NetworkInformation.type`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.type`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NetworkInformationType {
    _detected: (),
}

impl NetworkInformationType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NetworkInformation.type"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NetworkInformation.downlinkMax`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.downlinkMax`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NetworkInformationDownlinkMax {
    _detected: (),
}

impl NetworkInformationDownlinkMax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NetworkInformation.downlinkMax")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NetworkInformation.saveData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.saveData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NetworkInformationSaveData {
    _detected: (),
}

impl NetworkInformationSaveData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NetworkInformation.saveData")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardLayoutMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct KeyboardLayoutMap {
    _detected: (),
}

impl KeyboardLayoutMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "KeyboardLayoutMap"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EyeDropper`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EyeDropper`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EyeDropper {
    _detected: (),
}

impl EyeDropper {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EyeDropper"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct InputDeviceCapabilities {
    _detected: (),
}

impl InputDeviceCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "InputDeviceCapabilities"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LanguageModel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LanguageModel {
    _detected: (),
}

impl LanguageModel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LanguageModel"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.srcElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.srcElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EventSrcElement {
    _detected: (),
}

impl EventSrcElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.srcElement"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.cancelBubble`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.cancelBubble`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EventCancelBubble {
    _detected: (),
}

impl EventCancelBubble {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.cancelBubble"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.returnValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.returnValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EventReturnValue {
    _detected: (),
}

impl EventReturnValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.returnValue"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Event.initEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EventInitEvent {
    _detected: (),
}

impl EventInitEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Event.initEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EventTarget.when`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EventTarget.when`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EventTargetWhen {
    _detected: (),
}

impl EventTargetWhen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "EventTarget.when"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
