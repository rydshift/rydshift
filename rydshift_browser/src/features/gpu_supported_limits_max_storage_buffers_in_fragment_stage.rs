//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Global;

/// Proof that the scope has `GPUSupportedLimits.maxStorageBuffersInFragmentStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInFragmentStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSupportedLimitsMaxStorageBuffersInFragmentStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageBuffersInFragmentStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageBuffersInFragmentStage")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageTexturesInVertexStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInVertexStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSupportedLimitsMaxStorageTexturesInVertexStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageTexturesInVertexStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageTexturesInVertexStage")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageTexturesInFragmentStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInFragmentStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSupportedLimitsMaxStorageTexturesInFragmentStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageTexturesInFragmentStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageTexturesInFragmentStage")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedFeatures`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedFeatures`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSupportedFeatures {
    _detected: (),
}

impl GpuSupportedFeatures {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUSupportedFeatures"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WGSLLanguageFeatures`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WGSLLanguageFeatures`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WgslLanguageFeatures {
    _detected: (),
}

impl WgslLanguageFeatures {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WGSLLanguageFeatures"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapter.info`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter.info`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuAdapterInfo {
    _detected: (),
}

impl GpuAdapterInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "GPUAdapter.info"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapterInfo.subgroupMinSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUAdapterInfo.subgroupMinSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuAdapterInfoSubgroupMinSize {
    _detected: (),
}

impl GpuAdapterInfoSubgroupMinSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUAdapterInfo.subgroupMinSize")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapterInfo.subgroupMaxSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUAdapterInfo.subgroupMaxSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuAdapterInfoSubgroupMaxSize {
    _detected: (),
}

impl GpuAdapterInfoSubgroupMaxSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUAdapterInfo.subgroupMaxSize")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapterInfo.isFallbackAdapter`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo.isFallbackAdapter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuAdapterInfoIsFallbackAdapter {
    _detected: (),
}

impl GpuAdapterInfoIsFallbackAdapter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUAdapterInfo.isFallbackAdapter")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPU`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPU`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Gpu {
    _detected: (),
}

impl Gpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPU"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapter`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuAdapter {
    _detected: (),
}

impl GpuAdapter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUAdapter"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUDevice`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuDevice {
    _detected: (),
}

impl GpuDevice {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUDevice"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUDevice.adapterInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.adapterInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuDeviceAdapterInfo {
    _detected: (),
}

impl GpuDeviceAdapterInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "GPUDevice.adapterInfo"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUBuffer`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuBuffer {
    _detected: (),
}

impl GpuBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUBuffer"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUTexture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuTexture {
    _detected: (),
}

impl GpuTexture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUTexture"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUTexture.textureBindingViewDimension`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUTexture.textureBindingViewDimension`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuTextureTextureBindingViewDimension {
    _detected: (),
}

impl GpuTextureTextureBindingViewDimension {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUTexture.textureBindingViewDimension")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUTextureView`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTextureView`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuTextureView {
    _detected: (),
}

impl GpuTextureView {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUTextureView"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
