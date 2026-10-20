// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `EXT_frag_depth`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_frag_depth`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtFragDepth {
    _detected: (),
}

impl ExtFragDepth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EXT_frag_depth"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimits {
    _detected: (),
}

impl GpuSupportedLimits {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUSupportedLimits"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxImmediateSize`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxImmediateSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxImmediateSize {
    _detected: (),
}

impl GpuSupportedLimitsMaxImmediateSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxImmediateSize")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageBuffersInVertexStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInVertexStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageBuffersInVertexStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageBuffersInVertexStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageBuffersInVertexStage")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageBuffersInFragmentStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInFragmentStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageBuffersInFragmentStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageBuffersInFragmentStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageBuffersInFragmentStage")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageTexturesInVertexStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInVertexStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageTexturesInVertexStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageTexturesInVertexStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageTexturesInVertexStage")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedLimits.maxStorageTexturesInFragmentStage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInFragmentStage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedLimitsMaxStorageTexturesInFragmentStage {
    _detected: (),
}

impl GpuSupportedLimitsMaxStorageTexturesInFragmentStage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUSupportedLimits.maxStorageTexturesInFragmentStage")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSupportedFeatures`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedFeatures`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSupportedFeatures {
    _detected: (),
}

impl GpuSupportedFeatures {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUSupportedFeatures"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WGSLLanguageFeatures`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WGSLLanguageFeatures`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WgslLanguageFeatures {
    _detected: (),
}

impl WgslLanguageFeatures {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WGSLLanguageFeatures"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUAdapter.info`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter.info`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuAdapterInfo {
    _detected: (),
}

impl GpuAdapterInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "GPUAdapter.info"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
