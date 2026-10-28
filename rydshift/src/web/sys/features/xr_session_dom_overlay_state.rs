// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRSession.domOverlayState`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.domOverlayState`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionDomOverlayState {
    _detected: (),
}

impl XrSessionDomOverlayState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.domOverlayState")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.requestHitTestSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestHitTestSource`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionRequestHitTestSource {
    _detected: (),
}

impl XrSessionRequestHitTestSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.requestHitTestSource")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.requestHitTestSourceForTransientInput`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestHitTestSourceForTransientInput`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionRequestHitTestSourceForTransientInput {
    _detected: (),
}

impl XrSessionRequestHitTestSourceForTransientInput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.requestHitTestSourceForTransientInput")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.requestLightProbe`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestLightProbe`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionRequestLightProbe {
    _detected: (),
}

impl XrSessionRequestLightProbe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.requestLightProbe")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.preferredReflectionFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.preferredReflectionFormat`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionPreferredReflectionFormat {
    _detected: (),
}

impl XrSessionPreferredReflectionFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.preferredReflectionFormat")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.initiateRoomCapture`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.initiateRoomCapture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionInitiateRoomCapture {
    _detected: (),
}

impl XrSessionInitiateRoomCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.initiateRoomCapture")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.maxRenderLayers`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.maxRenderLayers`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionMaxRenderLayers {
    _detected: (),
}

impl XrSessionMaxRenderLayers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.maxRenderLayers")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRenderState`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrRenderState {
    _detected: (),
}

impl XrRenderState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRRenderState"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRenderState.layers`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.layers`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrRenderStateLayers {
    _detected: (),
}

impl XrRenderStateLayers {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRRenderState.layers"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrame {
    _detected: (),
}

impl XrFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRFrame"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.createAnchor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.createAnchor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameCreateAnchor {
    _detected: (),
}

impl XrFrameCreateAnchor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRFrame.createAnchor"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRFrame.trackedAnchors`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.trackedAnchors`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrFrameTrackedAnchors {
    _detected: (),
}

impl XrFrameTrackedAnchors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRFrame.trackedAnchors"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
