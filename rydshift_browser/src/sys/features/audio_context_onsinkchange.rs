// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `AudioContext.onsinkchange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.sinkchange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextOnsinkchange {
    _detected: (),
}

impl AudioContextOnsinkchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioContext.onsinkchange"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.onerror`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.error_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextOnerror {
    _detected: (),
}

impl AudioContextOnerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioContext.onerror"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.playbackStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.playbackStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextPlaybackStats {
    _detected: (),
}

impl AudioContextPlaybackStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioContext.playbackStats"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.setSinkId`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.setSinkId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextSetSinkId {
    _detected: (),
}

impl AudioContextSetSinkId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioContext.setSinkId"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.createMediaStreamTrackSource`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioContext.createMediaStreamTrackSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioContextCreateMediaStreamTrackSource {
    _detected: (),
}

impl AudioContextCreateMediaStreamTrackSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioContext.createMediaStreamTrackSource")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioSinkInfo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioSinkInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioSinkInfo {
    _detected: (),
}

impl AudioSinkInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioSinkInfo"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OfflineAudioContext.resume`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.resume`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OfflineAudioContextResume {
    _detected: (),
}

impl OfflineAudioContextResume {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "OfflineAudioContext.resume"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OfflineAudioContext.suspend`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.suspend`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OfflineAudioContextSuspend {
    _detected: (),
}

impl OfflineAudioContextSuspend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OfflineAudioContext.suspend")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.automationRate`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.automationRate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioParamAutomationRate {
    _detected: (),
}

impl AudioParamAutomationRate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioParam.automationRate"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.linearRampToValueAtTime`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.linearRampToValueAtTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioParamLinearRampToValueAtTime {
    _detected: (),
}

impl AudioParamLinearRampToValueAtTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.linearRampToValueAtTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.exponentialRampToValueAtTime`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.exponentialRampToValueAtTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioParamExponentialRampToValueAtTime {
    _detected: (),
}

impl AudioParamExponentialRampToValueAtTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.exponentialRampToValueAtTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
