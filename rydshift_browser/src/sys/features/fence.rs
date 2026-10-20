// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Fence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Fence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Fence {
    _detected: (),
}

impl Fence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Fence"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentPictureInPicture`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPictureInPicture {
    _detected: (),
}

impl DocumentPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "DocumentPictureInPicture"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentPictureInPictureEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPictureEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPictureInPictureEvent {
    _detected: (),
}

impl DocumentPictureInPictureEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "DocumentPictureInPictureEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFMessage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFMessage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefMessage {
    _detected: (),
}

impl NdefMessage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFMessage"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefRecord {
    _detected: (),
}

impl NdefRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFRecord"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReader`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefReader {
    _detected: (),
}

impl NdefReader {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFReader"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReader.makeReadOnly`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.makeReadOnly`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefReaderMakeReadOnly {
    _detected: (),
}

impl NdefReaderMakeReadOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NDEFReader.makeReadOnly"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReadingEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReadingEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefReadingEvent {
    _detected: (),
}

impl NdefReadingEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFReadingEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_s3tc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglCompressedTextureS3Tc {
    _detected: (),
}

impl WebglCompressedTextureS3Tc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WEBGL_compressed_texture_s3tc")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WindowControlsOverlay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlay`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowControlsOverlay {
    _detected: (),
}

impl WindowControlsOverlay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WindowControlsOverlay"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WindowControlsOverlayGeometryChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlayGeometryChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowControlsOverlayGeometryChangeEvent {
    _detected: (),
}

impl WindowControlsOverlayGeometryChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WindowControlsOverlayGeometryChangeEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRPlane`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrPlane {
    _detected: (),
}

impl XrPlane {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRPlane"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
