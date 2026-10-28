// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `BaseAudioContext.renderQuantumSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BaseAudioContext.renderQuantumSize`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BaseAudioContextRenderQuantumSize {
    _detected: (),
}

impl BaseAudioContextRenderQuantumSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "BaseAudioContext.renderQuantumSize")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.outputLatency`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioContext.outputLatency`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextOutputLatency {
    _detected: (),
}

impl AudioContextOutputLatency {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "AudioContext.outputLatency")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.sinkId`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.sinkId`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextSinkId {
    _detected: (),
}

impl AudioContextSinkId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioContext.sinkId"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.onsinkchange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.sinkchange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextOnsinkchange {
    _detected: (),
}

impl AudioContextOnsinkchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "AudioContext.onsinkchange")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.onerror`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.error_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextOnerror {
    _detected: (),
}

impl AudioContextOnerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioContext.onerror"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.playbackStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.playbackStats`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextPlaybackStats {
    _detected: (),
}

impl AudioContextPlaybackStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "AudioContext.playbackStats")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.setSinkId`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.setSinkId`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextSetSinkId {
    _detected: (),
}

impl AudioContextSetSinkId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "AudioContext.setSinkId"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.createMediaStreamTrackSource`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioContext.createMediaStreamTrackSource`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextCreateMediaStreamTrackSource {
    _detected: (),
}

impl AudioContextCreateMediaStreamTrackSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "AudioContext.createMediaStreamTrackSource")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioSinkInfo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioSinkInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioSinkInfo {
    _detected: (),
}

impl AudioSinkInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "AudioSinkInfo"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OfflineAudioContext.resume`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.resume`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OfflineAudioContextResume {
    _detected: (),
}

impl OfflineAudioContextResume {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OfflineAudioContext.resume")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OfflineAudioContext.suspend`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.suspend`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OfflineAudioContextSuspend {
    _detected: (),
}

impl OfflineAudioContextSuspend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OfflineAudioContext.suspend")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
