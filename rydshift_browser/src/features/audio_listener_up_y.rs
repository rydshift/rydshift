//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{AudioListener, AudioWorklet, Window};

/// Proof that the scope has `AudioListener.upY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerUpY {
    _detected: (),
}

impl AudioListenerUpY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.upY"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upZ`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerUpZ {
    _detected: (),
}

impl AudioListenerUpZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.upZ"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioProcessingEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioProcessingEvent {
    _detected: (),
}

impl AudioProcessingEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioProcessingEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackAudioSourceNode`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaStreamTrackAudioSourceNode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackAudioSourceNode {
    _detected: (),
}

impl MediaStreamTrackAudioSourceNode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "MediaStreamTrackAudioSourceNode")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScriptProcessorNode`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ScriptProcessorNode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ScriptProcessorNode {
    _detected: (),
}

impl ScriptProcessorNode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ScriptProcessorNode"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioWorklet.port`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioWorklet.port`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioWorkletPort {
    _detected: (),
}

impl AudioWorkletPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioWorklet.port"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioPlaybackStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioPlaybackStats {
    _detected: (),
}

impl AudioPlaybackStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioPlaybackStats"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongTaskTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongTaskTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceLongTaskTiming {
    _detected: (),
}

impl PerformanceLongTaskTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceLongTaskTiming"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskAttributionTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TaskAttributionTiming {
    _detected: (),
}

impl TaskAttributionTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TaskAttributionTiming"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCompositionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrCompositionLayer {
    _detected: (),
}

impl XrCompositionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCompositionLayer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRProjectionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrProjectionLayer {
    _detected: (),
}

impl XrProjectionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRProjectionLayer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRQuadLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrQuadLayer {
    _detected: (),
}

impl XrQuadLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRQuadLayer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCylinderLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrCylinderLayer {
    _detected: (),
}

impl XrCylinderLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCylinderLayer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XREquirectLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrEquirectLayer {
    _detected: (),
}

impl XrEquirectLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XREquirectLayer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCubeLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrCubeLayer {
    _detected: (),
}

impl XrCubeLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCubeLayer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSubImage {
    _detected: (),
}

impl XrSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRSubImage"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlSubImage {
    _detected: (),
}

impl XrWebGlSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRWebGLSubImage"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
