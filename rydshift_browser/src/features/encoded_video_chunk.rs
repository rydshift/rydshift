//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Request, Window};

/// Proof that the scope has `EncodedVideoChunk`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedVideoChunk`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EncodedVideoChunk {
    _detected: (),
}

impl EncodedVideoChunk {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EncodedVideoChunk"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioData`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioData {
    _detected: (),
}

impl AudioData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioData"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoFrame`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoFrame {
    _detected: (),
}

impl VideoFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoFrame"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoFrame.rotation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VideoFrame.rotation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoFrameRotation {
    _detected: (),
}

impl VideoFrameRotation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VideoFrame.rotation"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoFrame.flip`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VideoFrame.flip`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoFrameFlip {
    _detected: (),
}

impl VideoFrameFlip {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VideoFrame.flip"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoFrame.metadata`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VideoFrame.metadata`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoFrameMetadata {
    _detected: (),
}

impl VideoFrameMetadata {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VideoFrame.metadata"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoColorSpace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoColorSpace {
    _detected: (),
}

impl VideoColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoColorSpace"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageDecoder`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageDecoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageDecoder {
    _detected: (),
}

impl ImageDecoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ImageDecoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageTrackList`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrackList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageTrackList {
    _detected: (),
}

impl ImageTrackList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ImageTrackList"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageTrack`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ImageTrack`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ImageTrack {
    _detected: (),
}

impl ImageTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ImageTrack"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSNestedDeclarations`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSNestedDeclarations`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssNestedDeclarations {
    _detected: (),
}

impl CssNestedDeclarations {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSNestedDeclarations"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.keepalive`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Request.keepalive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestKeepalive {
    _detected: (),
}

impl RequestKeepalive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.keepalive"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.isReloadNavigation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.isReloadNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestIsReloadNavigation {
    _detected: (),
}

impl RequestIsReloadNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.isReloadNavigation"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.isHistoryNavigation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.isHistoryNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestIsHistoryNavigation {
    _detected: (),
}

impl RequestIsHistoryNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Request.isHistoryNavigation")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.duplex`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.duplex`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestDuplex {
    _detected: (),
}

impl RequestDuplex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.duplex"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.targetAddressSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.targetAddressSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestTargetAddressSpace {
    _detected: (),
}

impl RequestTargetAddressSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.targetAddressSpace"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.body`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Request.body`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestBody {
    _detected: (),
}

impl RequestBody {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.body"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
