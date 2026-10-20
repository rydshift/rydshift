// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Window.documentPictureInPicture`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.documentPictureInPicture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowDocumentPictureInPicture {
    _detected: (),
}

impl WindowDocumentPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Window.documentPictureInPicture")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.event`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowEvent {
    _detected: (),
}

impl WindowEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.event"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.orientation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.orientation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOrientation {
    _detected: (),
}

impl WindowOrientation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.orientation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onorientationchange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.orientationchange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnorientationchange {
    _detected: (),
}

impl WindowOnorientationchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.onorientationchange"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onappinstalled`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.appinstalled_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnappinstalled {
    _detected: (),
}

impl WindowOnappinstalled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.onappinstalled"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.onbeforeinstallprompt`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.beforeinstallprompt_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOnbeforeinstallprompt {
    _detected: (),
}

impl WindowOnbeforeinstallprompt {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Window.onbeforeinstallprompt")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.fetchLater`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.fetchLater`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowFetchLater {
    _detected: (),
}

impl WindowFetchLater {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.fetchLater"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.external`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.external`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowExternal {
    _detected: (),
}

impl WindowExternal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.external"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.requestIdleCallback`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.requestIdleCallback`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowRequestIdleCallback {
    _detected: (),
}

impl WindowRequestIdleCallback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.requestIdleCallback"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.cancelIdleCallback`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.cancelIdleCallback`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowCancelIdleCallback {
    _detected: (),
}

impl WindowCancelIdleCallback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.cancelIdleCallback"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.devicePixelRatio`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.devicePixelRatio`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowDevicePixelRatio {
    _detected: (),
}

impl WindowDevicePixelRatio {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.devicePixelRatio"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
