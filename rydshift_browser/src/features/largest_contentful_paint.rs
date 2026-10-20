//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{PerformanceNavigationTiming, Window};

/// Proof that the scope has `LargestContentfulPaint`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LargestContentfulPaint {
    _detected: (),
}

impl LargestContentfulPaint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LargestContentfulPaint"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint.paintTime`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LargestContentfulPaintPaintTime {
    _detected: (),
}

impl LargestContentfulPaintPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "LargestContentfulPaint.paintTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LargestContentfulPaint.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LargestContentfulPaintPresentationTime {
    _detected: (),
}

impl LargestContentfulPaintPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "LargestContentfulPaint.presentationTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRAnchor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrAnchor {
    _detected: (),
}

impl XrAnchor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRAnchor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRAnchorSet`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchorSet`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrAnchorSet {
    _detected: (),
}

impl XrAnchorSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRAnchorSet"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaptureController {
    _detected: (),
}

impl CaptureController {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CaptureController"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.getSupportedZoomLevels`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.getSupportedZoomLevels`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaptureControllerGetSupportedZoomLevels {
    _detected: (),
}

impl CaptureControllerGetSupportedZoomLevels {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.getSupportedZoomLevels")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.zoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaptureControllerZoomLevel {
    _detected: (),
}

impl CaptureControllerZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.zoomLevel")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.increaseZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.increaseZoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaptureControllerIncreaseZoomLevel {
    _detected: (),
}

impl CaptureControllerIncreaseZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.increaseZoomLevel")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.decreaseZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.decreaseZoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaptureControllerDecreaseZoomLevel {
    _detected: (),
}

impl CaptureControllerDecreaseZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.decreaseZoomLevel")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.resetZoomLevel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.resetZoomLevel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaptureControllerResetZoomLevel {
    _detected: (),
}

impl CaptureControllerResetZoomLevel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.resetZoomLevel")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaptureController.forwardWheel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.forwardWheel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaptureControllerForwardWheel {
    _detected: (),
}

impl CaptureControllerForwardWheel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaptureController.forwardWheel")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.criticalCHRestart`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.criticalCHRestart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceNavigationTimingCriticalChRestart {
    _detected: (),
}

impl PerformanceNavigationTimingCriticalChRestart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.criticalCHRestart")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.notRestoredReasons`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.notRestoredReasons`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceNavigationTimingNotRestoredReasons {
    _detected: (),
}

impl PerformanceNavigationTimingNotRestoredReasons {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.notRestoredReasons")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.confidence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.confidence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceNavigationTimingConfidence {
    _detected: (),
}

impl PerformanceNavigationTimingConfidence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.confidence")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.activationStart`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.activationStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceNavigationTimingActivationStart {
    _detected: (),
}

impl PerformanceNavigationTimingActivationStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceNavigationTiming.activationStart")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceTimingConfidence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceTimingConfidence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceTimingConfidence {
    _detected: (),
}

impl PerformanceTimingConfidence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PerformanceTimingConfidence")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
