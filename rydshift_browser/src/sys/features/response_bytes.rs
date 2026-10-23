// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Response.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Response.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ResponseBytes {
    _detected: (),
}

impl ResponseBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Response.bytes"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Response.formData`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Response.formData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ResponseFormData {
    _detected: (),
}

impl ResponseFormData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Response.formData"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Response.textStream`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Response.textStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ResponseTextStream {
    _detected: (),
}

impl ResponseTextStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Response.textStream"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FetchLaterResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FetchLaterResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FetchLaterResult {
    _detected: (),
}

impl FetchLaterResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FetchLaterResult"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGFEGaussianBlurElement.edgeMode`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.SVGFEGaussianBlurElement.edgeMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgfeGaussianBlurElementEdgeMode {
    _detected: (),
}

impl SvgfeGaussianBlurElementEdgeMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGFEGaussianBlurElement.edgeMode")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGFEImageElement.crossOrigin`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGFEImageElement.crossOrigin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgfeImageElementCrossOrigin {
    _detected: (),
}

impl SvgfeImageElementCrossOrigin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGFEImageElement.crossOrigin")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemHandle.queryPermission`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.queryPermission`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileSystemHandleQueryPermission {
    _detected: (),
}

impl FileSystemHandleQueryPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "FileSystemHandle.queryPermission")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemHandle.requestPermission`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FileSystemHandle.requestPermission`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileSystemHandleRequestPermission {
    _detected: (),
}

impl FileSystemHandleRequestPermission {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "FileSystemHandle.requestPermission")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemFileHandle.createWritable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemFileHandle.createWritable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileSystemFileHandleCreateWritable {
    _detected: (),
}

impl FileSystemFileHandleCreateWritable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "FileSystemFileHandle.createWritable")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemWritableFileStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemWritableFileStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileSystemWritableFileStream {
    _detected: (),
}

impl FileSystemWritableFileStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "FileSystemWritableFileStream")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.vibrationActuator`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Gamepad.vibrationActuator`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadVibrationActuator {
    _detected: (),
}

impl GamepadVibrationActuator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Gamepad.vibrationActuator"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
