// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GPUStorageTextureBindingLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuStorageTextureBindingLayout {
    #[cfg_attr(rydshift, rydshift::host(member = "access"))]
    pub access: Option<GpuStorageTextureAccess>,
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift::host(member = "viewDimension"))]
    pub view_dimension: Option<GpuTextureViewDimension>,
}

/// The dictionary `GPUExternalTextureBindingLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuExternalTextureBindingLayout {}

/// The dictionary `GPUBufferBinding`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuBufferBinding {
    #[cfg_attr(rydshift, rydshift::host(member = "buffer"))]
    pub buffer: GpuBuffer,
    #[cfg_attr(rydshift, rydshift::host(member = "offset"))]
    pub offset: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "size"))]
    pub size: Option<u64>,
}

/// The dictionary `GPUVertexBufferLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuVertexBufferLayout {
    #[cfg_attr(rydshift, rydshift::host(member = "arrayStride"))]
    pub array_stride: u64,
    #[cfg_attr(rydshift, rydshift::host(member = "stepMode"))]
    pub step_mode: Option<GpuVertexStepMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "attributes"))]
    pub attributes: Vec<GpuVertexAttribute>,
}

/// The enumeration `GPUPrimitiveTopology`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuPrimitiveTopology {
    #[cfg_attr(rydshift, rydshift::host(value = "point-list"))]
    PointList,
    #[cfg_attr(rydshift, rydshift::host(value = "line-list"))]
    LineList,
    #[cfg_attr(rydshift, rydshift::host(value = "line-strip"))]
    LineStrip,
    #[cfg_attr(rydshift, rydshift::host(value = "triangle-list"))]
    TriangleList,
    #[cfg_attr(rydshift, rydshift::host(value = "triangle-strip"))]
    TriangleStrip,
}

/// The enumeration `GPUFrontFace`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuFrontFace {
    #[cfg_attr(rydshift, rydshift::host(value = "ccw"))]
    Ccw,
    #[cfg_attr(rydshift, rydshift::host(value = "cw"))]
    Cw,
}

/// The enumeration `GPUCullMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCullMode {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "front"))]
    Front,
    #[cfg_attr(rydshift, rydshift::host(value = "back"))]
    Back,
}

/// The dictionary `GPUStencilFaceState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuStencilFaceState {
    #[cfg_attr(rydshift, rydshift::host(member = "compare"))]
    pub compare: Option<GpuCompareFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "failOp"))]
    pub fail_op: Option<GpuStencilOperation>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthFailOp"))]
    pub depth_fail_op: Option<GpuStencilOperation>,
    #[cfg_attr(rydshift, rydshift::host(member = "passOp"))]
    pub pass_op: Option<GpuStencilOperation>,
}

/// The dictionary `GPUColorTargetState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuColorTargetState {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift::host(member = "blend"))]
    pub blend: Option<GpuBlendState>,
    #[cfg_attr(rydshift, rydshift::host(member = "writeMask"))]
    pub write_mask: Option<u32>,
}

/// The enumeration `GPULoadOp`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuLoadOp {
    #[cfg_attr(rydshift, rydshift::host(value = "load"))]
    Load,
    #[cfg_attr(rydshift, rydshift::host(value = "clear"))]
    Clear,
}

/// The enumeration `GPUStoreOp`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuStoreOp {
    #[cfg_attr(rydshift, rydshift::host(value = "store"))]
    Store,
    #[cfg_attr(rydshift, rydshift::host(value = "discard"))]
    Discard,
}

/// The enumeration `GPUBufferBindingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuBufferBindingType {
    #[cfg_attr(rydshift, rydshift::host(value = "uniform"))]
    Uniform,
    #[cfg_attr(rydshift, rydshift::host(value = "storage"))]
    Storage,
    #[cfg_attr(rydshift, rydshift::host(value = "read-only-storage"))]
    ReadOnlyStorage,
}

/// The enumeration `GPUSamplerBindingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuSamplerBindingType {
    #[cfg_attr(rydshift, rydshift::host(value = "filtering"))]
    Filtering,
    #[cfg_attr(rydshift, rydshift::host(value = "non-filtering"))]
    NonFiltering,
    #[cfg_attr(rydshift, rydshift::host(value = "comparison"))]
    Comparison,
}

/// The enumeration `GPUTextureSampleType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureSampleType {
    #[cfg_attr(rydshift, rydshift::host(value = "float"))]
    Float,
    #[cfg_attr(rydshift, rydshift::host(value = "unfilterable-float"))]
    UnfilterableFloat,
    #[cfg_attr(rydshift, rydshift::host(value = "depth"))]
    Depth,
    #[cfg_attr(rydshift, rydshift::host(value = "sint"))]
    Sint,
    #[cfg_attr(rydshift, rydshift::host(value = "uint"))]
    Uint,
}

/// The enumeration `GPUStorageTextureAccess`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuStorageTextureAccess {
    #[cfg_attr(rydshift, rydshift::host(value = "write-only"))]
    WriteOnly,
    #[cfg_attr(rydshift, rydshift::host(value = "read-only"))]
    ReadOnly,
    #[cfg_attr(rydshift, rydshift::host(value = "read-write"))]
    ReadWrite,
}

/// The enumeration `GPUVertexStepMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuVertexStepMode {
    #[cfg_attr(rydshift, rydshift::host(value = "vertex"))]
    Vertex,
    #[cfg_attr(rydshift, rydshift::host(value = "instance"))]
    Instance,
}

/// The dictionary `GPUVertexAttribute`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuVertexAttribute {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: GpuVertexFormat,
    #[cfg_attr(rydshift, rydshift::host(member = "offset"))]
    pub offset: u64,
    #[cfg_attr(rydshift, rydshift::host(member = "shaderLocation"))]
    pub shader_location: u32,
}
