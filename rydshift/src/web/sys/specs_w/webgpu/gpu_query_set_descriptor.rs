// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GPUQuerySetDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuQuerySetDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: GpuQueryType,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "count"))]
    pub count: u32,
}

/// The enumeration `GPUErrorFilter`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuErrorFilter {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "validation"))]
    Validation,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "out-of-memory"))]
    OutOfMemory,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "internal"))]
    Internal,
}

/// The enumeration `GPUBufferMapState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuBufferMapState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unmapped"))]
    Unmapped,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "pending"))]
    Pending,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "mapped"))]
    Mapped,
}

/// The dictionary `GPUTextureViewDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuTextureViewDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<GpuTextureFormat>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dimension"))]
    pub dimension: Option<GpuTextureViewDimension>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usage"))]
    pub usage: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "aspect"))]
    pub aspect: Option<GpuTextureAspect>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "baseMipLevel"))]
    pub base_mip_level: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mipLevelCount"))]
    pub mip_level_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "baseArrayLayer"))]
    pub base_array_layer: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "arrayLayerCount"))]
    pub array_layer_count: Option<u32>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "swizzle"))]
    pub swizzle: Option<String>,
}

/// The enumeration `GPUTextureDimension`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureDimension {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "1d"))]
    Value1D,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "2d"))]
    Value2D,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "3d"))]
    Value3D,
}

/// The enumeration `GPUTextureViewDimension`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureViewDimension {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "1d"))]
    Value1D,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "2d"))]
    Value2D,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "2d-array"))]
    Value2DArray,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "cube"))]
    Cube,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "cube-array"))]
    CubeArray,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "3d"))]
    Value3D,
}

/// The enumeration `GPUCompilationMessageType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCompilationMessageType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "warning"))]
    Warning,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "info"))]
    Info,
}

/// The dictionary `GPUPipelineErrorInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuPipelineErrorInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "reason"))]
    pub reason: GpuPipelineErrorReason,
}

/// The enumeration `GPUPipelineErrorReason`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuPipelineErrorReason {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "validation"))]
    Validation,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "internal"))]
    Internal,
}

/// The dictionary `GPURenderPassDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorAttachments"))]
    pub color_attachments: Vec<Option<GpuRenderPassColorAttachment>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthStencilAttachment"))]
    pub depth_stencil_attachment: Option<GpuRenderPassDepthStencilAttachment>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "occlusionQuerySet"))]
    pub occlusion_query_set: Option<GpuQuerySet>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timestampWrites"))]
    pub timestamp_writes: Option<GpuRenderPassTimestampWrites>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "maxDrawCount"))]
    pub max_draw_count: Option<u64>,
}

/// The dictionary `GPUComputePassDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuComputePassDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timestampWrites"))]
    pub timestamp_writes: Option<GpuComputePassTimestampWrites>,
}

/// The dictionary `GPUTexelCopyBufferInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuTexelCopyBufferInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offset"))]
    pub offset: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytesPerRow"))]
    pub bytes_per_row: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rowsPerImage"))]
    pub rows_per_image: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buffer"))]
    pub buffer: GpuBuffer,
}

/// The dictionary `GPUTexelCopyTextureInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuTexelCopyTextureInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "texture"))]
    pub texture: GpuTexture,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mipLevel"))]
    pub mip_level: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "origin"))]
    pub origin: Option<GpuOrigin3D>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "aspect"))]
    pub aspect: Option<GpuTextureAspect>,
}

/// The dictionary `GPUExtent3DDict`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuExtent3DDict {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "width"))]
    pub width: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "height"))]
    pub height: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthOrArrayLayers"))]
    pub depth_or_array_layers: Option<u32>,
}

/// The dictionary `GPUCommandBufferDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuCommandBufferDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
}
