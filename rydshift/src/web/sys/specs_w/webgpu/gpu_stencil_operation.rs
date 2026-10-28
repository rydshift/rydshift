// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GPUStencilOperation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuStencilOperation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "keep"))]
    Keep,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "zero"))]
    Zero,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "replace"))]
    Replace,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "invert"))]
    Invert,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "increment-clamp"))]
    IncrementClamp,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "decrement-clamp"))]
    DecrementClamp,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "increment-wrap"))]
    IncrementWrap,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "decrement-wrap"))]
    DecrementWrap,
}

/// The dictionary `GPUBlendState`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct GpuBlendState {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "color"))]
    pub color: GpuBlendComponent,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alpha"))]
    pub alpha: GpuBlendComponent,
}

/// The enumeration `GPUVertexFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuVertexFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint8"))]
    Uint8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint8x2"))]
    Uint8X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint8x4"))]
    Uint8X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint8"))]
    Sint8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint8x2"))]
    Sint8X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint8x4"))]
    Sint8X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm8"))]
    Unorm8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm8x2"))]
    Unorm8X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm8x4"))]
    Unorm8X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "snorm8"))]
    Snorm8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "snorm8x2"))]
    Snorm8X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "snorm8x4"))]
    Snorm8X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint16"))]
    Uint16,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint16x2"))]
    Uint16X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint16x4"))]
    Uint16X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint16"))]
    Sint16,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint16x2"))]
    Sint16X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint16x4"))]
    Sint16X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm16"))]
    Unorm16,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm16x2"))]
    Unorm16X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm16x4"))]
    Unorm16X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "snorm16"))]
    Snorm16,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "snorm16x2"))]
    Snorm16X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "snorm16x4"))]
    Snorm16X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float16"))]
    Float16,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float16x2"))]
    Float16X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float16x4"))]
    Float16X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float32"))]
    Float32,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float32x2"))]
    Float32X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float32x3"))]
    Float32X3,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float32x4"))]
    Float32X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint32"))]
    Uint32,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint32x2"))]
    Uint32X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint32x3"))]
    Uint32X3,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "uint32x4"))]
    Uint32X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint32"))]
    Sint32,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint32x2"))]
    Sint32X2,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint32x3"))]
    Sint32X3,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sint32x4"))]
    Sint32X4,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm10-10-10-2"))]
    Unorm1010102,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unorm8x4-bgra"))]
    Unorm8X4Bgra,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "snorm10-10-10-2"))]
    Snorm1010102,
}

/// The dictionary `GPUBlendComponent`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct GpuBlendComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "operation"))]
    pub operation: Option<GpuBlendOperation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "srcFactor"))]
    pub src_factor: Option<GpuBlendFactor>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dstFactor"))]
    pub dst_factor: Option<GpuBlendFactor>,
}

/// The enumeration `GPUBlendOperation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuBlendOperation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "add"))]
    Add,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "subtract"))]
    Subtract,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "reverse-subtract"))]
    ReverseSubtract,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "min"))]
    Min,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "max"))]
    Max,
}

/// The enumeration `GPUBlendFactor`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GpuBlendFactor {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "zero"))]
    Zero,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one"))]
    One,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "src"))]
    Src,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one-minus-src"))]
    OneMinusSrc,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "src-alpha"))]
    SrcAlpha,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one-minus-src-alpha"))]
    OneMinusSrcAlpha,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "dst"))]
    Dst,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one-minus-dst"))]
    OneMinusDst,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "dst-alpha"))]
    DstAlpha,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one-minus-dst-alpha"))]
    OneMinusDstAlpha,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "src-alpha-saturated"))]
    SrcAlphaSaturated,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "constant"))]
    Constant,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one-minus-constant"))]
    OneMinusConstant,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "src1"))]
    Src1,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one-minus-src1"))]
    OneMinusSrc1,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "src1-alpha"))]
    Src1Alpha,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "one-minus-src1-alpha"))]
    OneMinusSrc1Alpha,
}
