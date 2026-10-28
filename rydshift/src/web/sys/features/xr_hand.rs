// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRHand`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHand`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrHand {
    _detected: (),
}

impl XrHand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRHand"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRJointSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrJointSpace {
    _detected: (),
}

impl XrJointSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRJointSpace"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRJointPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointPose`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrJointPose {
    _detected: (),
}

impl XrJointPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRJointPose"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRHitTestSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestSource`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrHitTestSource {
    _detected: (),
}

impl XrHitTestSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRHitTestSource"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRTransientInputHitTestSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestSource`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrTransientInputHitTestSource {
    _detected: (),
}

impl XrTransientInputHitTestSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "XRTransientInputHitTestSource")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRHitTestResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrHitTestResult {
    _detected: (),
}

impl XrHitTestResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRHitTestResult"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRHitTestResult.createAnchor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult.createAnchor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrHitTestResultCreateAnchor {
    _detected: (),
}

impl XrHitTestResultCreateAnchor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRHitTestResult.createAnchor")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRTransientInputHitTestResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrTransientInputHitTestResult {
    _detected: (),
}

impl XrTransientInputHitTestResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "XRTransientInputHitTestResult")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrRay {
    _detected: (),
}

impl XrRay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRRay"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLightProbe`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrLightProbe {
    _detected: (),
}

impl XrLightProbe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRLightProbe"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLightEstimate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrLightEstimate {
    _detected: (),
}

impl XrLightEstimate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRLightEstimate"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRPlane`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrPlane {
    _detected: (),
}

impl XrPlane {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRPlane"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
