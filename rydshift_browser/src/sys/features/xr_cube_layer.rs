// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRCubeLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrCubeLayer {
    _detected: (),
}

impl XrCubeLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCubeLayer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSubImage {
    _detected: (),
}

impl XrSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRSubImage"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlSubImage {
    _detected: (),
}

impl XrWebGlSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRWebGLSubImage"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBinding {
    _detected: (),
}

impl XrWebGlBinding {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRWebGLBinding"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.nativeProjectionScaleFactor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.nativeProjectionScaleFactor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingNativeProjectionScaleFactor {
    _detected: (),
}

impl XrWebGlBindingNativeProjectionScaleFactor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.nativeProjectionScaleFactor")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.usesDepthValues`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.usesDepthValues`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingUsesDepthValues {
    _detected: (),
}

impl XrWebGlBindingUsesDepthValues {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.usesDepthValues")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createProjectionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createProjectionLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingCreateProjectionLayer {
    _detected: (),
}

impl XrWebGlBindingCreateProjectionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createProjectionLayer")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createQuadLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createQuadLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingCreateQuadLayer {
    _detected: (),
}

impl XrWebGlBindingCreateQuadLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createQuadLayer")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createCylinderLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCylinderLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingCreateCylinderLayer {
    _detected: (),
}

impl XrWebGlBindingCreateCylinderLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createCylinderLayer")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createEquirectLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createEquirectLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingCreateEquirectLayer {
    _detected: (),
}

impl XrWebGlBindingCreateEquirectLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createEquirectLayer")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createCubeLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCubeLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingCreateCubeLayer {
    _detected: (),
}

impl XrWebGlBindingCreateCubeLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createCubeLayer")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
