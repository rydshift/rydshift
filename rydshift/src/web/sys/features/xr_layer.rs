// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrLayer {
    _detected: (),
}

impl XrLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlLayer {
    _detected: (),
}

impl XrWebGlLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRWebGLLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSessionEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSessionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionEvent {
    _detected: (),
}

impl XrSessionEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRSessionEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSourceEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourceEvent {
    _detected: (),
}

impl XrInputSourceEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRInputSourceEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSourcesChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourcesChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourcesChangeEvent {
    _detected: (),
}

impl XrInputSourcesChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "XRInputSourcesChangeEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRReferenceSpaceEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpaceEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrReferenceSpaceEvent {
    _detected: (),
}

impl XrReferenceSpaceEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRReferenceSpaceEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRVisibilityMaskChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRVisibilityMaskChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrVisibilityMaskChangeEvent {
    _detected: (),
}

impl XrVisibilityMaskChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "XRVisibilityMaskChangeEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrDepthInformation {
    _detected: (),
}

impl XrDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRDepthInformation"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRDepthInformation.projectionMatrix`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.projectionMatrix`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrDepthInformationProjectionMatrix {
    _detected: (),
}

impl XrDepthInformationProjectionMatrix {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRDepthInformation.projectionMatrix")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRDepthInformation.transform`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.transform`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrDepthInformationTransform {
    _detected: (),
}

impl XrDepthInformationTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRDepthInformation.transform")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCPUDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrcpuDepthInformation {
    _detected: (),
}

impl XrcpuDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRCPUDepthInformation"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLDepthInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlDepthInformation {
    _detected: (),
}

impl XrWebGlDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "XRWebGLDepthInformation")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
