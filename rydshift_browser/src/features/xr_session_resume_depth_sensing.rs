//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `XRSession.resumeDepthSensing`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.resumeDepthSensing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionResumeDepthSensing {
    _detected: (),
}

impl XrSessionResumeDepthSensing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.resumeDepthSensing")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.requestLightProbe`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestLightProbe`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionRequestLightProbe {
    _detected: (),
}

impl XrSessionRequestLightProbe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.requestLightProbe")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.preferredReflectionFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.preferredReflectionFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionPreferredReflectionFormat {
    _detected: (),
}

impl XrSessionPreferredReflectionFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.preferredReflectionFormat")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.initiateRoomCapture`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.initiateRoomCapture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionInitiateRoomCapture {
    _detected: (),
}

impl XrSessionInitiateRoomCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.initiateRoomCapture")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.environmentBlendMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.environmentBlendMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionEnvironmentBlendMode {
    _detected: (),
}

impl XrSessionEnvironmentBlendMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.environmentBlendMode")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.interactionMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.interactionMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionInteractionMode {
    _detected: (),
}

impl XrSessionInteractionMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.interactionMode"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.maxRenderLayers`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.maxRenderLayers`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionMaxRenderLayers {
    _detected: (),
}

impl XrSessionMaxRenderLayers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.maxRenderLayers"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRenderState`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrRenderState {
    _detected: (),
}

impl XrRenderState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRRenderState"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRenderState.layers`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.layers`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrRenderStateLayers {
    _detected: (),
}

impl XrRenderStateLayers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRRenderState.layers"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrame {
    _detected: (),
}

impl XrFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRFrame"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getHitTestResults`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getHitTestResults`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameGetHitTestResults {
    _detected: (),
}

impl XrFrameGetHitTestResults {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.getHitTestResults"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getHitTestResultsForTransientInput`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getHitTestResultsForTransientInput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameGetHitTestResultsForTransientInput {
    _detected: (),
}

impl XrFrameGetHitTestResultsForTransientInput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRFrame.getHitTestResultsForTransientInput")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameGetDepthInformation {
    _detected: (),
}

impl XrFrameGetDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRFrame.getDepthInformation")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.createAnchor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.createAnchor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameCreateAnchor {
    _detected: (),
}

impl XrFrameCreateAnchor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.createAnchor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.trackedAnchors`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.trackedAnchors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameTrackedAnchors {
    _detected: (),
}

impl XrFrameTrackedAnchors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.trackedAnchors"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.getLightEstimate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getLightEstimate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameGetLightEstimate {
    _detected: (),
}

impl XrFrameGetLightEstimate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.getLightEstimate"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.detectedPlanes`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.detectedPlanes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrFrameDetectedPlanes {
    _detected: (),
}

impl XrFrameDetectedPlanes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRFrame.detectedPlanes"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
