//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{
    BlobEvent, Global, MediaRecorder, PerformanceResourceTiming, SharedWorker, Window,
};

/// Proof that the scope has `PerformanceResourceTiming.contentType`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformanceResourceTiming.contentType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingContentType {
    _detected: (),
}

impl PerformanceResourceTimingContentType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.contentType")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.contentEncoding`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceResourceTiming.contentEncoding`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingContentEncoding {
    _detected: (),
}

impl PerformanceResourceTimingContentEncoding {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.contentEncoding")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaRecorder.audioBitrateMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaRecorder.audioBitrateMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaRecorderAudioBitrateMode {
    _detected: (),
}

impl MediaRecorderAudioBitrateMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaRecorder.audioBitrateMode")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BlobEvent.timecode`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.BlobEvent.timecode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BlobEventTimecode {
    _detected: (),
}

impl BlobEventTimecode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "BlobEvent.timecode"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLGeolocationElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlGeolocationElement {
    _detected: (),
}

impl HtmlGeolocationElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLGeolocationElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageBucketManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct StorageBucketManager {
    _detected: (),
}

impl StorageBucketManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageBucketManager"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageBucket`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct StorageBucket {
    _detected: (),
}

impl StorageBucket {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageBucket"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageAccessHandle`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct StorageAccessHandle {
    _detected: (),
}

impl StorageAccessHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageAccessHandle"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageAccessHandle.SharedWorker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.SharedWorker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct StorageAccessHandleSharedWorker {
    _detected: (),
}

impl StorageAccessHandleSharedWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "StorageAccessHandle.SharedWorker")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeInstallPromptEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BeforeInstallPromptEvent {
    _detected: (),
}

impl BeforeInstallPromptEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BeforeInstallPromptEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeInstallPromptEvent.prompt`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent.prompt`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BeforeInstallPromptEventPrompt {
    _detected: (),
}

impl BeforeInstallPromptEventPrompt {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BeforeInstallPromptEvent.prompt")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BarcodeDetector`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BarcodeDetector`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BarcodeDetector {
    _detected: (),
}

impl BarcodeDetector {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BarcodeDetector"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioDecoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioDecoder {
    _detected: (),
}

impl AudioDecoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioDecoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoDecoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoDecoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoDecoder {
    _detected: (),
}

impl VideoDecoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoDecoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioEncoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioEncoder {
    _detected: (),
}

impl AudioEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioEncoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoEncoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoEncoder {
    _detected: (),
}

impl VideoEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoEncoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EncodedAudioChunk`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EncodedAudioChunk`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EncodedAudioChunk {
    _detected: (),
}

impl EncodedAudioChunk {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EncodedAudioChunk"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
