// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GPUFeatureName`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuFeatureName {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "atomic-vec2u-min-max"))]
    AtomicVec2UMinMax,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "core-features-and-limits"))]
    CoreFeaturesAndLimits,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth-clip-control"))]
    DepthClipControl,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth32float-stencil8"))]
    Depth32FloatStencil8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "texture-compression-bc"))]
    TextureCompressionBc,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "texture-compression-bc-sliced-3d")
    )]
    TextureCompressionBcSliced3D,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "texture-compression-etc2"))]
    TextureCompressionEtc2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "texture-compression-astc"))]
    TextureCompressionAstc,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "texture-compression-astc-sliced-3d")
    )]
    TextureCompressionAstcSliced3D,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "timestamp-query"))]
    TimestampQuery,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "indirect-first-instance"))]
    IndirectFirstInstance,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "shader-f16"))]
    ShaderF16,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg11b10ufloat-renderable"))]
    Rg11B10UfloatRenderable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bgra8unorm-storage"))]
    Bgra8UnormStorage,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float32-filterable"))]
    Float32Filterable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float32-blendable"))]
    Float32Blendable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "clip-distances"))]
    ClipDistances,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "dual-source-blending"))]
    DualSourceBlending,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "subgroups"))]
    Subgroups,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "texture-formats-tier1"))]
    TextureFormatsTier1,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "texture-formats-tier2"))]
    TextureFormatsTier2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "primitive-index"))]
    PrimitiveIndex,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "texture-component-swizzle"))]
    TextureComponentSwizzle,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "subgroup-size-control"))]
    SubgroupSizeControl,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "texture-compression-unaligned"))]
    TextureCompressionUnaligned,
}

/// The dictionary `GPUQueueDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuQueueDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
}

/// The enumeration `GPUAddressMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuAddressMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "clamp-to-edge"))]
    ClampToEdge,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "repeat"))]
    Repeat,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "mirror-repeat"))]
    MirrorRepeat,
}

/// The enumeration `GPUFilterMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuFilterMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nearest"))]
    Nearest,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "linear"))]
    Linear,
}

/// The enumeration `GPUMipmapFilterMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuMipmapFilterMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "nearest"))]
    Nearest,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "linear"))]
    Linear,
}

/// The enumeration `GPUCompareFunction`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCompareFunction {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "never"))]
    Never,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "less"))]
    Less,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "equal"))]
    Equal,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "less-equal"))]
    LessEqual,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "greater"))]
    Greater,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "not-equal"))]
    NotEqual,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "greater-equal"))]
    GreaterEqual,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "always"))]
    Always,
}

/// The dictionary `GPUBindGroupLayoutEntry`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuBindGroupLayoutEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "binding"))]
    pub binding: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "visibility"))]
    pub visibility: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buffer"))]
    pub buffer: Option<GpuBufferBindingLayout>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampler"))]
    pub sampler: Option<GpuSamplerBindingLayout>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "texture"))]
    pub texture: Option<GpuTextureBindingLayout>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "storageTexture"))]
    pub storage_texture: Option<GpuStorageTextureBindingLayout>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "externalTexture"))]
    pub external_texture: Option<GpuExternalTextureBindingLayout>,
}

/// The dictionary `GPUBindGroupEntry`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuBindGroupEntry {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "binding"))]
    pub binding: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resource"))]
    pub resource: GpuBindingResource,
}

/// The dictionary `GPUShaderModuleCompilationHint`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuShaderModuleCompilationHint {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "entryPoint"))]
    pub entry_point: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "layout"))]
    pub layout: Option<GpuPipelineLayoutOrGpuAutoLayoutMode>,
}

/// The enumeration `GPUAutoLayoutMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuAutoLayoutMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
}

/// The dictionary `GPUProgrammableStage`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuProgrammableStage {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "module"))]
    pub module: GpuShaderModule,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "entryPoint"))]
    pub entry_point: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "constants"))]
    pub constants: Option<Vec<(String, f64)>>,
}

/// The dictionary `GPUVertexState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuVertexState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "module"))]
    pub module: GpuShaderModule,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "entryPoint"))]
    pub entry_point: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "constants"))]
    pub constants: Option<Vec<(String, f64)>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "buffers"))]
    pub buffers: Option<Vec<Option<GpuVertexBufferLayout>>>,
}
