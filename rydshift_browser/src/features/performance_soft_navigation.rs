//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window};

/// Proof that the scope has `PerformanceSoftNavigation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceSoftNavigation {
    _detected: (),
}

impl PerformanceSoftNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceSoftNavigation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XMLHttpRequest.setPrivateToken`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XMLHttpRequest.setPrivateToken`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XmlHttpRequestSetPrivateToken {
    _detected: (),
}

impl XmlHttpRequestSetPrivateToken {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XMLHttpRequest.setPrivateToken")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLightProbe`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrLightProbe {
    _detected: (),
}

impl XrLightProbe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRLightProbe"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLightEstimate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrLightEstimate {
    _detected: (),
}

impl XrLightEstimate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRLightEstimate"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFencedFrameElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlFencedFrameElement {
    _detected: (),
}

impl HtmlFencedFrameElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLFencedFrameElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FencedFrameConfig`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FencedFrameConfig`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FencedFrameConfig {
    _detected: (),
}

impl FencedFrameConfig {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FencedFrameConfig"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Fence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Fence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Fence {
    _detected: (),
}

impl Fence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Fence"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentPictureInPicture`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPicture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentPictureInPicture {
    _detected: (),
}

impl DocumentPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "DocumentPictureInPicture"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentPictureInPictureEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentPictureInPictureEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentPictureInPictureEvent {
    _detected: (),
}

impl DocumentPictureInPictureEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "DocumentPictureInPictureEvent")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFMessage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFMessage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NdefMessage {
    _detected: (),
}

impl NdefMessage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFMessage"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NdefRecord {
    _detected: (),
}

impl NdefRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFRecord"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReader`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NdefReader {
    _detected: (),
}

impl NdefReader {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFReader"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReader.makeReadOnly`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.makeReadOnly`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NdefReaderMakeReadOnly {
    _detected: (),
}

impl NdefReaderMakeReadOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NDEFReader.makeReadOnly"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReadingEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReadingEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NdefReadingEvent {
    _detected: (),
}

impl NdefReadingEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFReadingEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_s3tc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebglCompressedTextureS3Tc {
    _detected: (),
}

impl WebglCompressedTextureS3Tc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WEBGL_compressed_texture_s3tc")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WindowControlsOverlay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlay`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowControlsOverlay {
    _detected: (),
}

impl WindowControlsOverlay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WindowControlsOverlay"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WindowControlsOverlayGeometryChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WindowControlsOverlayGeometryChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowControlsOverlayGeometryChangeEvent {
    _detected: (),
}

impl WindowControlsOverlayGeometryChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WindowControlsOverlayGeometryChangeEvent")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
