// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.SAMPLER_3D`.
    pub const SAMPLER_3D: u32 = 0x8B5F;

    /// `WebGL2RenderingContext.SAMPLER_2D_SHADOW`.
    pub const SAMPLER_2D_SHADOW: u32 = 0x8B62;

    /// `WebGL2RenderingContext.FRAGMENT_SHADER_DERIVATIVE_HINT`.
    pub const FRAGMENT_SHADER_DERIVATIVE_HINT: u32 = 0x8B8B;

    /// `WebGL2RenderingContext.PIXEL_PACK_BUFFER`.
    pub const PIXEL_PACK_BUFFER: u32 = 0x88EB;

    /// `WebGL2RenderingContext.PIXEL_UNPACK_BUFFER`.
    pub const PIXEL_UNPACK_BUFFER: u32 = 0x88EC;

    /// `WebGL2RenderingContext.PIXEL_PACK_BUFFER_BINDING`.
    pub const PIXEL_PACK_BUFFER_BINDING: u32 = 0x88ED;

    /// `WebGL2RenderingContext.PIXEL_UNPACK_BUFFER_BINDING`.
    pub const PIXEL_UNPACK_BUFFER_BINDING: u32 = 0x88EF;

    /// `WebGL2RenderingContext.FLOAT_MAT2x3`.
    pub const FLOAT_MAT2X3: u32 = 0x8B65;

    /// `WebGL2RenderingContext.FLOAT_MAT2x4`.
    pub const FLOAT_MAT2X4: u32 = 0x8B66;

    /// `WebGL2RenderingContext.FLOAT_MAT3x2`.
    pub const FLOAT_MAT3X2: u32 = 0x8B67;

    /// `WebGL2RenderingContext.FLOAT_MAT3x4`.
    pub const FLOAT_MAT3X4: u32 = 0x8B68;

    /// `WebGL2RenderingContext.FLOAT_MAT4x2`.
    pub const FLOAT_MAT4X2: u32 = 0x8B69;

    /// `WebGL2RenderingContext.FLOAT_MAT4x3`.
    pub const FLOAT_MAT4X3: u32 = 0x8B6A;

    /// `WebGL2RenderingContext.SRGB`.
    pub const SRGB: u32 = 0x8C40;

    /// `WebGL2RenderingContext.SRGB8`.
    pub const SRGB8: u32 = 0x8C41;

    /// `WebGL2RenderingContext.SRGB8_ALPHA8`.
    pub const SRGB8_ALPHA8: u32 = 0x8C43;

    /// `WebGL2RenderingContext.COMPARE_REF_TO_TEXTURE`.
    pub const COMPARE_REF_TO_TEXTURE: u32 = 0x884E;

    /// `WebGL2RenderingContext.RGBA32F`.
    pub const RGBA32F: u32 = 0x8814;

    /// `WebGL2RenderingContext.RGB32F`.
    pub const RGB32F: u32 = 0x8815;

    /// `WebGL2RenderingContext.RGBA16F`.
    pub const RGBA16F: u32 = 0x881A;

    /// `WebGL2RenderingContext.RGB16F`.
    pub const RGB16F: u32 = 0x881B;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_INTEGER`.
    pub const VERTEX_ATTRIB_ARRAY_INTEGER: u32 = 0x88FD;

    /// `WebGL2RenderingContext.MAX_ARRAY_TEXTURE_LAYERS`.
    pub const MAX_ARRAY_TEXTURE_LAYERS: u32 = 0x88FF;

    /// `WebGL2RenderingContext.MIN_PROGRAM_TEXEL_OFFSET`.
    pub const MIN_PROGRAM_TEXEL_OFFSET: u32 = 0x8904;

    /// `WebGL2RenderingContext.MAX_PROGRAM_TEXEL_OFFSET`.
    pub const MAX_PROGRAM_TEXEL_OFFSET: u32 = 0x8905;

    /// `WebGL2RenderingContext.MAX_VARYING_COMPONENTS`.
    pub const MAX_VARYING_COMPONENTS: u32 = 0x8B4B;

    /// `WebGL2RenderingContext.TEXTURE_2D_ARRAY`.
    pub const TEXTURE_2D_ARRAY: u32 = 0x8C1A;

    /// `WebGL2RenderingContext.TEXTURE_BINDING_2D_ARRAY`.
    pub const TEXTURE_BINDING_2D_ARRAY: u32 = 0x8C1D;

    /// `WebGL2RenderingContext.R11F_G11F_B10F`.
    pub const R11F_G11F_B10F: u32 = 0x8C3A;

    /// `WebGL2RenderingContext.UNSIGNED_INT_10F_11F_11F_REV`.
    pub const UNSIGNED_INT_10F_11F_11F_REV: u32 = 0x8C3B;

    /// `WebGL2RenderingContext.RGB9_E5`.
    pub const RGB9_E5: u32 = 0x8C3D;

    /// `WebGL2RenderingContext.UNSIGNED_INT_5_9_9_9_REV`.
    pub const UNSIGNED_INT_5_9_9_9_REV: u32 = 0x8C3E;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_BUFFER_MODE`.
    pub const TRANSFORM_FEEDBACK_BUFFER_MODE: u32 = 0x8C7F;

    /// `WebGL2RenderingContext.MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS`.
    pub const MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS: u32 = 0x8C80;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_VARYINGS`.
    pub const TRANSFORM_FEEDBACK_VARYINGS: u32 = 0x8C83;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_BUFFER_START`.
    pub const TRANSFORM_FEEDBACK_BUFFER_START: u32 = 0x8C84;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_BUFFER_SIZE`.
    pub const TRANSFORM_FEEDBACK_BUFFER_SIZE: u32 = 0x8C85;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_PRIMITIVES_WRITTEN`.
    pub const TRANSFORM_FEEDBACK_PRIMITIVES_WRITTEN: u32 = 0x8C88;

    /// `WebGL2RenderingContext.RASTERIZER_DISCARD`.
    pub const RASTERIZER_DISCARD: u32 = 0x8C89;

    /// `WebGL2RenderingContext.MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS`.
    pub const MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS: u32 = 0x8C8A;

    /// `WebGL2RenderingContext.MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS`.
    pub const MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS: u32 = 0x8C8B;

    /// `WebGL2RenderingContext.INTERLEAVED_ATTRIBS`.
    pub const INTERLEAVED_ATTRIBS: u32 = 0x8C8C;

    /// `WebGL2RenderingContext.SEPARATE_ATTRIBS`.
    pub const SEPARATE_ATTRIBS: u32 = 0x8C8D;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_BUFFER`.
    pub const TRANSFORM_FEEDBACK_BUFFER: u32 = 0x8C8E;

    /// `WebGL2RenderingContext.TRANSFORM_FEEDBACK_BUFFER_BINDING`.
    pub const TRANSFORM_FEEDBACK_BUFFER_BINDING: u32 = 0x8C8F;

    /// `WebGL2RenderingContext.RGBA32UI`.
    pub const RGBA32UI: u32 = 0x8D70;

    /// `WebGL2RenderingContext.RGB32UI`.
    pub const RGB32UI: u32 = 0x8D71;

    /// `WebGL2RenderingContext.RGBA16UI`.
    pub const RGBA16UI: u32 = 0x8D76;

    /// `WebGL2RenderingContext.RGB16UI`.
    pub const RGB16UI: u32 = 0x8D77;

    /// `WebGL2RenderingContext.RGBA8UI`.
    pub const RGBA8UI: u32 = 0x8D7C;

    /// `WebGL2RenderingContext.RGB8UI`.
    pub const RGB8UI: u32 = 0x8D7D;

    /// `WebGL2RenderingContext.RGBA32I`.
    pub const RGBA32I: u32 = 0x8D82;

    /// `WebGL2RenderingContext.RGB32I`.
    pub const RGB32I: u32 = 0x8D83;

    /// `WebGL2RenderingContext.RGBA16I`.
    pub const RGBA16I: u32 = 0x8D88;

    /// `WebGL2RenderingContext.RGB16I`.
    pub const RGB16I: u32 = 0x8D89;

    /// `WebGL2RenderingContext.RGBA8I`.
    pub const RGBA8I: u32 = 0x8D8E;

    /// `WebGL2RenderingContext.RGB8I`.
    pub const RGB8I: u32 = 0x8D8F;

    /// `WebGL2RenderingContext.RED_INTEGER`.
    pub const RED_INTEGER: u32 = 0x8D94;

    /// `WebGL2RenderingContext.RGB_INTEGER`.
    pub const RGB_INTEGER: u32 = 0x8D98;

    /// `WebGL2RenderingContext.RGBA_INTEGER`.
    pub const RGBA_INTEGER: u32 = 0x8D99;
}
