// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GPUComputePipeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePipeline`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuComputePipeline {
    _detected: (),
}

impl GpuComputePipeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUComputePipeline"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderPipeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPipeline`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuRenderPipeline {
    _detected: (),
}

impl GpuRenderPipeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPURenderPipeline"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCommandBuffer`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuCommandBuffer {
    _detected: (),
}

impl GpuCommandBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUCommandBuffer"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCommandEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuCommandEncoder {
    _detected: (),
}

impl GpuCommandEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUCommandEncoder"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUComputePassEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuComputePassEncoder {
    _detected: (),
}

impl GpuComputePassEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPUComputePassEncoder"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUComputePassEncoder.setImmediates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setImmediates`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuComputePassEncoderSetImmediates {
    _detected: (),
}

impl GpuComputePassEncoderSetImmediates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPUComputePassEncoder.setImmediates")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderPassEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuRenderPassEncoder {
    _detected: (),
}

impl GpuRenderPassEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPURenderPassEncoder"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderPassEncoder.setImmediates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setImmediates`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuRenderPassEncoderSetImmediates {
    _detected: (),
}

impl GpuRenderPassEncoderSetImmediates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPURenderPassEncoder.setImmediates")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderBundle`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundle`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuRenderBundle {
    _detected: (),
}

impl GpuRenderBundle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPURenderBundle"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderBundleEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuRenderBundleEncoder {
    _detected: (),
}

impl GpuRenderBundleEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GPURenderBundleEncoder"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderBundleEncoder.setImmediates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setImmediates`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GpuRenderBundleEncoderSetImmediates {
    _detected: (),
}

impl GpuRenderBundleEncoderSetImmediates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GPURenderBundleEncoder.setImmediates")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
