// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRSession.enabledFeatures`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.enabledFeatures`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionEnabledFeatures {
    _detected: (),
}

impl XrSessionEnabledFeatures {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.enabledFeatures")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.onsqueeze`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeeze_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionOnsqueeze {
    _detected: (),
}

impl XrSessionOnsqueeze {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRSession.onsqueeze"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.onsqueezestart`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeezestart_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionOnsqueezestart {
    _detected: (),
}

impl XrSessionOnsqueezestart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.onsqueezestart")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.onsqueezeend`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeezeend_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionOnsqueezeend {
    _detected: (),
}

impl XrSessionOnsqueezeend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRSession.onsqueezeend"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.environmentBlendMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.environmentBlendMode`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionEnvironmentBlendMode {
    _detected: (),
}

impl XrSessionEnvironmentBlendMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.environmentBlendMode")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.interactionMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.interactionMode`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionInteractionMode {
    _detected: (),
}

impl XrSessionInteractionMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.interactionMode")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthUsage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthUsage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionDepthUsage {
    _detected: (),
}

impl XrSessionDepthUsage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRSession.depthUsage"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthDataFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthDataFormat`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionDepthDataFormat {
    _detected: (),
}

impl XrSessionDepthDataFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.depthDataFormat")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthType`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthType`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionDepthType {
    _detected: (),
}

impl XrSessionDepthType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRSession.depthType"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthActive`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthActive`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionDepthActive {
    _detected: (),
}

impl XrSessionDepthActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "XRSession.depthActive"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.pauseDepthSensing`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.pauseDepthSensing`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionPauseDepthSensing {
    _detected: (),
}

impl XrSessionPauseDepthSensing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.pauseDepthSensing")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.resumeDepthSensing`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.resumeDepthSensing`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSessionResumeDepthSensing {
    _detected: (),
}

impl XrSessionResumeDepthSensing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRSession.resumeDepthSensing")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
