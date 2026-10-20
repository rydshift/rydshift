// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.DEPTH_BUFFER_BIT`.
    pub const DEPTH_BUFFER_BIT: u32 = 0x00000100;

    /// `WebGLRenderingContext.STENCIL_BUFFER_BIT`.
    pub const STENCIL_BUFFER_BIT: u32 = 0x00000400;

    /// `WebGLRenderingContext.COLOR_BUFFER_BIT`.
    pub const COLOR_BUFFER_BIT: u32 = 0x00004000;

    /// `WebGLRenderingContext.POINTS`.
    pub const POINTS: u32 = 0x0000;

    /// `WebGLRenderingContext.LINES`.
    pub const LINES: u32 = 0x0001;

    /// `WebGLRenderingContext.LINE_LOOP`.
    pub const LINE_LOOP: u32 = 0x0002;

    /// `WebGLRenderingContext.LINE_STRIP`.
    pub const LINE_STRIP: u32 = 0x0003;

    /// `WebGLRenderingContext.TRIANGLES`.
    pub const TRIANGLES: u32 = 0x0004;

    /// `WebGLRenderingContext.TRIANGLE_STRIP`.
    pub const TRIANGLE_STRIP: u32 = 0x0005;

    /// `WebGLRenderingContext.TRIANGLE_FAN`.
    pub const TRIANGLE_FAN: u32 = 0x0006;

    /// `WebGLRenderingContext.ZERO`.
    pub const ZERO: u32 = 0;

    /// `WebGLRenderingContext.ONE`.
    pub const ONE: u32 = 1;

    /// `WebGLRenderingContext.SRC_COLOR`.
    pub const SRC_COLOR: u32 = 0x0300;

    /// `WebGLRenderingContext.ONE_MINUS_SRC_COLOR`.
    pub const ONE_MINUS_SRC_COLOR: u32 = 0x0301;

    /// `WebGLRenderingContext.SRC_ALPHA`.
    pub const SRC_ALPHA: u32 = 0x0302;

    /// `WebGLRenderingContext.ONE_MINUS_SRC_ALPHA`.
    pub const ONE_MINUS_SRC_ALPHA: u32 = 0x0303;

    /// `WebGLRenderingContext.DST_ALPHA`.
    pub const DST_ALPHA: u32 = 0x0304;

    /// `WebGLRenderingContext.ONE_MINUS_DST_ALPHA`.
    pub const ONE_MINUS_DST_ALPHA: u32 = 0x0305;

    /// `WebGLRenderingContext.DST_COLOR`.
    pub const DST_COLOR: u32 = 0x0306;

    /// `WebGLRenderingContext.ONE_MINUS_DST_COLOR`.
    pub const ONE_MINUS_DST_COLOR: u32 = 0x0307;

    /// `WebGLRenderingContext.SRC_ALPHA_SATURATE`.
    pub const SRC_ALPHA_SATURATE: u32 = 0x0308;

    /// `WebGLRenderingContext.FUNC_ADD`.
    pub const FUNC_ADD: u32 = 0x8006;

    /// `WebGLRenderingContext.BLEND_EQUATION`.
    pub const BLEND_EQUATION: u32 = 0x8009;

    /// `WebGLRenderingContext.BLEND_EQUATION_RGB`.
    pub const BLEND_EQUATION_RGB: u32 = 0x8009;

    /// `WebGLRenderingContext.BLEND_EQUATION_ALPHA`.
    pub const BLEND_EQUATION_ALPHA: u32 = 0x883D;

    /// `WebGLRenderingContext.FUNC_SUBTRACT`.
    pub const FUNC_SUBTRACT: u32 = 0x800A;

    /// `WebGLRenderingContext.FUNC_REVERSE_SUBTRACT`.
    pub const FUNC_REVERSE_SUBTRACT: u32 = 0x800B;

    /// `WebGLRenderingContext.BLEND_DST_RGB`.
    pub const BLEND_DST_RGB: u32 = 0x80C8;

    /// `WebGLRenderingContext.BLEND_SRC_RGB`.
    pub const BLEND_SRC_RGB: u32 = 0x80C9;

    /// `WebGLRenderingContext.BLEND_DST_ALPHA`.
    pub const BLEND_DST_ALPHA: u32 = 0x80CA;

    /// `WebGLRenderingContext.BLEND_SRC_ALPHA`.
    pub const BLEND_SRC_ALPHA: u32 = 0x80CB;

    /// `WebGLRenderingContext.CONSTANT_COLOR`.
    pub const CONSTANT_COLOR: u32 = 0x8001;

    /// `WebGLRenderingContext.ONE_MINUS_CONSTANT_COLOR`.
    pub const ONE_MINUS_CONSTANT_COLOR: u32 = 0x8002;

    /// `WebGLRenderingContext.CONSTANT_ALPHA`.
    pub const CONSTANT_ALPHA: u32 = 0x8003;

    /// `WebGLRenderingContext.ONE_MINUS_CONSTANT_ALPHA`.
    pub const ONE_MINUS_CONSTANT_ALPHA: u32 = 0x8004;

    /// `WebGLRenderingContext.BLEND_COLOR`.
    pub const BLEND_COLOR: u32 = 0x8005;

    /// `WebGLRenderingContext.ARRAY_BUFFER`.
    pub const ARRAY_BUFFER: u32 = 0x8892;

    /// `WebGLRenderingContext.ELEMENT_ARRAY_BUFFER`.
    pub const ELEMENT_ARRAY_BUFFER: u32 = 0x8893;

    /// `WebGLRenderingContext.ARRAY_BUFFER_BINDING`.
    pub const ARRAY_BUFFER_BINDING: u32 = 0x8894;

    /// `WebGLRenderingContext.ELEMENT_ARRAY_BUFFER_BINDING`.
    pub const ELEMENT_ARRAY_BUFFER_BINDING: u32 = 0x8895;

    /// `WebGLRenderingContext.STREAM_DRAW`.
    pub const STREAM_DRAW: u32 = 0x88E0;

    /// `WebGLRenderingContext.STATIC_DRAW`.
    pub const STATIC_DRAW: u32 = 0x88E4;

    /// `WebGLRenderingContext.DYNAMIC_DRAW`.
    pub const DYNAMIC_DRAW: u32 = 0x88E8;

    /// `WebGLRenderingContext.BUFFER_SIZE`.
    pub const BUFFER_SIZE: u32 = 0x8764;

    /// `WebGLRenderingContext.BUFFER_USAGE`.
    pub const BUFFER_USAGE: u32 = 0x8765;

    /// `WebGLRenderingContext.CURRENT_VERTEX_ATTRIB`.
    pub const CURRENT_VERTEX_ATTRIB: u32 = 0x8626;

    /// `WebGLRenderingContext.FRONT`.
    pub const FRONT: u32 = 0x0404;

    /// `WebGLRenderingContext.BACK`.
    pub const BACK: u32 = 0x0405;

    /// `WebGLRenderingContext.FRONT_AND_BACK`.
    pub const FRONT_AND_BACK: u32 = 0x0408;

    /// `WebGLRenderingContext.CULL_FACE`.
    pub const CULL_FACE: u32 = 0x0B44;

    /// `WebGLRenderingContext.BLEND`.
    pub const BLEND: u32 = 0x0BE2;

    /// `WebGLRenderingContext.DITHER`.
    pub const DITHER: u32 = 0x0BD0;

    /// `WebGLRenderingContext.STENCIL_TEST`.
    pub const STENCIL_TEST: u32 = 0x0B90;

    /// `WebGLRenderingContext.DEPTH_TEST`.
    pub const DEPTH_TEST: u32 = 0x0B71;

    /// `WebGLRenderingContext.SCISSOR_TEST`.
    pub const SCISSOR_TEST: u32 = 0x0C11;

    /// `WebGLRenderingContext.POLYGON_OFFSET_FILL`.
    pub const POLYGON_OFFSET_FILL: u32 = 0x8037;

    /// `WebGLRenderingContext.SAMPLE_ALPHA_TO_COVERAGE`.
    pub const SAMPLE_ALPHA_TO_COVERAGE: u32 = 0x809E;

    /// `WebGLRenderingContext.SAMPLE_COVERAGE`.
    pub const SAMPLE_COVERAGE: u32 = 0x80A0;

    /// `WebGLRenderingContext.NO_ERROR`.
    pub const NO_ERROR: u32 = 0;

    /// `WebGLRenderingContext.INVALID_ENUM`.
    pub const INVALID_ENUM: u32 = 0x0500;
}
