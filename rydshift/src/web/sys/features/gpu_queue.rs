// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GPUQueue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuQueue {
    _detected: (),
}

impl GpuQueue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUQueue"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUQuerySet`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuQuerySet {
    _detected: (),
}

impl GpuQuerySet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUQuerySet"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCanvasContext`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuCanvasContext {
    _detected: (),
}

impl GpuCanvasContext {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUCanvasContext"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCanvasContext.getConfiguration`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext.getConfiguration`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuCanvasContextGetConfiguration {
    _detected: (),
}

impl GpuCanvasContextGetConfiguration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUCanvasContext.getConfiguration")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUDeviceLostInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDeviceLostInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuDeviceLostInfo {
    _detected: (),
}

impl GpuDeviceLostInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUDeviceLostInfo"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUError`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuError {
    _detected: (),
}

impl GpuError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUError"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUValidationError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUValidationError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuValidationError {
    _detected: (),
}

impl GpuValidationError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUValidationError"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUOutOfMemoryError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUOutOfMemoryError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuOutOfMemoryError {
    _detected: (),
}

impl GpuOutOfMemoryError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUOutOfMemoryError"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUInternalError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUInternalError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuInternalError {
    _detected: (),
}

impl GpuInternalError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUInternalError"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUUncapturedErrorEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUUncapturedErrorEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuUncapturedErrorEvent {
    _detected: (),
}

impl GpuUncapturedErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "GPUUncapturedErrorEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `QuotaExceededError`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.QuotaExceededError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct QuotaExceededError {
    _detected: (),
}

impl QuotaExceededError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "QuotaExceededError"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MIDIInputMap`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MIDIInputMap`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MidiInputMap {
    _detected: (),
}

impl MidiInputMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "MIDIInputMap"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
