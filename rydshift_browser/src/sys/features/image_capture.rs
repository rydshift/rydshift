// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ImageCapture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCapture {
    _detected: (),
}

impl ImageCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ImageCapture"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.takePhoto`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.takePhoto`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureTakePhoto {
    _detected: (),
}

impl ImageCaptureTakePhoto {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageCapture.takePhoto"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.getPhotoSettings`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.getPhotoSettings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureGetPhotoSettings {
    _detected: (),
}

impl ImageCaptureGetPhotoSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ImageCapture.getPhotoSettings")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.grabFrame`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.grabFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureGrabFrame {
    _detected: (),
}

impl ImageCaptureGrabFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageCapture.grabFrame"))]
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

/// Proof that the scope has `OrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OrientationSensor {
    _detected: (),
}

impl OrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "OrientationSensor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AbsoluteOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AbsoluteOrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AbsoluteOrientationSensor {
    _detected: (),
}

impl AbsoluteOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AbsoluteOrientationSensor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RelativeOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RelativeOrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RelativeOrientationSensor {
    _detected: (),
}

impl RelativeOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RelativeOrientationSensor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
