// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GPUTexture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuTexture {
    _detected: (),
}

impl GpuTexture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUTexture"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUTexture.textureBindingViewDimension`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUTexture.textureBindingViewDimension`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuTextureTextureBindingViewDimension {
    _detected: (),
}

impl GpuTextureTextureBindingViewDimension {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUTexture.textureBindingViewDimension")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUTextureView`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTextureView`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuTextureView {
    _detected: (),
}

impl GpuTextureView {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUTextureView"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUExternalTexture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUExternalTexture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuExternalTexture {
    _detected: (),
}

impl GpuExternalTexture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUExternalTexture"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSampler`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSampler`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuSampler {
    _detected: (),
}

impl GpuSampler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUSampler"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUBindGroupLayout`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroupLayout`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuBindGroupLayout {
    _detected: (),
}

impl GpuBindGroupLayout {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUBindGroupLayout"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUBindGroup`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroup`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuBindGroup {
    _detected: (),
}

impl GpuBindGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUBindGroup"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUPipelineLayout`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineLayout`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuPipelineLayout {
    _detected: (),
}

impl GpuPipelineLayout {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUPipelineLayout"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUShaderModule`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUShaderModule`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuShaderModule {
    _detected: (),
}

impl GpuShaderModule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUShaderModule"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCompilationMessage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuCompilationMessage {
    _detected: (),
}

impl GpuCompilationMessage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUCompilationMessage"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCompilationInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuCompilationInfo {
    _detected: (),
}

impl GpuCompilationInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUCompilationInfo"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUPipelineError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuPipelineError {
    _detected: (),
}

impl GpuPipelineError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUPipelineError"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
