// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MediaDevices.setCaptureHandleConfig`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaDevices.setCaptureHandleConfig`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDevicesSetCaptureHandleConfig {
    _detected: (),
}

impl MediaDevicesSetCaptureHandleConfig {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaDevices.setCaptureHandleConfig")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaDevices.getDisplayMedia`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.getDisplayMedia`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaDevicesGetDisplayMedia {
    _detected: (),
}

impl MediaDevicesGetDisplayMedia {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaDevices.getDisplayMedia")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InputDeviceInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputDeviceInfo {
    _detected: (),
}

impl InputDeviceInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "InputDeviceInfo"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceInfo.getCapabilities`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InputDeviceInfo.getCapabilities`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputDeviceInfoGetCapabilities {
    _detected: (),
}

impl InputDeviceInfoGetCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "InputDeviceInfo.getCapabilities")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackProcessor`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaStreamTrackProcessor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaStreamTrackProcessor {
    _detected: (),
}

impl MediaStreamTrackProcessor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "MediaStreamTrackProcessor")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoTrackGenerator`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackGenerator`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoTrackGenerator {
    _detected: (),
}

impl VideoTrackGenerator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "VideoTrackGenerator"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSession {
    _detected: (),
}

impl MediaSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "MediaSession"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setPositionState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.setPositionState`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetPositionState {
    _detected: (),
}

impl MediaSessionSetPositionState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaSession.setPositionState")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setMicrophoneActive`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setMicrophoneActive`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetMicrophoneActive {
    _detected: (),
}

impl MediaSessionSetMicrophoneActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaSession.setMicrophoneActive")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setCameraActive`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setCameraActive`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetCameraActive {
    _detected: (),
}

impl MediaSessionSetCameraActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaSession.setCameraActive")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setScreenshareActive`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaSession.setScreenshareActive`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetScreenshareActive {
    _detected: (),
}

impl MediaSessionSetScreenshareActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaSession.setScreenshareActive")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
