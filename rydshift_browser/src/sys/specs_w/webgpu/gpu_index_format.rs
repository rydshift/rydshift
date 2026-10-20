// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GPUIndexFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuIndexFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "uint16"))]
    Uint16,
    #[cfg_attr(rydshift, rydshift::host(value = "uint32"))]
    Uint32,
}

/// The dictionary `GPURenderBundleDescriptor`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuRenderBundleDescriptor {
    #[cfg_attr(rydshift, rydshift::host(member = "label"))]
    pub label: Option<String>,
}

/// The dictionary `GPUTexelCopyBufferLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuTexelCopyBufferLayout {
    #[cfg_attr(rydshift, rydshift::host(member = "offset"))]
    pub offset: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "bytesPerRow"))]
    pub bytes_per_row: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "rowsPerImage"))]
    pub rows_per_image: Option<u32>,
}

/// The dictionary `GPUCopyExternalImageSourceInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuCopyExternalImageSourceInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: GpuCopyExternalImageSource,
    #[cfg_attr(rydshift, rydshift::host(member = "origin"))]
    pub origin: Option<GpuOrigin2D>,
    #[cfg_attr(rydshift, rydshift::host(member = "flipY"))]
    pub flip_y: Option<bool>,
}

/// The dictionary `GPUCopyExternalImageDestInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuCopyExternalImageDestInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "texture"))]
    pub texture: GpuTexture,
    #[cfg_attr(rydshift, rydshift::host(member = "mipLevel"))]
    pub mip_level: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "origin"))]
    pub origin: Option<GpuOrigin3D>,
    #[cfg_attr(rydshift, rydshift::host(member = "aspect"))]
    pub aspect: Option<GpuTextureAspect>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
    #[cfg_attr(rydshift, rydshift::host(member = "premultipliedAlpha"))]
    pub premultiplied_alpha: Option<bool>,
}

/// The enumeration `GPUQueryType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuQueryType {
    #[cfg_attr(rydshift, rydshift::host(value = "occlusion"))]
    Occlusion,
    #[cfg_attr(rydshift, rydshift::host(value = "timestamp"))]
    Timestamp,
}

/// The dictionary `GPUCanvasConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuCanvasConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "device"))]
    pub device: GpuDevice,
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: GpuTextureFormat,
    #[cfg_attr(rydshift, rydshift::host(member = "usage"))]
    pub usage: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "viewFormats"))]
    pub view_formats: Option<Vec<GpuTextureFormat>>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "toneMapping"))]
    pub tone_mapping: Option<GpuCanvasToneMapping>,
    #[cfg_attr(rydshift, rydshift::host(member = "alphaMode"))]
    pub alpha_mode: Option<GpuCanvasAlphaMode>,
}

/// The enumeration `GPUDeviceLostReason`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuDeviceLostReason {
    #[cfg_attr(rydshift, rydshift::host(value = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift::host(value = "destroyed"))]
    Destroyed,
}

/// The dictionary `GPUUncapturedErrorEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct GpuUncapturedErrorEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "error"))]
    pub error: GpuError,
}

/// The dictionary `GPUCanvasToneMapping`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuCanvasToneMapping {
    #[cfg_attr(rydshift, rydshift::host(member = "mode"))]
    pub mode: Option<GpuCanvasToneMappingMode>,
}

/// The enumeration `GPUCanvasAlphaMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCanvasAlphaMode {
    #[cfg_attr(rydshift, rydshift::host(value = "opaque"))]
    Opaque,
    #[cfg_attr(rydshift, rydshift::host(value = "premultiplied"))]
    Premultiplied,
}

/// The enumeration `GPUCanvasToneMappingMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuCanvasToneMappingMode {
    #[cfg_attr(rydshift, rydshift::host(value = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift::host(value = "extended"))]
    Extended,
}

/// The enumeration `GPUPowerPreference`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuPowerPreference {
    #[cfg_attr(rydshift, rydshift::host(value = "low-power"))]
    LowPower,
    #[cfg_attr(rydshift, rydshift::host(value = "high-performance"))]
    HighPerformance,
}
