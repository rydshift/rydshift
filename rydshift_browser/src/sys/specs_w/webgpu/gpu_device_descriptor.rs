// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GPUDeviceDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuDeviceDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "requiredFeatures"))]
    pub required_features: Option<Vec<GpuFeatureName>>,
    #[cfg_attr(rydshift, rydshift::web(member = "defaultQueue"))]
    pub default_queue: Option<GpuQueueDescriptor>,
}

/// The dictionary `GPUBufferDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuBufferDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "size"))]
    pub size: u64,
    #[cfg_attr(rydshift, rydshift::web(member = "usage"))]
    pub usage: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "mappedAtCreation"))]
    pub mapped_at_creation: Option<bool>,
}

/// The dictionary `GPUTextureDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuTextureDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "size"))]
    pub size: GpuExtent3D,
    #[cfg_attr(rydshift, rydshift::web(member = "mipLevelCount"))]
    pub mip_level_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "sampleCount"))]
    pub sample_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "dimension"))]
    pub dimension: Option<GpuTextureDimension>,
    #[cfg_attr(rydshift, rydshift::web(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift::web(member = "usage"))]
    pub usage: Option<crate::Detected<crate::features::GpuTextureDescriptorUsage, u32>>,
    #[cfg_attr(rydshift, rydshift::web(member = "viewFormats"))]
    pub view_formats: Option<Vec<GpuTextureFormat>>,
    #[cfg_attr(rydshift, rydshift::web(member = "textureBindingViewDimension"))]
    pub texture_binding_view_dimension: Option<GpuTextureViewDimension>,
}

/// The dictionary `GPUSamplerDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuSamplerDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "addressModeU"))]
    pub address_mode_u: Option<GpuAddressMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "addressModeV"))]
    pub address_mode_v: Option<GpuAddressMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "addressModeW"))]
    pub address_mode_w: Option<GpuAddressMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "magFilter"))]
    pub mag_filter: Option<GpuFilterMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "minFilter"))]
    pub min_filter: Option<GpuFilterMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "mipmapFilter"))]
    pub mipmap_filter: Option<GpuMipmapFilterMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "lodMinClamp"))]
    pub lod_min_clamp: Option<f32>,
    #[cfg_attr(rydshift, rydshift::web(member = "lodMaxClamp"))]
    pub lod_max_clamp: Option<f32>,
    #[cfg_attr(rydshift, rydshift::web(member = "compare"))]
    pub compare: Option<GpuCompareFunction>,
    #[cfg_attr(rydshift, rydshift::web(member = "maxAnisotropy"))]
    pub max_anisotropy: Option<u16>,
}

/// The dictionary `GPUExternalTextureDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuExternalTextureDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "source"))]
    pub source: HtmlVideoElementOrVideoFrame,
    #[cfg_attr(rydshift, rydshift::web(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
}

/// The dictionary `GPUBindGroupLayoutDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuBindGroupLayoutDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "entries"))]
    pub entries: Vec<GpuBindGroupLayoutEntry>,
}

/// The dictionary `GPUPipelineLayoutDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuPipelineLayoutDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "bindGroupLayouts"))]
    pub bind_group_layouts: Vec<Option<GpuBindGroupLayout>>,
    #[cfg_attr(rydshift, rydshift::web(member = "immediateSize"))]
    pub immediate_size: Option<u32>,
}

/// The dictionary `GPUBindGroupDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuBindGroupDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "layout"))]
    pub layout: GpuBindGroupLayout,
    #[cfg_attr(rydshift, rydshift::web(member = "entries"))]
    pub entries: Vec<GpuBindGroupEntry>,
}

/// The dictionary `GPUShaderModuleDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuShaderModuleDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "code"))]
    pub code: String,
    #[cfg_attr(rydshift, rydshift::web(member = "compilationHints"))]
    pub compilation_hints: Option<Vec<GpuShaderModuleCompilationHint>>,
}

/// The dictionary `GPUComputePipelineDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuComputePipelineDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "layout"))]
    pub layout: GpuPipelineLayoutOrGpuAutoLayoutMode,
    #[cfg_attr(rydshift, rydshift::web(member = "compute"))]
    pub compute: GpuProgrammableStage,
}

/// The dictionary `GPURenderPipelineDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuRenderPipelineDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "layout"))]
    pub layout: GpuPipelineLayoutOrGpuAutoLayoutMode,
    #[cfg_attr(rydshift, rydshift::web(member = "vertex"))]
    pub vertex: GpuVertexState,
    #[cfg_attr(rydshift, rydshift::web(member = "primitive"))]
    pub primitive: Option<GpuPrimitiveState>,
    #[cfg_attr(rydshift, rydshift::web(member = "depthStencil"))]
    pub depth_stencil: Option<GpuDepthStencilState>,
    #[cfg_attr(rydshift, rydshift::web(member = "multisample"))]
    pub multisample: Option<GpuMultisampleState>,
    #[cfg_attr(rydshift, rydshift::web(member = "fragment"))]
    pub fragment: Option<GpuFragmentState>,
}

/// The dictionary `GPUCommandEncoderDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuCommandEncoderDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
}

/// The dictionary `GPURenderBundleEncoderDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuRenderBundleEncoderDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "colorFormats"))]
    pub color_formats: Vec<Option<GpuTextureFormat>>,
    #[cfg_attr(rydshift, rydshift::web(member = "depthStencilFormat"))]
    pub depth_stencil_format: Option<GpuTextureFormat>,
    #[cfg_attr(rydshift, rydshift::web(member = "sampleCount"))]
    pub sample_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "depthReadOnly"))]
    pub depth_read_only: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "stencilReadOnly"))]
    pub stencil_read_only: Option<bool>,
}

/// The dictionary `GPUQuerySetDescriptor`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct GpuQuerySetDescriptor {
    #[cfg_attr(rydshift, rydshift::web(member = "label"))]
    pub label: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "type"))]
    pub type_: GpuQueryType,
    #[cfg_attr(rydshift, rydshift::web(member = "count"))]
    pub count: u32,
}
