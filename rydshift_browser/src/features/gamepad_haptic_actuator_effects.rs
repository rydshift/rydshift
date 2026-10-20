//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{GamepadHapticActuator, Global, MediaDevices, MediaStreamTrack, Window};

/// Proof that the scope has `GamepadHapticActuator.effects`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.effects`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GamepadHapticActuatorEffects {
    _detected: (),
}

impl GamepadHapticActuatorEffects {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.effects")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.playEffect`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GamepadHapticActuatorPlayEffect {
    _detected: (),
}

impl GamepadHapticActuatorPlayEffect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.playEffect")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.reset`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.reset`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GamepadHapticActuatorReset {
    _detected: (),
}

impl GamepadHapticActuatorReset {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.reset")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.pulse`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadHapticActuator.pulse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GamepadHapticActuatorPulse {
    _detected: (),
}

impl GamepadHapticActuatorPulse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.pulse")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPositionTryRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPositionTryRule {
    _detected: (),
}

impl CssPositionTryRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPositionTryRule"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPositionTryDescriptors`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPositionTryDescriptors {
    _detected: (),
}

impl CssPositionTryDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPositionTryDescriptors"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPositionTryDescriptors.position-area`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.position-area`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPositionTryDescriptorsPositionArea {
    _detected: (),
}

impl CssPositionTryDescriptorsPositionArea {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSPositionTryDescriptors.position-area")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `URL.parse`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.URL.parse_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct UrlParse {
    _detected: (),
}

impl UrlParse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "URL.parse"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.muted`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.muted`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackMuted {
    _detected: (),
}

impl MediaStreamTrackMuted {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaStreamTrack.muted"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.getCapabilities`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.getCapabilities`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackGetCapabilities {
    _detected: (),
}

impl MediaStreamTrackGetCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.getCapabilities")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.stats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.stats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackStats {
    _detected: (),
}

impl MediaStreamTrackStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaStreamTrack.stats"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.contentHint`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.contentHint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackContentHint {
    _detected: (),
}

impl MediaStreamTrackContentHint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.contentHint")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.getCaptureHandle`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.getCaptureHandle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackGetCaptureHandle {
    _detected: (),
}

impl MediaStreamTrackGetCaptureHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.getCaptureHandle")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OverconstrainedError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OverconstrainedError {
    _detected: (),
}

impl OverconstrainedError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "OverconstrainedError"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OverconstrainedError.constraint`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError.constraint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OverconstrainedErrorConstraint {
    _detected: (),
}

impl OverconstrainedErrorConstraint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OverconstrainedError.constraint")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaDevices.selectAudioOutput`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaDevices.selectAudioOutput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaDevicesSelectAudioOutput {
    _detected: (),
}

impl MediaDevicesSelectAudioOutput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaDevices.selectAudioOutput")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaDevices.getDisplayMedia`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.getDisplayMedia`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaDevicesGetDisplayMedia {
    _detected: (),
}

impl MediaDevicesGetDisplayMedia {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaDevices.getDisplayMedia")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
