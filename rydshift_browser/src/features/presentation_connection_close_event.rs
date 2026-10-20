//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{FileSystemFileHandle, FileSystemHandle, Global, Window};

/// Proof that the scope has `PresentationConnectionCloseEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionCloseEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationConnectionCloseEvent {
    _detected: (),
}

impl PresentationConnectionCloseEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PresentationConnectionCloseEvent")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionList`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationConnectionList {
    _detected: (),
}

impl PresentationConnectionList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationConnectionList"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageCapture {
    _detected: (),
}

impl ImageCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ImageCapture"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.takePhoto`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.takePhoto`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageCaptureTakePhoto {
    _detected: (),
}

impl ImageCaptureTakePhoto {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageCapture.takePhoto"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.getPhotoSettings`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.getPhotoSettings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageCaptureGetPhotoSettings {
    _detected: (),
}

impl ImageCaptureGetPhotoSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ImageCapture.getPhotoSettings")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.grabFrame`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.grabFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageCaptureGrabFrame {
    _detected: (),
}

impl ImageCaptureGrabFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageCapture.grabFrame"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemHandle.queryPermission`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.queryPermission`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FileSystemHandleQueryPermission {
    _detected: (),
}

impl FileSystemHandleQueryPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "FileSystemHandle.queryPermission")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemHandle.requestPermission`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.requestPermission`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FileSystemHandleRequestPermission {
    _detected: (),
}

impl FileSystemHandleRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "FileSystemHandle.requestPermission")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemFileHandle.createWritable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemFileHandle.createWritable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FileSystemFileHandleCreateWritable {
    _detected: (),
}

impl FileSystemFileHandleCreateWritable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "FileSystemFileHandle.createWritable")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemWritableFileStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemWritableFileStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FileSystemWritableFileStream {
    _detected: (),
}

impl FileSystemWritableFileStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "FileSystemWritableFileStream")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OrientationSensor {
    _detected: (),
}

impl OrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "OrientationSensor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AbsoluteOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AbsoluteOrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AbsoluteOrientationSensor {
    _detected: (),
}

impl AbsoluteOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AbsoluteOrientationSensor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RelativeOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RelativeOrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RelativeOrientationSensor {
    _detected: (),
}

impl RelativeOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RelativeOrientationSensor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_frag_depth`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_frag_depth`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ExtFragDepth {
    _detected: (),
}

impl ExtFragDepth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EXT_frag_depth"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSupportedLimits {
    _detected: (),
}

impl GpuSupportedLimits {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUSupportedLimits"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxImmediateSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxImmediateSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSupportedLimitsMaxImmediateSize {
    _detected: (),
}

impl GpuSupportedLimitsMaxImmediateSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxImmediateSize")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageBuffersInVertexStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInVertexStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSupportedLimitsMaxStorageBuffersInVertexStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageBuffersInVertexStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageBuffersInVertexStage")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
