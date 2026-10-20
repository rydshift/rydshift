//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Clipboard, Global, TransitionEvent, Window};

/// Proof that the scope has `Clipboard.readText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.readText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ClipboardReadText {
    _detected: (),
}

impl ClipboardReadText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Clipboard.readText"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Clipboard.write`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.write`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ClipboardWrite {
    _detected: (),
}

impl ClipboardWrite {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Clipboard.write"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGFEGaussianBlurElement.edgeMode`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.SVGFEGaussianBlurElement.edgeMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgfeGaussianBlurElementEdgeMode {
    _detected: (),
}

impl SvgfeGaussianBlurElementEdgeMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGFEGaussianBlurElement.edgeMode")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGFEImageElement.crossOrigin`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGFEImageElement.crossOrigin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgfeImageElementCrossOrigin {
    _detected: (),
}

impl SvgfeImageElementCrossOrigin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGFEImageElement.crossOrigin")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioSession`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioSession`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioSession {
    _detected: (),
}

impl AudioSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioSession"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_disjoint_timer_query_webgl2`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EXT_disjoint_timer_query_webgl2`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ExtDisjointTimerQueryWebgl2 {
    _detected: (),
}

impl ExtDisjointTimerQueryWebgl2 {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "EXT_disjoint_timer_query_webgl2")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TransitionEvent.animation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.TransitionEvent.animation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TransitionEventAnimation {
    _detected: (),
}

impl TransitionEventAnimation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "TransitionEvent.animation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Serial`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Serial`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Serial {
    _detected: (),
}

impl Serial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Serial"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SerialPort`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SerialPort {
    _detected: (),
}

impl SerialPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SerialPort"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SerialPort.connected`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.connected`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SerialPortConnected {
    _detected: (),
}

impl SerialPortConnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SerialPort.connected"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SerialPort.forget`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.forget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SerialPortForget {
    _detected: (),
}

impl SerialPortForget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SerialPort.forget"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OVR_multiview2`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OVR_multiview2`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OvrMultiview2 {
    _detected: (),
}

impl OvrMultiview2 {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "OVR_multiview2"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenDetails`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetails`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ScreenDetails {
    _detected: (),
}

impl ScreenDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ScreenDetails"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenDetailed`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ScreenDetailed`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ScreenDetailed {
    _detected: (),
}

impl ScreenDetailed {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ScreenDetailed"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DataCue`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.DataCue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DataCue {
    _detected: (),
}

impl DataCue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "DataCue"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DigitalCredential`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DigitalCredential`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DigitalCredential {
    _detected: (),
}

impl DigitalCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "DigitalCredential"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceEventTiming`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceEventTiming {
    _detected: (),
}

impl PerformanceEventTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceEventTiming"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
