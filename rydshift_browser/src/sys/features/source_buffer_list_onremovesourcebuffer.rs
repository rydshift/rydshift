// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `SourceBufferList.onremovesourcebuffer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.removesourcebuffer_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferListOnremovesourcebuffer {
    _detected: (),
}

impl SourceBufferListOnremovesourcebuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SourceBufferList.onremovesourcebuffer")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ManagedMediaSource`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ManagedMediaSource {
    _detected: (),
}

impl ManagedMediaSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ManagedMediaSource"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BufferedChangeEvent`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.BufferedChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BufferedChangeEvent {
    _detected: (),
}

impl BufferedChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BufferedChangeEvent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ManagedSourceBuffer`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedSourceBuffer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ManagedSourceBuffer {
    _detected: (),
}

impl ManagedSourceBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ManagedSourceBuffer"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackAudioStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackAudioStats {
    _detected: (),
}

impl MediaStreamTrackAudioStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaStreamTrackAudioStats"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackVideoStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackVideoStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackVideoStats {
    _detected: (),
}

impl MediaStreamTrackVideoStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaStreamTrackVideoStats"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLCameraElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlCameraElement {
    _detected: (),
}

impl HtmlCameraElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLCameraElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMicrophoneElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMicrophoneElement {
    _detected: (),
}

impl HtmlMicrophoneElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLMicrophoneElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLUserMediaElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlUserMediaElement {
    _detected: (),
}

impl HtmlUserMediaElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLUserMediaElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasCaptureMediaStreamTrack`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasCaptureMediaStreamTrack`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanvasCaptureMediaStreamTrack {
    _detected: (),
}

impl CanvasCaptureMediaStreamTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "CanvasCaptureMediaStreamTrack")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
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
