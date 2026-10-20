// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GPUPrimitiveState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuPrimitiveState {
    #[cfg_attr(rydshift, rydshift::host(member = "topology"))]
    pub topology: Option<GpuPrimitiveTopology>,
    #[cfg_attr(rydshift, rydshift::host(member = "stripIndexFormat"))]
    pub strip_index_format: Option<GpuIndexFormat>,
    #[cfg_attr(rydshift, rydshift::host(member = "frontFace"))]
    pub front_face: Option<GpuFrontFace>,
    #[cfg_attr(rydshift, rydshift::host(member = "cullMode"))]
    pub cull_mode: Option<GpuCullMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "unclippedDepth"))]
    pub unclipped_depth: Option<bool>,
}

/// The dictionary `GPUDepthStencilState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuDepthStencilState {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift::host(member = "depthWriteEnabled"))]
    pub depth_write_enabled: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthCompare"))]
    pub depth_compare: Option<GpuCompareFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilFront"))]
    pub stencil_front: Option<GpuStencilFaceState>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilBack"))]
    pub stencil_back: Option<GpuStencilFaceState>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilReadMask"))]
    pub stencil_read_mask: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilWriteMask"))]
    pub stencil_write_mask: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthBias"))]
    pub depth_bias: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthBiasSlopeScale"))]
    pub depth_bias_slope_scale: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthBiasClamp"))]
    pub depth_bias_clamp: Option<f32>,
}

/// The dictionary `GPUMultisampleState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuMultisampleState {
    #[cfg_attr(rydshift, rydshift::host(member = "count"))]
    pub count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "mask"))]
    pub mask: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "alphaToCoverageEnabled"))]
    pub alpha_to_coverage_enabled: Option<bool>,
}

/// The dictionary `GPUFragmentState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuFragmentState {
    #[cfg_attr(rydshift, rydshift::host(member = "module"))]
    pub module: GpuShaderModule,
    #[cfg_attr(rydshift, rydshift::host(member = "entryPoint"))]
    pub entry_point: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "constants"))]
    pub constants: Option<Vec<(String, f64)>>,
    #[cfg_attr(rydshift, rydshift::host(member = "targets"))]
    pub targets: Vec<Option<GpuColorTargetState>>,
}

/// The enumeration `GPUTextureAspect`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureAspect {
    #[cfg_attr(rydshift, rydshift::host(value = "all"))]
    All,
    #[cfg_attr(rydshift, rydshift::host(value = "stencil-only"))]
    StencilOnly,
    #[cfg_attr(rydshift, rydshift::host(value = "depth-only"))]
    DepthOnly,
}

/// The dictionary `GPURenderPassColorAttachment`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassColorAttachment {
    #[cfg_attr(rydshift, rydshift::host(member = "view"))]
    pub view: GpuTextureOrGpuTextureView,
    #[cfg_attr(rydshift, rydshift::host(member = "depthSlice"))]
    pub depth_slice: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "resolveTarget"))]
    pub resolve_target: Option<GpuTextureOrGpuTextureView>,
    #[cfg_attr(rydshift, rydshift::host(member = "clearValue"))]
    pub clear_value: Option<GpuColor>,
    #[cfg_attr(rydshift, rydshift::host(member = "loadOp"))]
    pub load_op: GpuLoadOp,
    #[cfg_attr(rydshift, rydshift::host(member = "storeOp"))]
    pub store_op: GpuStoreOp,
}

/// The dictionary `GPURenderPassDepthStencilAttachment`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassDepthStencilAttachment {
    #[cfg_attr(rydshift, rydshift::host(member = "view"))]
    pub view: GpuTextureOrGpuTextureView,
    #[cfg_attr(rydshift, rydshift::host(member = "depthClearValue"))]
    pub depth_clear_value: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthLoadOp"))]
    pub depth_load_op: Option<GpuLoadOp>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthStoreOp"))]
    pub depth_store_op: Option<GpuStoreOp>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthReadOnly"))]
    pub depth_read_only: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilClearValue"))]
    pub stencil_clear_value: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilLoadOp"))]
    pub stencil_load_op: Option<GpuLoadOp>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilStoreOp"))]
    pub stencil_store_op: Option<GpuStoreOp>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencilReadOnly"))]
    pub stencil_read_only: Option<bool>,
}

/// The dictionary `GPURenderPassTimestampWrites`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassTimestampWrites {
    #[cfg_attr(rydshift, rydshift::host(member = "querySet"))]
    pub query_set: GpuQuerySet,
    #[cfg_attr(rydshift, rydshift::host(member = "beginningOfPassWriteIndex"))]
    pub beginning_of_pass_write_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "endOfPassWriteIndex"))]
    pub end_of_pass_write_index: Option<u32>,
}

/// The dictionary `GPUComputePassTimestampWrites`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuComputePassTimestampWrites {
    #[cfg_attr(rydshift, rydshift::host(member = "querySet"))]
    pub query_set: GpuQuerySet,
    #[cfg_attr(rydshift, rydshift::host(member = "beginningOfPassWriteIndex"))]
    pub beginning_of_pass_write_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "endOfPassWriteIndex"))]
    pub end_of_pass_write_index: Option<u32>,
}

/// The dictionary `GPUOrigin3DDict`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuOrigin3DDict {
    #[cfg_attr(rydshift, rydshift::host(member = "x"))]
    pub x: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "y"))]
    pub y: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "z"))]
    pub z: Option<u32>,
}

/// The dictionary `GPUOrigin2DDict`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuOrigin2DDict {
    #[cfg_attr(rydshift, rydshift::host(member = "x"))]
    pub x: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "y"))]
    pub y: Option<u32>,
}

/// The dictionary `GPUBufferBindingLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuBufferBindingLayout {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<GpuBufferBindingType>,
    #[cfg_attr(rydshift, rydshift::host(member = "hasDynamicOffset"))]
    pub has_dynamic_offset: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "minBindingSize"))]
    pub min_binding_size: Option<u64>,
}

/// The dictionary `GPUSamplerBindingLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuSamplerBindingLayout {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<GpuSamplerBindingType>,
}

/// The dictionary `GPUTextureBindingLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuTextureBindingLayout {
    #[cfg_attr(rydshift, rydshift::host(member = "sampleType"))]
    pub sample_type: Option<GpuTextureSampleType>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewDimension"))]
    pub view_dimension: Option<GpuTextureViewDimension>,
    #[cfg_attr(rydshift, rydshift::host(member = "multisampled"))]
    pub multisampled: Option<bool>,
}
