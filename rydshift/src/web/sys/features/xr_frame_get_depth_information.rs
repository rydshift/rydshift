// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRFrame.getDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getDepthInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameGetDepthInformation {
    _detected: (),
}

impl XrFrameGetDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRFrame.getDepthInformation")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getJointPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getJointPose`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameGetJointPose {
    _detected: (),
}

impl XrFrameGetJointPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRFrame.getJointPose"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.fillJointRadii`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.fillJointRadii`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameFillJointRadii {
    _detected: (),
}

impl XrFrameFillJointRadii {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRFrame.fillJointRadii"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.fillPoses`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.fillPoses`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameFillPoses {
    _detected: (),
}

impl XrFrameFillPoses {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRFrame.fillPoses"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getHitTestResults`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getHitTestResults`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameGetHitTestResults {
    _detected: (),
}

impl XrFrameGetHitTestResults {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRFrame.getHitTestResults")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getHitTestResultsForTransientInput`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getHitTestResultsForTransientInput`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameGetHitTestResultsForTransientInput {
    _detected: (),
}

impl XrFrameGetHitTestResultsForTransientInput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRFrame.getHitTestResultsForTransientInput")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getLightEstimate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getLightEstimate`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameGetLightEstimate {
    _detected: (),
}

impl XrFrameGetLightEstimate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRFrame.getLightEstimate")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.detectedPlanes`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.detectedPlanes`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameDetectedPlanes {
    _detected: (),
}

impl XrFrameDetectedPlanes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRFrame.detectedPlanes"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSpace {
    _detected: (),
}

impl XrSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRSpace"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRReferenceSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrReferenceSpace {
    _detected: (),
}

impl XrReferenceSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRReferenceSpace"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRBoundedReferenceSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRBoundedReferenceSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrBoundedReferenceSpace {
    _detected: (),
}

impl XrBoundedReferenceSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "XRBoundedReferenceSpace")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrView {
    _detected: (),
}

impl XrView {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRView"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
