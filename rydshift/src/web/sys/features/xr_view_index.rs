// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRView.index`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.index`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrViewIndex {
    _detected: (),
}

impl XrViewIndex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRView.index"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.recommendedViewportScale`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.recommendedViewportScale`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrViewRecommendedViewportScale {
    _detected: (),
}

impl XrViewRecommendedViewportScale {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRView.recommendedViewportScale")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.requestViewportScale`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.requestViewportScale`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrViewRequestViewportScale {
    _detected: (),
}

impl XrViewRequestViewportScale {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRView.requestViewportScale")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.camera`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.camera`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrViewCamera {
    _detected: (),
}

impl XrViewCamera {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRView.camera"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.isFirstPersonObserver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.isFirstPersonObserver`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrViewIsFirstPersonObserver {
    _detected: (),
}

impl XrViewIsFirstPersonObserver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRView.isFirstPersonObserver")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRViewport`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewport`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrViewport {
    _detected: (),
}

impl XrViewport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRViewport"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRigidTransform`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrRigidTransform {
    _detected: (),
}

impl XrRigidTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRRigidTransform"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPose`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrPose {
    _detected: (),
}

impl XrPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRPose"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRViewerPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewerPose`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrViewerPose {
    _detected: (),
}

impl XrViewerPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRViewerPose"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSource {
    _detected: (),
}

impl XrInputSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRInputSource"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSource.hand`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.hand`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourceHand {
    _detected: (),
}

impl XrInputSourceHand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRInputSource.hand"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSourceArray`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceArray`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrInputSourceArray {
    _detected: (),
}

impl XrInputSourceArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRInputSourceArray"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
