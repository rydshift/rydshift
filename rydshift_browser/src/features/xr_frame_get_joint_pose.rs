//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `XRFrame.getJointPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getJointPose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameGetJointPose {
    _detected: (),
}

impl XrFrameGetJointPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.getJointPose"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.fillJointRadii`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.fillJointRadii`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameFillJointRadii {
    _detected: (),
}

impl XrFrameFillJointRadii {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.fillJointRadii"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.fillPoses`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.fillPoses`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameFillPoses {
    _detected: (),
}

impl XrFrameFillPoses {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.fillPoses"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSpace {
    _detected: (),
}

impl XrSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRSpace"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRReferenceSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrReferenceSpace {
    _detected: (),
}

impl XrReferenceSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRReferenceSpace"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRBoundedReferenceSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRBoundedReferenceSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrBoundedReferenceSpace {
    _detected: (),
}

impl XrBoundedReferenceSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRBoundedReferenceSpace"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrView {
    _detected: (),
}

impl XrView {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRView"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.index`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.index`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrViewIndex {
    _detected: (),
}

impl XrViewIndex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRView.index"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.recommendedViewportScale`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.recommendedViewportScale`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrViewRecommendedViewportScale {
    _detected: (),
}

impl XrViewRecommendedViewportScale {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRView.recommendedViewportScale")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.requestViewportScale`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.requestViewportScale`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrViewRequestViewportScale {
    _detected: (),
}

impl XrViewRequestViewportScale {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRView.requestViewportScale")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.camera`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.camera`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrViewCamera {
    _detected: (),
}

impl XrViewCamera {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRView.camera"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRView.isFirstPersonObserver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.isFirstPersonObserver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrViewIsFirstPersonObserver {
    _detected: (),
}

impl XrViewIsFirstPersonObserver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRView.isFirstPersonObserver")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRViewport`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrViewport {
    _detected: (),
}

impl XrViewport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRViewport"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRigidTransform`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrRigidTransform {
    _detected: (),
}

impl XrRigidTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRRigidTransform"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrPose {
    _detected: (),
}

impl XrPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRPose"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRViewerPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewerPose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrViewerPose {
    _detected: (),
}

impl XrViewerPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRViewerPose"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRInputSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrInputSource {
    _detected: (),
}

impl XrInputSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRInputSource"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
