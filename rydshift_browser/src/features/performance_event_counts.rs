//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Clipboard, Global, Performance, Window};

/// Proof that the scope has `Performance.eventCounts`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Performance.eventCounts`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceEventCounts {
    _detected: (),
}

impl PerformanceEventCounts {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Performance.eventCounts"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Performance.interactionCount`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Performance.interactionCount`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceInteractionCount {
    _detected: (),
}

impl PerformanceInteractionCount {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Performance.interactionCount")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceNavigation {
    _detected: (),
}

impl PerformanceNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceNavigation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Accelerometer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Accelerometer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Accelerometer {
    _detected: (),
}

impl Accelerometer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Accelerometer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LinearAccelerationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LinearAccelerationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LinearAccelerationSensor {
    _detected: (),
}

impl LinearAccelerationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LinearAccelerationSensor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GravitySensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GravitySensor {
    _detected: (),
}

impl GravitySensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GravitySensor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRHitTestSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrHitTestSource {
    _detected: (),
}

impl XrHitTestSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRHitTestSource"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRTransientInputHitTestSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrTransientInputHitTestSource {
    _detected: (),
}

impl XrTransientInputHitTestSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "XRTransientInputHitTestSource")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRHitTestResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrHitTestResult {
    _detected: (),
}

impl XrHitTestResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRHitTestResult"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRHitTestResult.createAnchor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult.createAnchor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrHitTestResultCreateAnchor {
    _detected: (),
}

impl XrHitTestResultCreateAnchor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRHitTestResult.createAnchor")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRTransientInputHitTestResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrTransientInputHitTestResult {
    _detected: (),
}

impl XrTransientInputHitTestResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "XRTransientInputHitTestResult")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrRay {
    _detected: (),
}

impl XrRay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRRay"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ClipboardChangeEvent {
    _detected: (),
}

impl ClipboardChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ClipboardChangeEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ClipboardItem {
    _detected: (),
}

impl ClipboardItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ClipboardItem"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem.presentationStyle`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.presentationStyle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ClipboardItemPresentationStyle {
    _detected: (),
}

impl ClipboardItemPresentationStyle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ClipboardItem.presentationStyle")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem.supports`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.supports_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ClipboardItemSupports {
    _detected: (),
}

impl ClipboardItemSupports {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "ClipboardItem.supports"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Clipboard.read`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.read`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ClipboardRead {
    _detected: (),
}

impl ClipboardRead {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Clipboard.read"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
