// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `IdleDetector`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdleDetector {
    _detected: (),
}

impl IdleDetector {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "IdleDetector"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCapture {
    _detected: (),
}

impl ImageCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ImageCapture"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.takePhoto`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.takePhoto`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureTakePhoto {
    _detected: (),
}

impl ImageCaptureTakePhoto {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ImageCapture.takePhoto"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.getPhotoSettings`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.getPhotoSettings`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureGetPhotoSettings {
    _detected: (),
}

impl ImageCaptureGetPhotoSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ImageCapture.getPhotoSettings")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ImageCapture.grabFrame`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ImageCapture.grabFrame`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ImageCaptureGrabFrame {
    _detected: (),
}

impl ImageCaptureGrabFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ImageCapture.grabFrame"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Ink`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Ink`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Ink {
    _detected: (),
}

impl Ink {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Ink"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DelegatedInkTrailPresenter`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.DelegatedInkTrailPresenter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DelegatedInkTrailPresenter {
    _detected: (),
}

impl DelegatedInkTrailPresenter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "DelegatedInkTrailPresenter")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputDeviceCapabilities {
    _detected: (),
}

impl InputDeviceCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "InputDeviceCapabilities")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.scrollMargin`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IntersectionObserver.scrollMargin`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverScrollMargin {
    _detected: (),
}

impl IntersectionObserverScrollMargin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "IntersectionObserver.scrollMargin")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.delay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.delay`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverDelay {
    _detected: (),
}

impl IntersectionObserverDelay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "IntersectionObserver.delay")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.trackVisibility`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.trackVisibility`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverTrackVisibility {
    _detected: (),
}

impl IntersectionObserverTrackVisibility {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "IntersectionObserver.trackVisibility")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
