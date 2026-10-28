// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GPUStorageTextureBindingLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuStorageTextureBindingLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "access"))]
    pub access: Option<GpuStorageTextureAccess>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "viewDimension"))]
    pub view_dimension: Option<GpuTextureViewDimension>,
}

/// The dictionary `GPUExternalTextureBindingLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuExternalTextureBindingLayout {}

/// The dictionary `GPUBufferBinding`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuBufferBinding {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buffer"))]
    pub buffer: GpuBuffer,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offset"))]
    pub offset: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "size"))]
    pub size: Option<u64>,
}

/// The dictionary `GPUVertexBufferLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuVertexBufferLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "arrayStride"))]
    pub array_stride: u64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stepMode"))]
    pub step_mode: Option<GpuVertexStepMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "attributes"))]
    pub attributes: Vec<GpuVertexAttribute>,
}

/// The enumeration `GPUPrimitiveTopology`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuPrimitiveTopology {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "point-list"))]
    PointList,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "line-list"))]
    LineList,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "line-strip"))]
    LineStrip,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "triangle-list"))]
    TriangleList,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "triangle-strip"))]
    TriangleStrip,
}

/// The enumeration `GPUFrontFace`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuFrontFace {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ccw"))]
    Ccw,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "cw"))]
    Cw,
}

/// The enumeration `GPUCullMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCullMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "front"))]
    Front,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "back"))]
    Back,
}

/// The dictionary `GPUStencilFaceState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuStencilFaceState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "compare"))]
    pub compare: Option<GpuCompareFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "failOp"))]
    pub fail_op: Option<GpuStencilOperation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthFailOp"))]
    pub depth_fail_op: Option<GpuStencilOperation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "passOp"))]
    pub pass_op: Option<GpuStencilOperation>,
}

/// The dictionary `GPUColorTargetState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuColorTargetState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "blend"))]
    pub blend: Option<GpuBlendState>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "writeMask"))]
    pub write_mask: Option<u32>,
}

/// The enumeration `GPULoadOp`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuLoadOp {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "load"))]
    Load,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "clear"))]
    Clear,
}

/// The enumeration `GPUStoreOp`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuStoreOp {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "store"))]
    Store,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "discard"))]
    Discard,
}

/// The enumeration `GPUBufferBindingType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuBufferBindingType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uniform"))]
    Uniform,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "storage"))]
    Storage,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "read-only-storage"))]
    ReadOnlyStorage,
}

/// The enumeration `GPUSamplerBindingType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuSamplerBindingType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "filtering"))]
    Filtering,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "non-filtering"))]
    NonFiltering,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "comparison"))]
    Comparison,
}

/// The enumeration `GPUTextureSampleType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureSampleType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float"))]
    Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unfilterable-float"))]
    UnfilterableFloat,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth"))]
    Depth,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint"))]
    Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint"))]
    Uint,
}

/// The enumeration `GPUStorageTextureAccess`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuStorageTextureAccess {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "write-only"))]
    WriteOnly,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "read-only"))]
    ReadOnly,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "read-write"))]
    ReadWrite,
}

/// The enumeration `GPUVertexStepMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuVertexStepMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "vertex"))]
    Vertex,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "instance"))]
    Instance,
}

/// The dictionary `GPUVertexAttribute`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuVertexAttribute {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: GpuVertexFormat,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offset"))]
    pub offset: u64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shaderLocation"))]
    pub shader_location: u32,
}
