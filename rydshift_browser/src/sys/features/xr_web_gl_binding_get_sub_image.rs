// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRWebGLBinding.getSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingGetSubImage {
    _detected: (),
}

impl XrWebGlBindingGetSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRWebGLBinding.getSubImage"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getViewSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getViewSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingGetViewSubImage {
    _detected: (),
}

impl XrWebGlBindingGetViewSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getViewSubImage")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getCameraImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getCameraImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingGetCameraImage {
    _detected: (),
}

impl XrWebGlBindingGetCameraImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getCameraImage")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingGetDepthInformation {
    _detected: (),
}

impl XrWebGlBindingGetDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getDepthInformation")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getReflectionCubeMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getReflectionCubeMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrWebGlBindingGetReflectionCubeMap {
    _detected: (),
}

impl XrWebGlBindingGetReflectionCubeMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getReflectionCubeMap")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLayerEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayerEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrLayerEvent {
    _detected: (),
}

impl XrLayerEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRLayerEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUaData {
    _detected: (),
}

impl NavigatorUaData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigatorUAData"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData.platform`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.platform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUaDataPlatform {
    _detected: (),
}

impl NavigatorUaDataPlatform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigatorUAData.platform"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData.toJSON`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorUaDataToJson {
    _detected: (),
}

impl NavigatorUaDataToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigatorUAData.toJSON"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SnapEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SnapEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SnapEvent {
    _detected: (),
}

impl SnapEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SnapEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GeolocationPosition.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationPosition.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GeolocationPositionToJson {
    _detected: (),
}

impl GeolocationPositionToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "GeolocationPosition.toJSON"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
