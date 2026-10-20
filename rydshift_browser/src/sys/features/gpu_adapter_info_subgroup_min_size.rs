// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GPUAdapterInfo.subgroupMinSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUAdapterInfo.subgroupMinSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuAdapterInfoSubgroupMinSize {
    _detected: (),
}

impl GpuAdapterInfoSubgroupMinSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUAdapterInfo.subgroupMinSize")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapterInfo.subgroupMaxSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUAdapterInfo.subgroupMaxSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuAdapterInfoSubgroupMaxSize {
    _detected: (),
}

impl GpuAdapterInfoSubgroupMaxSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUAdapterInfo.subgroupMaxSize")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapterInfo.isFallbackAdapter`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo.isFallbackAdapter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuAdapterInfoIsFallbackAdapter {
    _detected: (),
}

impl GpuAdapterInfoIsFallbackAdapter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUAdapterInfo.isFallbackAdapter")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPU`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPU`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Gpu {
    _detected: (),
}

impl Gpu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPU"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapter`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuAdapter {
    _detected: (),
}

impl GpuAdapter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUAdapter"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUDevice`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuDevice {
    _detected: (),
}

impl GpuDevice {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUDevice"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUDevice.adapterInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.adapterInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuDeviceAdapterInfo {
    _detected: (),
}

impl GpuDeviceAdapterInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "GPUDevice.adapterInfo"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUDevice.onuncapturederror`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.uncapturederror_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuDeviceOnuncapturederror {
    _detected: (),
}

impl GpuDeviceOnuncapturederror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUDevice.onuncapturederror")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUBuffer`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuBuffer {
    _detected: (),
}

impl GpuBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUBuffer"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUTexture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuTexture {
    _detected: (),
}

impl GpuTexture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUTexture"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUTexture.textureBindingViewDimension`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUTexture.textureBindingViewDimension`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuTextureTextureBindingViewDimension {
    _detected: (),
}

impl GpuTextureTextureBindingViewDimension {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUTexture.textureBindingViewDimension")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
