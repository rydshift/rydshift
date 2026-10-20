// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `AudioProcessingEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioProcessingEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioProcessingEvent {
    _detected: (),
}

impl AudioProcessingEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioProcessingEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackAudioSourceNode`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaStreamTrackAudioSourceNode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackAudioSourceNode {
    _detected: (),
}

impl MediaStreamTrackAudioSourceNode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "MediaStreamTrackAudioSourceNode")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScriptProcessorNode`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ScriptProcessorNode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScriptProcessorNode {
    _detected: (),
}

impl ScriptProcessorNode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ScriptProcessorNode"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioWorklet.port`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioWorklet.port`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioWorkletPort {
    _detected: (),
}

impl AudioWorkletPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioWorklet.port"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioPlaybackStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioPlaybackStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioPlaybackStats {
    _detected: (),
}

impl AudioPlaybackStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioPlaybackStats"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongTaskTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongTaskTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongTaskTiming {
    _detected: (),
}

impl PerformanceLongTaskTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceLongTaskTiming"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskAttributionTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TaskAttributionTiming {
    _detected: (),
}

impl TaskAttributionTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TaskAttributionTiming"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCompositionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrCompositionLayer {
    _detected: (),
}

impl XrCompositionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCompositionLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRProjectionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrProjectionLayer {
    _detected: (),
}

impl XrProjectionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRProjectionLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRQuadLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrQuadLayer {
    _detected: (),
}

impl XrQuadLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRQuadLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCylinderLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrCylinderLayer {
    _detected: (),
}

impl XrCylinderLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCylinderLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XREquirectLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrEquirectLayer {
    _detected: (),
}

impl XrEquirectLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XREquirectLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
