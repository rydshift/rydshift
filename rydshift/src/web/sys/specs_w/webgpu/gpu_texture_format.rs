// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GPUTextureFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuTextureFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r8unorm"))]
    R8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r8snorm"))]
    R8Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r8uint"))]
    R8Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r8sint"))]
    R8Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r16unorm"))]
    R16Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r16snorm"))]
    R16Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r16uint"))]
    R16Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r16sint"))]
    R16Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r16float"))]
    R16Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg8unorm"))]
    Rg8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg8snorm"))]
    Rg8Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg8uint"))]
    Rg8Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg8sint"))]
    Rg8Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r32uint"))]
    R32Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r32sint"))]
    R32Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "r32float"))]
    R32Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg16unorm"))]
    Rg16Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg16snorm"))]
    Rg16Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg16uint"))]
    Rg16Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg16sint"))]
    Rg16Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg16float"))]
    Rg16Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba8unorm"))]
    Rgba8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba8unorm-srgb"))]
    Rgba8UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba8snorm"))]
    Rgba8Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba8uint"))]
    Rgba8Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba8sint"))]
    Rgba8Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bgra8unorm"))]
    Bgra8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bgra8unorm-srgb"))]
    Bgra8UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgb9e5ufloat"))]
    Rgb9E5Ufloat,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgb10a2uint"))]
    Rgb10A2Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgb10a2unorm"))]
    Rgb10A2Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg11b10ufloat"))]
    Rg11B10Ufloat,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg32uint"))]
    Rg32Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg32sint"))]
    Rg32Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rg32float"))]
    Rg32Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba16unorm"))]
    Rgba16Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba16snorm"))]
    Rgba16Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba16uint"))]
    Rgba16Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba16sint"))]
    Rgba16Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba16float"))]
    Rgba16Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba32uint"))]
    Rgba32Uint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba32sint"))]
    Rgba32Sint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba32float"))]
    Rgba32Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stencil8"))]
    Stencil8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth16unorm"))]
    Depth16Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth24plus"))]
    Depth24Plus,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth24plus-stencil8"))]
    Depth24PlusStencil8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth32float"))]
    Depth32Float,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "depth32float-stencil8"))]
    Depth32FloatStencil8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc1-rgba-unorm"))]
    Bc1RgbaUnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc1-rgba-unorm-srgb"))]
    Bc1RgbaUnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc2-rgba-unorm"))]
    Bc2RgbaUnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc2-rgba-unorm-srgb"))]
    Bc2RgbaUnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc3-rgba-unorm"))]
    Bc3RgbaUnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc3-rgba-unorm-srgb"))]
    Bc3RgbaUnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc4-r-unorm"))]
    Bc4RUnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc4-r-snorm"))]
    Bc4RSnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc5-rg-unorm"))]
    Bc5RgUnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc5-rg-snorm"))]
    Bc5RgSnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc6h-rgb-ufloat"))]
    Bc6HRgbUfloat,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc6h-rgb-float"))]
    Bc6HRgbFloat,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc7-rgba-unorm"))]
    Bc7RgbaUnorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bc7-rgba-unorm-srgb"))]
    Bc7RgbaUnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "etc2-rgb8unorm"))]
    Etc2Rgb8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "etc2-rgb8unorm-srgb"))]
    Etc2Rgb8UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "etc2-rgb8a1unorm"))]
    Etc2Rgb8A1Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "etc2-rgb8a1unorm-srgb"))]
    Etc2Rgb8A1UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "etc2-rgba8unorm"))]
    Etc2Rgba8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "etc2-rgba8unorm-srgb"))]
    Etc2Rgba8UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "eac-r11unorm"))]
    EacR11Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "eac-r11snorm"))]
    EacR11Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "eac-rg11unorm"))]
    EacRg11Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "eac-rg11snorm"))]
    EacRg11Snorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-4x4-unorm"))]
    Astc4X4Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-4x4-unorm-srgb"))]
    Astc4X4UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-5x4-unorm"))]
    Astc5X4Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-5x4-unorm-srgb"))]
    Astc5X4UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-5x5-unorm"))]
    Astc5X5Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-5x5-unorm-srgb"))]
    Astc5X5UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-6x5-unorm"))]
    Astc6X5Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-6x5-unorm-srgb"))]
    Astc6X5UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-6x6-unorm"))]
    Astc6X6Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-6x6-unorm-srgb"))]
    Astc6X6UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-8x5-unorm"))]
    Astc8X5Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-8x5-unorm-srgb"))]
    Astc8X5UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-8x6-unorm"))]
    Astc8X6Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-8x6-unorm-srgb"))]
    Astc8X6UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-8x8-unorm"))]
    Astc8X8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-8x8-unorm-srgb"))]
    Astc8X8UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x5-unorm"))]
    Astc10X5Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x5-unorm-srgb"))]
    Astc10X5UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x6-unorm"))]
    Astc10X6Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x6-unorm-srgb"))]
    Astc10X6UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x8-unorm"))]
    Astc10X8Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x8-unorm-srgb"))]
    Astc10X8UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x10-unorm"))]
    Astc10X10Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-10x10-unorm-srgb"))]
    Astc10X10UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-12x10-unorm"))]
    Astc12X10Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-12x10-unorm-srgb"))]
    Astc12X10UnormSrgb,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-12x12-unorm"))]
    Astc12X12Unorm,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "astc-12x12-unorm-srgb"))]
    Astc12X12UnormSrgb,
}
