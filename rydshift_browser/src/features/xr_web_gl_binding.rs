//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window};

/// Proof that the scope has `XRWebGLBinding`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBinding {
    _detected: (),
}

impl XrWebGlBinding {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRWebGLBinding"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.nativeProjectionScaleFactor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.nativeProjectionScaleFactor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingNativeProjectionScaleFactor {
    _detected: (),
}

impl XrWebGlBindingNativeProjectionScaleFactor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.nativeProjectionScaleFactor")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.usesDepthValues`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.usesDepthValues`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingUsesDepthValues {
    _detected: (),
}

impl XrWebGlBindingUsesDepthValues {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.usesDepthValues")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createProjectionLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createProjectionLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingCreateProjectionLayer {
    _detected: (),
}

impl XrWebGlBindingCreateProjectionLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createProjectionLayer")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createQuadLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createQuadLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingCreateQuadLayer {
    _detected: (),
}

impl XrWebGlBindingCreateQuadLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createQuadLayer")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createCylinderLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCylinderLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingCreateCylinderLayer {
    _detected: (),
}

impl XrWebGlBindingCreateCylinderLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createCylinderLayer")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createEquirectLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createEquirectLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingCreateEquirectLayer {
    _detected: (),
}

impl XrWebGlBindingCreateEquirectLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createEquirectLayer")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.createCubeLayer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCubeLayer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingCreateCubeLayer {
    _detected: (),
}

impl XrWebGlBindingCreateCubeLayer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.createCubeLayer")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingGetSubImage {
    _detected: (),
}

impl XrWebGlBindingGetSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRWebGLBinding.getSubImage"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getViewSubImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getViewSubImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingGetViewSubImage {
    _detected: (),
}

impl XrWebGlBindingGetViewSubImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getViewSubImage")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getCameraImage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getCameraImage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingGetCameraImage {
    _detected: (),
}

impl XrWebGlBindingGetCameraImage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getCameraImage")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingGetDepthInformation {
    _detected: (),
}

impl XrWebGlBindingGetDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getDepthInformation")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRWebGLBinding.getReflectionCubeMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getReflectionCubeMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrWebGlBindingGetReflectionCubeMap {
    _detected: (),
}

impl XrWebGlBindingGetReflectionCubeMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRWebGLBinding.getReflectionCubeMap")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLayerEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayerEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrLayerEvent {
    _detected: (),
}

impl XrLayerEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRLayerEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorUaData {
    _detected: (),
}

impl NavigatorUaData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigatorUAData"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData.platform`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.platform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorUaDataPlatform {
    _detected: (),
}

impl NavigatorUaDataPlatform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigatorUAData.platform"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorUAData.toJSON`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorUAData.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigatorUaDataToJson {
    _detected: (),
}

impl NavigatorUaDataToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigatorUAData.toJSON"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
