// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `DeviceMotionEventRotationRate`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEventRotationRate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventRotationRate {
    _detected: (),
}

impl DeviceMotionEventRotationRate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "DeviceMotionEventRotationRate")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DeviceMotionEvent.requestPermission`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEvent.requestPermission_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DeviceMotionEventRequestPermission {
    _detected: (),
}

impl DeviceMotionEventRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "DeviceMotionEvent.requestPermission")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_s3tc_srgb`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc_srgb`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglCompressedTextureS3TcSrgb {
    _detected: (),
}

impl WebglCompressedTextureS3TcSrgb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WEBGL_compressed_texture_s3tc_srgb")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CropTarget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CropTarget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CropTarget {
    _detected: (),
}

impl CropTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CropTarget"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BrowserCaptureMediaStreamTrack`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BrowserCaptureMediaStreamTrack {
    _detected: (),
}

impl BrowserCaptureMediaStreamTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BrowserCaptureMediaStreamTrack")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BrowserCaptureMediaStreamTrack.cropTo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack.cropTo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BrowserCaptureMediaStreamTrackCropTo {
    _detected: (),
}

impl BrowserCaptureMediaStreamTrackCropTo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BrowserCaptureMediaStreamTrack.cropTo")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BrowserCaptureMediaStreamTrack.restrictTo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack.restrictTo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BrowserCaptureMediaStreamTrackRestrictTo {
    _detected: (),
}

impl BrowserCaptureMediaStreamTrackRestrictTo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BrowserCaptureMediaStreamTrack.restrictTo")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Profiler`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Profiler {
    _detected: (),
}

impl Profiler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Profiler"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TimeEvent`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TimeEvent {
    _detected: (),
}

impl TimeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TimeEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PressureObserver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PressureObserver {
    _detected: (),
}

impl PressureObserver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PressureObserver"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PressureRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PressureRecord {
    _detected: (),
}

impl PressureRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PressureRecord"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
