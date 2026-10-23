// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLFrameElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameElement {
    _detected: (),
}

impl HtmlFrameElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLFrameElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLDirectoryElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDirectoryElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlDirectoryElement {
    _detected: (),
}

impl HtmlDirectoryElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLDirectoryElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFontElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFontElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFontElement {
    _detected: (),
}

impl HtmlFontElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLFontElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLParamElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLParamElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlParamElement {
    _detected: (),
}

impl HtmlParamElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLParamElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `External`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.External`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct External {
    _detected: (),
}

impl External {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "External"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `External.IsSearchProviderInstalled`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.External.IsSearchProviderInstalled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExternalIsSearchProviderInstalled {
    _detected: (),
}

impl ExternalIsSearchProviderInstalled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "External.IsSearchProviderInstalled")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdleDetector`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdleDetector {
    _detected: (),
}

impl IdleDetector {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "IdleDetector"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCapture {
    _detected: (),
}

impl ImageCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ImageCapture"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.takePhoto`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.takePhoto`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureTakePhoto {
    _detected: (),
}

impl ImageCaptureTakePhoto {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageCapture.takePhoto"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.getPhotoSettings`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.getPhotoSettings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureGetPhotoSettings {
    _detected: (),
}

impl ImageCaptureGetPhotoSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ImageCapture.getPhotoSettings")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.grabFrame`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.grabFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureGrabFrame {
    _detected: (),
}

impl ImageCaptureGrabFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ImageCapture.grabFrame"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
