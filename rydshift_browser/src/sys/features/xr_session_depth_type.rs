// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRSession.depthType`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionDepthType {
    _detected: (),
}

impl XrSessionDepthType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.depthType"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthActive`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionDepthActive {
    _detected: (),
}

impl XrSessionDepthActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.depthActive"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.pauseDepthSensing`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.pauseDepthSensing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionPauseDepthSensing {
    _detected: (),
}

impl XrSessionPauseDepthSensing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.pauseDepthSensing")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.resumeDepthSensing`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.resumeDepthSensing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionResumeDepthSensing {
    _detected: (),
}

impl XrSessionResumeDepthSensing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.resumeDepthSensing")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.requestLightProbe`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestLightProbe`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionRequestLightProbe {
    _detected: (),
}

impl XrSessionRequestLightProbe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.requestLightProbe")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.preferredReflectionFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.preferredReflectionFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionPreferredReflectionFormat {
    _detected: (),
}

impl XrSessionPreferredReflectionFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.preferredReflectionFormat")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.initiateRoomCapture`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.initiateRoomCapture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionInitiateRoomCapture {
    _detected: (),
}

impl XrSessionInitiateRoomCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.initiateRoomCapture")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.environmentBlendMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.environmentBlendMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionEnvironmentBlendMode {
    _detected: (),
}

impl XrSessionEnvironmentBlendMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.environmentBlendMode")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.interactionMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.interactionMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionInteractionMode {
    _detected: (),
}

impl XrSessionInteractionMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.interactionMode"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.maxRenderLayers`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.maxRenderLayers`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionMaxRenderLayers {
    _detected: (),
}

impl XrSessionMaxRenderLayers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.maxRenderLayers"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRenderState`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrRenderState {
    _detected: (),
}

impl XrRenderState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRRenderState"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRenderState.layers`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.layers`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrRenderStateLayers {
    _detected: (),
}

impl XrRenderStateLayers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRRenderState.layers"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
