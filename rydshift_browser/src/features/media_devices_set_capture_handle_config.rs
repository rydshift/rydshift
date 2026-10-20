//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, MediaDevices, Window};

/// Proof that the scope has `MediaDevices.setCaptureHandleConfig`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaDevices.setCaptureHandleConfig`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaDevicesSetCaptureHandleConfig {
    _detected: (),
}

impl MediaDevicesSetCaptureHandleConfig {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaDevices.setCaptureHandleConfig")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InputDeviceInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct InputDeviceInfo {
    _detected: (),
}

impl InputDeviceInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "InputDeviceInfo"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceInfo.getCapabilities`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InputDeviceInfo.getCapabilities`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct InputDeviceInfoGetCapabilities {
    _detected: (),
}

impl InputDeviceInfoGetCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "InputDeviceInfo.getCapabilities")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasCaptureMediaStreamTrack`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasCaptureMediaStreamTrack`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasCaptureMediaStreamTrack {
    _detected: (),
}

impl CanvasCaptureMediaStreamTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "CanvasCaptureMediaStreamTrack")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScrollTimeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ScrollTimeline`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ScrollTimeline {
    _detected: (),
}

impl ScrollTimeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ScrollTimeline"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ViewTimeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ViewTimeline`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ViewTimeline {
    _detected: (),
}

impl ViewTimeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ViewTimeline"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Sensor {
    _detected: (),
}

impl Sensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Sensor"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SensorErrorEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SensorErrorEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SensorErrorEvent {
    _detected: (),
}

impl SensorErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SensorErrorEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_texture_compression_bptc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_texture_compression_bptc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ExtTextureCompressionBptc {
    _detected: (),
}

impl ExtTextureCompressionBptc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "EXT_texture_compression_bptc")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `trustedTypes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.trustedTypes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GlobalTrustedTypes {
    _detected: (),
}

impl GlobalTrustedTypes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "trustedTypes"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.scheduler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GlobalScheduler {
    _detected: (),
}

impl GlobalScheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "scheduler"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.paintWorklet`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSS.paintWorklet_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPaintWorklet {
    _detected: (),
}

impl CssPaintWorklet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.paintWorklet"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.highlights`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSS.highlights_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssHighlights {
    _detected: (),
}

impl CssHighlights {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.highlights"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.number`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.number_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssNumber {
    _detected: (),
}

impl CssNumber {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.number"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.percent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.percent_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPercent {
    _detected: (),
}

impl CssPercent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.percent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.cap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cap_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCap {
    _detected: (),
}

impl CssCap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cap"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.ch`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ch_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCh {
    _detected: (),
}

impl CssCh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.ch"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
