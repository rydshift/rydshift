// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `GPUColorDict`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuColorDict {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "r"))]
    pub r: f64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "g"))]
    pub g: f64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "b"))]
    pub b: f64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "a"))]
    pub a: f64,
}

/// The enumeration `GPUIndexFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuIndexFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint16"))]
    Uint16,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint32"))]
    Uint32,
}

/// The dictionary `GPURenderBundleDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuRenderBundleDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "label"))]
    pub label: Option<String>,
}

/// The dictionary `GPUTexelCopyBufferLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuTexelCopyBufferLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offset"))]
    pub offset: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bytesPerRow"))]
    pub bytes_per_row: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rowsPerImage"))]
    pub rows_per_image: Option<u32>,
}

/// The dictionary `GPUCopyExternalImageSourceInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuCopyExternalImageSourceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "source"))]
    pub source: GpuCopyExternalImageSource,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "origin"))]
    pub origin: Option<GpuOrigin2D>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "flipY"))]
    pub flip_y: Option<bool>,
}

/// The dictionary `GPUCopyExternalImageDestInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuCopyExternalImageDestInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "texture"))]
    pub texture: GpuTexture,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mipLevel"))]
    pub mip_level: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "origin"))]
    pub origin: Option<GpuOrigin3D>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "aspect"))]
    pub aspect: Option<GpuTextureAspect>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "premultipliedAlpha"))]
    pub premultiplied_alpha: Option<bool>,
}

/// The enumeration `GPUQueryType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuQueryType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "occlusion"))]
    Occlusion,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "timestamp"))]
    Timestamp,
}

/// The dictionary `GPUCanvasConfiguration`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuCanvasConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "device"))]
    pub device: GpuDevice,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usage"))]
    pub usage: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "viewFormats"))]
    pub view_formats: Option<Vec<GpuTextureFormat>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "toneMapping"))]
    pub tone_mapping: Option<GpuCanvasToneMapping>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alphaMode"))]
    pub alpha_mode: Option<GpuCanvasAlphaMode>,
}

/// The enumeration `GPUDeviceLostReason`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuDeviceLostReason {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "destroyed"))]
    Destroyed,
}

/// The dictionary `GPUUncapturedErrorEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuUncapturedErrorEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: GpuError,
}

/// The dictionary `GPUCanvasToneMapping`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuCanvasToneMapping {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mode"))]
    pub mode: Option<GpuCanvasToneMappingMode>,
}

/// The enumeration `GPUCanvasAlphaMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCanvasAlphaMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "opaque"))]
    Opaque,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "premultiplied"))]
    Premultiplied,
}

/// The enumeration `GPUCanvasToneMappingMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCanvasToneMappingMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "extended"))]
    Extended,
}

/// The enumeration `GPUPowerPreference`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuPowerPreference {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "low-power"))]
    LowPower,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "high-performance"))]
    HighPerformance,
}
