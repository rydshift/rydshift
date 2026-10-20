//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{
    DeviceMotionEvent, Global, PerformancePaintTiming, ReadableStream, Selection, Window,
};

/// Proof that the scope has `DeviceMotionEvent.requestPermission`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.DeviceMotionEvent.requestPermission_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DeviceMotionEventRequestPermission {
    _detected: (),
}

impl DeviceMotionEventRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "DeviceMotionEvent.requestPermission")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_s3tc_srgb`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc_srgb`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebglCompressedTextureS3TcSrgb {
    _detected: (),
}

impl WebglCompressedTextureS3TcSrgb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WEBGL_compressed_texture_s3tc_srgb")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CropTarget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CropTarget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CropTarget {
    _detected: (),
}

impl CropTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CropTarget"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BrowserCaptureMediaStreamTrack`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BrowserCaptureMediaStreamTrack {
    _detected: (),
}

impl BrowserCaptureMediaStreamTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BrowserCaptureMediaStreamTrack")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BrowserCaptureMediaStreamTrack.cropTo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack.cropTo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BrowserCaptureMediaStreamTrackCropTo {
    _detected: (),
}

impl BrowserCaptureMediaStreamTrackCropTo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BrowserCaptureMediaStreamTrack.cropTo")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BrowserCaptureMediaStreamTrack.restrictTo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack.restrictTo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BrowserCaptureMediaStreamTrackRestrictTo {
    _detected: (),
}

impl BrowserCaptureMediaStreamTrackRestrictTo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BrowserCaptureMediaStreamTrack.restrictTo")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Profiler`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Profiler {
    _detected: (),
}

impl Profiler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Profiler"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TimeEvent`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TimeEvent {
    _detected: (),
}

impl TimeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TimeEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PressureObserver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureObserver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PressureObserver {
    _detected: (),
}

impl PressureObserver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PressureObserver"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PressureRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PressureRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PressureRecord {
    _detected: (),
}

impl PressureRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PressureRecord"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformancePaintTiming.paintTime`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformancePaintTimingPaintTime {
    _detected: (),
}

impl PerformancePaintTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformancePaintTiming.paintTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformancePaintTiming.presentationTime`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformancePaintTimingPresentationTime {
    _detected: (),
}

impl PerformancePaintTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformancePaintTiming.presentationTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableStream.from`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStream.from_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ReadableStreamFrom {
    _detected: (),
}

impl ReadableStreamFrom {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "ReadableStream.from"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableStreamBYOBReader`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ReadableStreamByobReader {
    _detected: (),
}

impl ReadableStreamByobReader {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ReadableStreamBYOBReader"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableByteStreamController`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ReadableByteStreamController {
    _detected: (),
}

impl ReadableByteStreamController {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "ReadableByteStreamController")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReadableStreamBYOBRequest`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBRequest`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ReadableStreamByobRequest {
    _detected: (),
}

impl ReadableStreamByobRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ReadableStreamBYOBRequest"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Selection.direction`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Selection.direction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SelectionDirection {
    _detected: (),
}

impl SelectionDirection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Selection.direction"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
