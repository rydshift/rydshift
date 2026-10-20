//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Global;

/// Proof that the scope has `GPUExternalTexture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUExternalTexture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuExternalTexture {
    _detected: (),
}

impl GpuExternalTexture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUExternalTexture"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUSampler`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSampler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuSampler {
    _detected: (),
}

impl GpuSampler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUSampler"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUBindGroupLayout`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroupLayout`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuBindGroupLayout {
    _detected: (),
}

impl GpuBindGroupLayout {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUBindGroupLayout"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUBindGroup`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroup`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuBindGroup {
    _detected: (),
}

impl GpuBindGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUBindGroup"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUPipelineLayout`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineLayout`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuPipelineLayout {
    _detected: (),
}

impl GpuPipelineLayout {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUPipelineLayout"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUShaderModule`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUShaderModule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuShaderModule {
    _detected: (),
}

impl GpuShaderModule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUShaderModule"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCompilationMessage`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuCompilationMessage {
    _detected: (),
}

impl GpuCompilationMessage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUCompilationMessage"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCompilationInfo`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuCompilationInfo {
    _detected: (),
}

impl GpuCompilationInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUCompilationInfo"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUPipelineError`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineError`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuPipelineError {
    _detected: (),
}

impl GpuPipelineError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUPipelineError"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUComputePipeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePipeline`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuComputePipeline {
    _detected: (),
}

impl GpuComputePipeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUComputePipeline"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderPipeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPipeline`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuRenderPipeline {
    _detected: (),
}

impl GpuRenderPipeline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPURenderPipeline"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCommandBuffer`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandBuffer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuCommandBuffer {
    _detected: (),
}

impl GpuCommandBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUCommandBuffer"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUCommandEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuCommandEncoder {
    _detected: (),
}

impl GpuCommandEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUCommandEncoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUComputePassEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuComputePassEncoder {
    _detected: (),
}

impl GpuComputePassEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPUComputePassEncoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPUComputePassEncoder.setImmediates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setImmediates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuComputePassEncoderSetImmediates {
    _detected: (),
}

impl GpuComputePassEncoderSetImmediates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPUComputePassEncoder.setImmediates")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderPassEncoder`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuRenderPassEncoder {
    _detected: (),
}

impl GpuRenderPassEncoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GPURenderPassEncoder"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GPURenderPassEncoder.setImmediates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setImmediates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GpuRenderPassEncoderSetImmediates {
    _detected: (),
}

impl GpuRenderPassEncoderSetImmediates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GPURenderPassEncoder.setImmediates")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
