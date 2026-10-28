// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GPUPrimitiveState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuPrimitiveState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "topology"))]
    pub topology: Option<GpuPrimitiveTopology>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stripIndexFormat"))]
    pub strip_index_format: Option<GpuIndexFormat>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frontFace"))]
    pub front_face: Option<GpuFrontFace>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cullMode"))]
    pub cull_mode: Option<GpuCullMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unclippedDepth"))]
    pub unclipped_depth: Option<bool>,
}

/// The dictionary `GPUDepthStencilState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuDepthStencilState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthWriteEnabled"))]
    pub depth_write_enabled: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthCompare"))]
    pub depth_compare: Option<GpuCompareFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilFront"))]
    pub stencil_front: Option<GpuStencilFaceState>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilBack"))]
    pub stencil_back: Option<GpuStencilFaceState>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilReadMask"))]
    pub stencil_read_mask: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilWriteMask"))]
    pub stencil_write_mask: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthBias"))]
    pub depth_bias: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthBiasSlopeScale"))]
    pub depth_bias_slope_scale: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthBiasClamp"))]
    pub depth_bias_clamp: Option<f32>,
}

/// The dictionary `GPUMultisampleState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuMultisampleState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "count"))]
    pub count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mask"))]
    pub mask: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alphaToCoverageEnabled"))]
    pub alpha_to_coverage_enabled: Option<bool>,
}

/// The dictionary `GPUFragmentState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuFragmentState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "module"))]
    pub module: GpuShaderModule,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "entryPoint"))]
    pub entry_point: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "constants"))]
    pub constants: Option<Vec<(String, f64)>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "targets"))]
    pub targets: Vec<Option<GpuColorTargetState>>,
}

/// The enumeration `GPUTextureAspect`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureAspect {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "all"))]
    All,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stencil-only"))]
    StencilOnly,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth-only"))]
    DepthOnly,
}

/// The dictionary `GPURenderPassColorAttachment`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassColorAttachment {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "view"))]
    pub view: GpuTextureOrGpuTextureView,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthSlice"))]
    pub depth_slice: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resolveTarget"))]
    pub resolve_target: Option<GpuTextureOrGpuTextureView>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clearValue"))]
    pub clear_value: Option<GpuColor>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "loadOp"))]
    pub load_op: GpuLoadOp,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "storeOp"))]
    pub store_op: GpuStoreOp,
}

/// The dictionary `GPURenderPassDepthStencilAttachment`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassDepthStencilAttachment {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "view"))]
    pub view: GpuTextureOrGpuTextureView,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthClearValue"))]
    pub depth_clear_value: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthLoadOp"))]
    pub depth_load_op: Option<GpuLoadOp>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthStoreOp"))]
    pub depth_store_op: Option<GpuStoreOp>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthReadOnly"))]
    pub depth_read_only: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilClearValue"))]
    pub stencil_clear_value: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilLoadOp"))]
    pub stencil_load_op: Option<GpuLoadOp>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilStoreOp"))]
    pub stencil_store_op: Option<GpuStoreOp>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencilReadOnly"))]
    pub stencil_read_only: Option<bool>,
}

/// The dictionary `GPURenderPassTimestampWrites`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPassTimestampWrites {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "querySet"))]
    pub query_set: GpuQuerySet,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "beginningOfPassWriteIndex"))]
    pub beginning_of_pass_write_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endOfPassWriteIndex"))]
    pub end_of_pass_write_index: Option<u32>,
}

/// The dictionary `GPUComputePassTimestampWrites`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuComputePassTimestampWrites {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "querySet"))]
    pub query_set: GpuQuerySet,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "beginningOfPassWriteIndex"))]
    pub beginning_of_pass_write_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endOfPassWriteIndex"))]
    pub end_of_pass_write_index: Option<u32>,
}

/// The dictionary `GPUOrigin3DDict`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuOrigin3DDict {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "y"))]
    pub y: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "z"))]
    pub z: Option<u32>,
}

/// The dictionary `GPUOrigin2DDict`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuOrigin2DDict {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "x"))]
    pub x: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "y"))]
    pub y: Option<u32>,
}

/// The dictionary `GPUBufferBindingLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuBufferBindingLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<GpuBufferBindingType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hasDynamicOffset"))]
    pub has_dynamic_offset: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "minBindingSize"))]
    pub min_binding_size: Option<u64>,
}

/// The dictionary `GPUSamplerBindingLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuSamplerBindingLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<GpuSamplerBindingType>,
}

/// The dictionary `GPUTextureBindingLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuTextureBindingLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleType"))]
    pub sample_type: Option<GpuTextureSampleType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "viewDimension"))]
    pub view_dimension: Option<GpuTextureViewDimension>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "multisampled"))]
    pub multisampled: Option<bool>,
}
