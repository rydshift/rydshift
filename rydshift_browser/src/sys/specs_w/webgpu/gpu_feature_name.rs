// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GPUFeatureName`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuFeatureName {
    #[cfg_attr(rydshift, rydshift::host(value = "atomic-vec2u-min-max"))]
    AtomicVec2UMinMax,
    #[cfg_attr(rydshift, rydshift::host(value = "core-features-and-limits"))]
    CoreFeaturesAndLimits,
    #[cfg_attr(rydshift, rydshift::host(value = "depth-clip-control"))]
    DepthClipControl,
    #[cfg_attr(rydshift, rydshift::host(value = "depth32float-stencil8"))]
    Depth32FloatStencil8,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-compression-bc"))]
    TextureCompressionBc,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-compression-bc-sliced-3d"))]
    TextureCompressionBcSliced3D,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-compression-etc2"))]
    TextureCompressionEtc2,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-compression-astc"))]
    TextureCompressionAstc,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-compression-astc-sliced-3d"))]
    TextureCompressionAstcSliced3D,
    #[cfg_attr(rydshift, rydshift::host(value = "timestamp-query"))]
    TimestampQuery,
    #[cfg_attr(rydshift, rydshift::host(value = "indirect-first-instance"))]
    IndirectFirstInstance,
    #[cfg_attr(rydshift, rydshift::host(value = "shader-f16"))]
    ShaderF16,
    #[cfg_attr(rydshift, rydshift::host(value = "rg11b10ufloat-renderable"))]
    Rg11B10UfloatRenderable,
    #[cfg_attr(rydshift, rydshift::host(value = "bgra8unorm-storage"))]
    Bgra8UnormStorage,
    #[cfg_attr(rydshift, rydshift::host(value = "float32-filterable"))]
    Float32Filterable,
    #[cfg_attr(rydshift, rydshift::host(value = "float32-blendable"))]
    Float32Blendable,
    #[cfg_attr(rydshift, rydshift::host(value = "clip-distances"))]
    ClipDistances,
    #[cfg_attr(rydshift, rydshift::host(value = "dual-source-blending"))]
    DualSourceBlending,
    #[cfg_attr(rydshift, rydshift::host(value = "subgroups"))]
    Subgroups,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-formats-tier1"))]
    TextureFormatsTier1,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-formats-tier2"))]
    TextureFormatsTier2,
    #[cfg_attr(rydshift, rydshift::host(value = "primitive-index"))]
    PrimitiveIndex,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-component-swizzle"))]
    TextureComponentSwizzle,
    #[cfg_attr(rydshift, rydshift::host(value = "subgroup-size-control"))]
    SubgroupSizeControl,
    #[cfg_attr(rydshift, rydshift::host(value = "texture-compression-unaligned"))]
    TextureCompressionUnaligned,
}

/// The dictionary `GPUQueueDescriptor`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuQueueDescriptor {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: Option<String>,
}

/// The enumeration `GPUAddressMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuAddressMode {
    #[cfg_attr(rydshift, rydshift::host(value = "clamp-to-edge"))]
    ClampToEdge,
    #[cfg_attr(rydshift, rydshift::host(value = "repeat"))]
    Repeat,
    #[cfg_attr(rydshift, rydshift::host(value = "mirror-repeat"))]
    MirrorRepeat,
}

/// The enumeration `GPUFilterMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuFilterMode {
    #[cfg_attr(rydshift, rydshift::host(value = "nearest"))]
    Nearest,
    #[cfg_attr(rydshift, rydshift::host(value = "linear"))]
    Linear,
}

/// The enumeration `GPUMipmapFilterMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuMipmapFilterMode {
    #[cfg_attr(rydshift, rydshift::host(value = "nearest"))]
    Nearest,
    #[cfg_attr(rydshift, rydshift::host(value = "linear"))]
    Linear,
}

/// The enumeration `GPUCompareFunction`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCompareFunction {
    #[cfg_attr(rydshift, rydshift::host(value = "never"))]
    Never,
    #[cfg_attr(rydshift, rydshift::host(value = "less"))]
    Less,
    #[cfg_attr(rydshift, rydshift::host(value = "equal"))]
    Equal,
    #[cfg_attr(rydshift, rydshift::host(value = "less-equal"))]
    LessEqual,
    #[cfg_attr(rydshift, rydshift::host(value = "greater"))]
    Greater,
    #[cfg_attr(rydshift, rydshift::host(value = "not-equal"))]
    NotEqual,
    #[cfg_attr(rydshift, rydshift::host(value = "greater-equal"))]
    GreaterEqual,
    #[cfg_attr(rydshift, rydshift::host(value = "always"))]
    Always,
}

/// The dictionary `GPUBindGroupLayoutEntry`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuBindGroupLayoutEntry {
    #[cfg_attr(rydshift, rydshift::host(member = "binding"))]
    pub binding: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "visibility"))]
    pub visibility: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "buffer"))]
    pub buffer: Option<GpuBufferBindingLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampler"))]
    pub sampler: Option<GpuSamplerBindingLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "texture"))]
    pub texture: Option<GpuTextureBindingLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "storageTexture"))]
    pub storage_texture: Option<GpuStorageTextureBindingLayout>,
    #[cfg_attr(rydshift, rydshift::host(member = "externalTexture"))]
    pub external_texture: Option<GpuExternalTextureBindingLayout>,
}

/// The dictionary `GPUBindGroupEntry`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuBindGroupEntry {
    #[cfg_attr(rydshift, rydshift::host(member = "binding"))]
    pub binding: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "resource"))]
    pub resource: GpuBindingResource,
}

/// The dictionary `GPUShaderModuleCompilationHint`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuShaderModuleCompilationHint {
    #[cfg_attr(rydshift, rydshift::host(member = "entryPoint"))]
    pub entry_point: String,
    #[cfg_attr(rydshift, rydshift::host(member = "layout"))]
    pub layout: Option<GpuPipelineLayoutOrGpuAutoLayoutMode>,
}

/// The enumeration `GPUAutoLayoutMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuAutoLayoutMode {
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
}

/// The dictionary `GPUProgrammableStage`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuProgrammableStage {
    #[cfg_attr(rydshift, rydshift::host(member = "module"))]
    pub module: GpuShaderModule,
    #[cfg_attr(rydshift, rydshift::host(member = "entryPoint"))]
    pub entry_point: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "constants"))]
    pub constants: Option<Vec<(String, f64)>>,
}

/// The dictionary `GPUVertexState`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuVertexState {
    #[cfg_attr(rydshift, rydshift::host(member = "module"))]
    pub module: GpuShaderModule,
    #[cfg_attr(rydshift, rydshift::host(member = "entryPoint"))]
    pub entry_point: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "constants"))]
    pub constants: Option<Vec<(String, f64)>>,
    #[cfg_attr(rydshift, rydshift::host(member = "buffers"))]
    pub buffers: Option<Vec<Option<GpuVertexBufferLayout>>>,
}
