//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `Window.navigation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.navigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowNavigation {
    _detected: (),
}

impl WindowNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.navigation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.open`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.open`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowOpen {
    _detected: (),
}

impl WindowOpen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.open"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.originAgentCluster`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.originAgentCluster`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowOriginAgentCluster {
    _detected: (),
}

impl WindowOriginAgentCluster {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.originAgentCluster"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.showOpenFilePicker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showOpenFilePicker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowShowOpenFilePicker {
    _detected: (),
}

impl WindowShowOpenFilePicker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.showOpenFilePicker"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.showSaveFilePicker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showSaveFilePicker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowShowSaveFilePicker {
    _detected: (),
}

impl WindowShowSaveFilePicker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.showSaveFilePicker"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.showDirectoryPicker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.showDirectoryPicker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowShowDirectoryPicker {
    _detected: (),
}

impl WindowShowDirectoryPicker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.showDirectoryPicker"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.getDigitalGoodsService`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.getDigitalGoodsService`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowGetDigitalGoodsService {
    _detected: (),
}

impl WindowGetDigitalGoodsService {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Window.getDigitalGoodsService")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.viewport`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.viewport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowViewport {
    _detected: (),
}

impl WindowViewport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.viewport"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.getScreenDetails`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.getScreenDetails`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowGetScreenDetails {
    _detected: (),
}

impl WindowGetScreenDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.getScreenDetails"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.setResizable`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Window.setResizable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowSetResizable {
    _detected: (),
}

impl WindowSetResizable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.setResizable"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.cookieStore`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.cookieStore`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowCookieStore {
    _detected: (),
}

impl WindowCookieStore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.cookieStore"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.requestResize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.requestResize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowRequestResize {
    _detected: (),
}

impl WindowRequestResize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.requestResize"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.credentialless`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.credentialless`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowCredentialless {
    _detected: (),
}

impl WindowCredentialless {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.credentialless"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.crashReport`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.crashReport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowCrashReport {
    _detected: (),
}

impl WindowCrashReport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.crashReport"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.fence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.fence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowFence {
    _detected: (),
}

impl WindowFence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.fence"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.documentPictureInPicture`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.documentPictureInPicture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowDocumentPictureInPicture {
    _detected: (),
}

impl WindowDocumentPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Window.documentPictureInPicture")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Window.event`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WindowEvent {
    _detected: (),
}

impl WindowEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Window.event"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
