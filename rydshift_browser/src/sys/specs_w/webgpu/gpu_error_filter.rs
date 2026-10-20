// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GPUErrorFilter`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuErrorFilter {
    #[cfg_attr(rydshift, rydshift::host(value = "validation"))]
    Validation,
    #[cfg_attr(rydshift, rydshift::host(value = "out-of-memory"))]
    OutOfMemory,
    #[cfg_attr(rydshift, rydshift::host(value = "internal"))]
    Internal,
}

/// The enumeration `GPUBufferMapState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuBufferMapState {
    #[cfg_attr(rydshift, rydshift::host(value = "unmapped"))]
    Unmapped,
    #[cfg_attr(rydshift, rydshift::host(value = "pending"))]
    Pending,
    #[cfg_attr(rydshift, rydshift::host(value = "mapped"))]
    Mapped,
}

/// The dictionary `GPUTextureViewDescriptor`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuTextureViewDescriptor {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: Option<GpuTextureFormat>,
    #[cfg_attr(rydshift, rydshift::host(member = "dimension"))]
    pub dimension: Option<GpuTextureViewDimension>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "usage"))]
    pub usage: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "aspect"))]
    pub aspect: Option<GpuTextureAspect>,
    #[cfg_attr(rydshift, rydshift::host(member = "baseMipLevel"))]
    pub base_mip_level: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "mipLevelCount"))]
    pub mip_level_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "baseArrayLayer"))]
    pub base_array_layer: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "arrayLayerCount"))]
    pub array_layer_count: Option<u32>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "swizzle"))]
    pub swizzle: Option<String>,
}

/// The enumeration `GPUTextureDimension`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureDimension {
    #[cfg_attr(rydshift, rydshift::host(value = "1d"))]
    Value1D,
    #[cfg_attr(rydshift, rydshift::host(value = "2d"))]
    Value2D,
    #[cfg_attr(rydshift, rydshift::host(value = "3d"))]
    Value3D,
}

/// The enumeration `GPUTextureViewDimension`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureViewDimension {
    #[cfg_attr(rydshift, rydshift::host(value = "1d"))]
    Value1D,
    #[cfg_attr(rydshift, rydshift::host(value = "2d"))]
    Value2D,
    #[cfg_attr(rydshift, rydshift::host(value = "2d-array"))]
    Value2DArray,
    #[cfg_attr(rydshift, rydshift::host(value = "cube"))]
    Cube,
    #[cfg_attr(rydshift, rydshift::host(value = "cube-array"))]
    CubeArray,
    #[cfg_attr(rydshift, rydshift::host(value = "3d"))]
    Value3D,
}

/// The enumeration `GPUCompilationMessageType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCompilationMessageType {
    #[cfg_attr(rydshift, rydshift::host(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift::host(value = "warning"))]
    Warning,
    #[cfg_attr(rydshift, rydshift::host(value = "info"))]
    Info,
}

/// The dictionary `GPUPipelineErrorInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuPipelineErrorInit {
    #[cfg_attr(rydshift, rydshift::host(member = "reason"))]
    pub reason: GpuPipelineErrorReason,
}

/// The enumeration `GPUPipelineErrorReason`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuPipelineErrorReason {
    #[cfg_attr(rydshift, rydshift::host(value = "validation"))]
    Validation,
    #[cfg_attr(rydshift, rydshift::host(value = "internal"))]
    Internal,
}

/// The dictionary `GPURenderPassDescriptor`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassDescriptor {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorAttachments"))]
    pub color_attachments: Vec<Option<GpuRenderPassColorAttachment>>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthStencilAttachment"))]
    pub depth_stencil_attachment: Option<GpuRenderPassDepthStencilAttachment>,
    #[cfg_attr(rydshift, rydshift::host(member = "occlusionQuerySet"))]
    pub occlusion_query_set: Option<GpuQuerySet>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "timestampWrites"))]
    pub timestamp_writes: Option<GpuRenderPassTimestampWrites>,
    #[cfg_attr(rydshift, rydshift::host(member = "maxDrawCount"))]
    pub max_draw_count: Option<u64>,
}

/// The dictionary `GPUComputePassDescriptor`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuComputePassDescriptor {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: Option<String>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "timestampWrites"))]
    pub timestamp_writes: Option<GpuComputePassTimestampWrites>,
}

/// The dictionary `GPUTexelCopyBufferInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuTexelCopyBufferInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "offset"))]
    pub offset: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "bytesPerRow"))]
    pub bytes_per_row: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "rowsPerImage"))]
    pub rows_per_image: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "buffer"))]
    pub buffer: GpuBuffer,
}

/// The dictionary `GPUTexelCopyTextureInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuTexelCopyTextureInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "texture"))]
    pub texture: GpuTexture,
    #[cfg_attr(rydshift, rydshift::host(member = "mipLevel"))]
    pub mip_level: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "origin"))]
    pub origin: Option<GpuOrigin3D>,
    #[cfg_attr(rydshift, rydshift::host(member = "aspect"))]
    pub aspect: Option<GpuTextureAspect>,
}

/// The dictionary `GPUExtent3DDict`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuExtent3DDict {
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthOrArrayLayers"))]
    pub depth_or_array_layers: Option<u32>,
}

/// The dictionary `GPUCommandBufferDescriptor`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuCommandBufferDescriptor {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: Option<String>,
}

/// The dictionary `GPUColorDict`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuColorDict {
    #[cfg_attr(rydshift, rydshift::host(member = "r"))]
    pub r: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "g"))]
    pub g: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "b"))]
    pub b: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "a"))]
    pub a: f64,
}
