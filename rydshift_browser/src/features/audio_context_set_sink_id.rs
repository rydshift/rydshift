//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{AudioContext, AudioListener, AudioParam, OfflineAudioContext, Window};

/// Proof that the scope has `AudioContext.setSinkId`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioContext.setSinkId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioContextSetSinkId {
    _detected: (),
}

impl AudioContextSetSinkId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioContext.setSinkId"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioContext.createMediaStreamTrackSource`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.AudioContext.createMediaStreamTrackSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioContextCreateMediaStreamTrackSource {
    _detected: (),
}

impl AudioContextCreateMediaStreamTrackSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioContext.createMediaStreamTrackSource")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioSinkInfo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AudioSinkInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioSinkInfo {
    _detected: (),
}

impl AudioSinkInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioSinkInfo"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OfflineAudioContext.resume`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.resume`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OfflineAudioContextResume {
    _detected: (),
}

impl OfflineAudioContextResume {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "OfflineAudioContext.resume"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OfflineAudioContext.suspend`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.suspend`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OfflineAudioContextSuspend {
    _detected: (),
}

impl OfflineAudioContextSuspend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OfflineAudioContext.suspend")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.automationRate`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.automationRate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioParamAutomationRate {
    _detected: (),
}

impl AudioParamAutomationRate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioParam.automationRate"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.linearRampToValueAtTime`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.linearRampToValueAtTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioParamLinearRampToValueAtTime {
    _detected: (),
}

impl AudioParamLinearRampToValueAtTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.linearRampToValueAtTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.exponentialRampToValueAtTime`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.exponentialRampToValueAtTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioParamExponentialRampToValueAtTime {
    _detected: (),
}

impl AudioParamExponentialRampToValueAtTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.exponentialRampToValueAtTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.cancelScheduledValues`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.cancelScheduledValues`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioParamCancelScheduledValues {
    _detected: (),
}

impl AudioParamCancelScheduledValues {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.cancelScheduledValues")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioParam.cancelAndHoldAtTime`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioParam.cancelAndHoldAtTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioParamCancelAndHoldAtTime {
    _detected: (),
}

impl AudioParamCancelAndHoldAtTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "AudioParam.cancelAndHoldAtTime")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.positionX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerPositionX {
    _detected: (),
}

impl AudioListenerPositionX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.positionX"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.positionY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerPositionY {
    _detected: (),
}

impl AudioListenerPositionY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.positionY"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.positionZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionZ`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerPositionZ {
    _detected: (),
}

impl AudioListenerPositionZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.positionZ"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.forwardX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerForwardX {
    _detected: (),
}

impl AudioListenerForwardX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.forwardX"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.forwardY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerForwardY {
    _detected: (),
}

impl AudioListenerForwardY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.forwardY"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.forwardZ`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardZ`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerForwardZ {
    _detected: (),
}

impl AudioListenerForwardZ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.forwardZ"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioListener.upX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AudioListenerUpX {
    _detected: (),
}

impl AudioListenerUpX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioListener.upX"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
