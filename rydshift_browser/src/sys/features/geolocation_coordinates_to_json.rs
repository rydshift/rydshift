// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GeolocationCoordinates.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationCoordinates.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GeolocationCoordinatesToJson {
    _detected: (),
}

impl GeolocationCoordinatesToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GeolocationCoordinates.toJSON")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Screen.isExtended`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.isExtended`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenIsExtended {
    _detected: (),
}

impl ScreenIsExtended {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Screen.isExtended"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Screen.onchange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.change_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOnchange {
    _detected: (),
}

impl ScreenOnchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Screen.onchange"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaretPosition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaretPosition {
    _detected: (),
}

impl CaretPosition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CaretPosition"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaretPosition.getClientRect`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition.getClientRect`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaretPositionGetClientRect {
    _detected: (),
}

impl CaretPositionGetClientRect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaretPosition.getClientRect")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VisualViewport.onscrollend`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.VisualViewport.scrollend_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VisualViewportOnscrollend {
    _detected: (),
}

impl VisualViewportOnscrollend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VisualViewport.onscrollend"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PermissionsPolicy`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PermissionsPolicy {
    _detected: (),
}

impl PermissionsPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PermissionsPolicy"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSession {
    _detected: (),
}

impl MediaSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaSession"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setPositionState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.setPositionState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetPositionState {
    _detected: (),
}

impl MediaSessionSetPositionState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setPositionState")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setMicrophoneActive`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setMicrophoneActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetMicrophoneActive {
    _detected: (),
}

impl MediaSessionSetMicrophoneActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setMicrophoneActive")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setCameraActive`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setCameraActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetCameraActive {
    _detected: (),
}

impl MediaSessionSetCameraActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setCameraActive")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
