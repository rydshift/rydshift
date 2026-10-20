// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MediaStreamTrack.getCapabilities`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.getCapabilities`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackGetCapabilities {
    _detected: (),
}

impl MediaStreamTrackGetCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.getCapabilities")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.stats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.stats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackStats {
    _detected: (),
}

impl MediaStreamTrackStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaStreamTrack.stats"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.onconfigurationchange`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.configurationchange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackOnconfigurationchange {
    _detected: (),
}

impl MediaStreamTrackOnconfigurationchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.onconfigurationchange")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.contentHint`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.contentHint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackContentHint {
    _detected: (),
}

impl MediaStreamTrackContentHint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.contentHint")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.getCaptureHandle`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.getCaptureHandle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackGetCaptureHandle {
    _detected: (),
}

impl MediaStreamTrackGetCaptureHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.getCaptureHandle")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrack.oncapturehandlechange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.capturehandlechange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackOncapturehandlechange {
    _detected: (),
}

impl MediaStreamTrackOncapturehandlechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaStreamTrack.oncapturehandlechange")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OverconstrainedError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OverconstrainedError {
    _detected: (),
}

impl OverconstrainedError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "OverconstrainedError"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OverconstrainedError.constraint`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OverconstrainedError.constraint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OverconstrainedErrorConstraint {
    _detected: (),
}

impl OverconstrainedErrorConstraint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OverconstrainedError.constraint")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaDevices.ondevicechange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.devicechange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDevicesOndevicechange {
    _detected: (),
}

impl MediaDevicesOndevicechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaDevices.ondevicechange")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaDevices.selectAudioOutput`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaDevices.selectAudioOutput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDevicesSelectAudioOutput {
    _detected: (),
}

impl MediaDevicesSelectAudioOutput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaDevices.selectAudioOutput")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaDevices.getDisplayMedia`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.getDisplayMedia`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDevicesGetDisplayMedia {
    _detected: (),
}

impl MediaDevicesGetDisplayMedia {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaDevices.getDisplayMedia")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
