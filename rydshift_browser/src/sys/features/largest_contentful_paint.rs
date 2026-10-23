// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `LargestContentfulPaint`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LargestContentfulPaint {
    _detected: (),
}

impl LargestContentfulPaint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LargestContentfulPaint"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint.paintTime`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LargestContentfulPaintPaintTime {
    _detected: (),
}

impl LargestContentfulPaintPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "LargestContentfulPaint.paintTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LargestContentfulPaint.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LargestContentfulPaintPresentationTime {
    _detected: (),
}

impl LargestContentfulPaintPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "LargestContentfulPaint.presentationTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShift {
    _detected: (),
}

impl LayoutShift {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LayoutShift"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift.sources`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.sources`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShiftSources {
    _detected: (),
}

impl LayoutShiftSources {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "LayoutShift.sources"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShiftAttribution`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShiftAttribution {
    _detected: (),
}

impl LayoutShiftAttribution {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LayoutShiftAttribution"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FontData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontData {
    _detected: (),
}

impl FontData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FontData"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTiming {
    _detected: (),
}

impl PerformanceLongAnimationFrameTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PerformanceLongAnimationFrameTiming")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming.paintTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTimingPaintTime {
    _detected: (),
}

impl PerformanceLongAnimationFrameTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceLongAnimationFrameTiming.paintTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTimingPresentationTime {
    _detected: (),
}

impl PerformanceLongAnimationFrameTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceLongAnimationFrameTiming.presentationTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceScriptTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceScriptTiming {
    _detected: (),
}

impl PerformanceScriptTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceScriptTiming"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
