// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRPlaneSet`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlaneSet`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrPlaneSet {
    _detected: (),
}

impl XrPlaneSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRPlaneSet"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCompositionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrCompositionLayer {
    _detected: (),
}

impl XrCompositionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRCompositionLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRProjectionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrProjectionLayer {
    _detected: (),
}

impl XrProjectionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRProjectionLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRQuadLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrQuadLayer {
    _detected: (),
}

impl XrQuadLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRQuadLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCylinderLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrCylinderLayer {
    _detected: (),
}

impl XrCylinderLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRCylinderLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XREquirectLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrEquirectLayer {
    _detected: (),
}

impl XrEquirectLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XREquirectLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCubeLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrCubeLayer {
    _detected: (),
}

impl XrCubeLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRCubeLayer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSubImage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSubImage {
    _detected: (),
}

impl XrSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRSubImage"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlSubImage {
    _detected: (),
}

impl XrWebGlSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRWebGLSubImage"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBinding {
    _detected: (),
}

impl XrWebGlBinding {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRWebGLBinding"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.nativeProjectionScaleFactor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.nativeProjectionScaleFactor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingNativeProjectionScaleFactor {
    _detected: (),
}

impl XrWebGlBindingNativeProjectionScaleFactor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRWebGLBinding.nativeProjectionScaleFactor")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.usesDepthValues`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.usesDepthValues`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingUsesDepthValues {
    _detected: (),
}

impl XrWebGlBindingUsesDepthValues {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "XRWebGLBinding.usesDepthValues")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
