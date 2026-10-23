// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Window.showOpenFilePicker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showOpenFilePicker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowShowOpenFilePicker {
    _detected: (),
}

impl WindowShowOpenFilePicker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.showOpenFilePicker"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.showSaveFilePicker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showSaveFilePicker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowShowSaveFilePicker {
    _detected: (),
}

impl WindowShowSaveFilePicker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.showSaveFilePicker"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.showDirectoryPicker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showDirectoryPicker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowShowDirectoryPicker {
    _detected: (),
}

impl WindowShowDirectoryPicker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.showDirectoryPicker"))]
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

/// Proof that the scope has `Window.queryLocalFonts`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.queryLocalFonts`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowQueryLocalFonts {
    _detected: (),
}

impl WindowQueryLocalFonts {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.queryLocalFonts"))]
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

/// Proof that the scope has `Window.ondeviceorientationabsolute`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.deviceorientationabsolute_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowOndeviceorientationabsolute {
    _detected: (),
}

impl WindowOndeviceorientationabsolute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Window.ondeviceorientationabsolute")
    )]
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

/// Proof that the scope has `Window.launchQueue`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.launchQueue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowLaunchQueue {
    _detected: (),
}

impl WindowLaunchQueue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.launchQueue"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.getScreenDetails`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.getScreenDetails`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowGetScreenDetails {
    _detected: (),
}

impl WindowGetScreenDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.getScreenDetails"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
