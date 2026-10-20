// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRInputSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSource {
    _detected: (),
}

impl XrInputSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRInputSource"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSource.hand`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.hand`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourceHand {
    _detected: (),
}

impl XrInputSourceHand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRInputSource.hand"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSourceArray`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceArray`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourceArray {
    _detected: (),
}

impl XrInputSourceArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRInputSourceArray"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrLayer {
    _detected: (),
}

impl XrLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlLayer {
    _detected: (),
}

impl XrWebGlLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRWebGLLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSessionEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSessionEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionEvent {
    _detected: (),
}

impl XrSessionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRSessionEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSourceEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourceEvent {
    _detected: (),
}

impl XrInputSourceEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRInputSourceEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSourcesChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourcesChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourcesChangeEvent {
    _detected: (),
}

impl XrInputSourcesChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRInputSourcesChangeEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRReferenceSpaceEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpaceEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrReferenceSpaceEvent {
    _detected: (),
}

impl XrReferenceSpaceEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRReferenceSpaceEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRVisibilityMaskChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrVisibilityMaskChangeEvent {
    _detected: (),
}

impl XrVisibilityMaskChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "XRVisibilityMaskChangeEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContentVisibilityAutoStateChangeEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ContentVisibilityAutoStateChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ContentVisibilityAutoStateChangeEvent {
    _detected: (),
}

impl ContentVisibilityAutoStateChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "ContentVisibilityAutoStateChangeEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFunctionRule`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFunctionRule {
    _detected: (),
}

impl CssFunctionRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFunctionRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
