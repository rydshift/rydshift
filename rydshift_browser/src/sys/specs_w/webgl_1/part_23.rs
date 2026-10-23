// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.DEPTH_BUFFER_BIT`.
    pub const DEPTH_BUFFER_BIT: u32 = 0x00000100;

    /// `WebGL2RenderingContext.STENCIL_BUFFER_BIT`.
    pub const STENCIL_BUFFER_BIT: u32 = 0x00000400;

    /// `WebGL2RenderingContext.COLOR_BUFFER_BIT`.
    pub const COLOR_BUFFER_BIT: u32 = 0x00004000;

    /// `WebGL2RenderingContext.POINTS`.
    pub const POINTS: u32 = 0x0000;

    /// `WebGL2RenderingContext.LINES`.
    pub const LINES: u32 = 0x0001;

    /// `WebGL2RenderingContext.LINE_LOOP`.
    pub const LINE_LOOP: u32 = 0x0002;

    /// `WebGL2RenderingContext.LINE_STRIP`.
    pub const LINE_STRIP: u32 = 0x0003;

    /// `WebGL2RenderingContext.TRIANGLES`.
    pub const TRIANGLES: u32 = 0x0004;

    /// `WebGL2RenderingContext.TRIANGLE_STRIP`.
    pub const TRIANGLE_STRIP: u32 = 0x0005;

    /// `WebGL2RenderingContext.TRIANGLE_FAN`.
    pub const TRIANGLE_FAN: u32 = 0x0006;

    /// `WebGL2RenderingContext.ZERO`.
    pub const ZERO: u32 = 0;

    /// `WebGL2RenderingContext.ONE`.
    pub const ONE: u32 = 1;

    /// `WebGL2RenderingContext.SRC_COLOR`.
    pub const SRC_COLOR: u32 = 0x0300;

    /// `WebGL2RenderingContext.ONE_MINUS_SRC_COLOR`.
    pub const ONE_MINUS_SRC_COLOR: u32 = 0x0301;

    /// `WebGL2RenderingContext.SRC_ALPHA`.
    pub const SRC_ALPHA: u32 = 0x0302;

    /// `WebGL2RenderingContext.ONE_MINUS_SRC_ALPHA`.
    pub const ONE_MINUS_SRC_ALPHA: u32 = 0x0303;

    /// `WebGL2RenderingContext.DST_ALPHA`.
    pub const DST_ALPHA: u32 = 0x0304;

    /// `WebGL2RenderingContext.ONE_MINUS_DST_ALPHA`.
    pub const ONE_MINUS_DST_ALPHA: u32 = 0x0305;

    /// `WebGL2RenderingContext.DST_COLOR`.
    pub const DST_COLOR: u32 = 0x0306;

    /// `WebGL2RenderingContext.ONE_MINUS_DST_COLOR`.
    pub const ONE_MINUS_DST_COLOR: u32 = 0x0307;

    /// `WebGL2RenderingContext.SRC_ALPHA_SATURATE`.
    pub const SRC_ALPHA_SATURATE: u32 = 0x0308;

    /// `WebGL2RenderingContext.FUNC_ADD`.
    pub const FUNC_ADD: u32 = 0x8006;

    /// `WebGL2RenderingContext.BLEND_EQUATION`.
    pub const BLEND_EQUATION: u32 = 0x8009;

    /// `WebGL2RenderingContext.BLEND_EQUATION_RGB`.
    pub const BLEND_EQUATION_RGB: u32 = 0x8009;

    /// `WebGL2RenderingContext.BLEND_EQUATION_ALPHA`.
    pub const BLEND_EQUATION_ALPHA: u32 = 0x883D;

    /// `WebGL2RenderingContext.FUNC_SUBTRACT`.
    pub const FUNC_SUBTRACT: u32 = 0x800A;

    /// `WebGL2RenderingContext.FUNC_REVERSE_SUBTRACT`.
    pub const FUNC_REVERSE_SUBTRACT: u32 = 0x800B;

    /// `WebGL2RenderingContext.BLEND_DST_RGB`.
    pub const BLEND_DST_RGB: u32 = 0x80C8;

    /// `WebGL2RenderingContext.BLEND_SRC_RGB`.
    pub const BLEND_SRC_RGB: u32 = 0x80C9;

    /// `WebGL2RenderingContext.BLEND_DST_ALPHA`.
    pub const BLEND_DST_ALPHA: u32 = 0x80CA;

    /// `WebGL2RenderingContext.BLEND_SRC_ALPHA`.
    pub const BLEND_SRC_ALPHA: u32 = 0x80CB;

    /// `WebGL2RenderingContext.CONSTANT_COLOR`.
    pub const CONSTANT_COLOR: u32 = 0x8001;

    /// `WebGL2RenderingContext.ONE_MINUS_CONSTANT_COLOR`.
    pub const ONE_MINUS_CONSTANT_COLOR: u32 = 0x8002;

    /// `WebGL2RenderingContext.CONSTANT_ALPHA`.
    pub const CONSTANT_ALPHA: u32 = 0x8003;

    /// `WebGL2RenderingContext.ONE_MINUS_CONSTANT_ALPHA`.
    pub const ONE_MINUS_CONSTANT_ALPHA: u32 = 0x8004;

    /// `WebGL2RenderingContext.BLEND_COLOR`.
    pub const BLEND_COLOR: u32 = 0x8005;

    /// `WebGL2RenderingContext.ARRAY_BUFFER`.
    pub const ARRAY_BUFFER: u32 = 0x8892;

    /// `WebGL2RenderingContext.ELEMENT_ARRAY_BUFFER`.
    pub const ELEMENT_ARRAY_BUFFER: u32 = 0x8893;

    /// `WebGL2RenderingContext.ARRAY_BUFFER_BINDING`.
    pub const ARRAY_BUFFER_BINDING: u32 = 0x8894;

    /// `WebGL2RenderingContext.ELEMENT_ARRAY_BUFFER_BINDING`.
    pub const ELEMENT_ARRAY_BUFFER_BINDING: u32 = 0x8895;

    /// `WebGL2RenderingContext.STREAM_DRAW`.
    pub const STREAM_DRAW: u32 = 0x88E0;

    /// `WebGL2RenderingContext.STATIC_DRAW`.
    pub const STATIC_DRAW: u32 = 0x88E4;

    /// `WebGL2RenderingContext.DYNAMIC_DRAW`.
    pub const DYNAMIC_DRAW: u32 = 0x88E8;

    /// `WebGL2RenderingContext.BUFFER_SIZE`.
    pub const BUFFER_SIZE: u32 = 0x8764;

    /// `WebGL2RenderingContext.BUFFER_USAGE`.
    pub const BUFFER_USAGE: u32 = 0x8765;

    /// `WebGL2RenderingContext.CURRENT_VERTEX_ATTRIB`.
    pub const CURRENT_VERTEX_ATTRIB: u32 = 0x8626;

    /// `WebGL2RenderingContext.FRONT`.
    pub const FRONT: u32 = 0x0404;

    /// `WebGL2RenderingContext.BACK`.
    pub const BACK: u32 = 0x0405;

    /// `WebGL2RenderingContext.FRONT_AND_BACK`.
    pub const FRONT_AND_BACK: u32 = 0x0408;

    /// `WebGL2RenderingContext.CULL_FACE`.
    pub const CULL_FACE: u32 = 0x0B44;

    /// `WebGL2RenderingContext.BLEND`.
    pub const BLEND: u32 = 0x0BE2;

    /// `WebGL2RenderingContext.DITHER`.
    pub const DITHER: u32 = 0x0BD0;

    /// `WebGL2RenderingContext.STENCIL_TEST`.
    pub const STENCIL_TEST: u32 = 0x0B90;

    /// `WebGL2RenderingContext.DEPTH_TEST`.
    pub const DEPTH_TEST: u32 = 0x0B71;

    /// `WebGL2RenderingContext.SCISSOR_TEST`.
    pub const SCISSOR_TEST: u32 = 0x0C11;

    /// `WebGL2RenderingContext.POLYGON_OFFSET_FILL`.
    pub const POLYGON_OFFSET_FILL: u32 = 0x8037;

    /// `WebGL2RenderingContext.SAMPLE_ALPHA_TO_COVERAGE`.
    pub const SAMPLE_ALPHA_TO_COVERAGE: u32 = 0x809E;

    /// `WebGL2RenderingContext.SAMPLE_COVERAGE`.
    pub const SAMPLE_COVERAGE: u32 = 0x80A0;

    /// `WebGL2RenderingContext.NO_ERROR`.
    pub const NO_ERROR: u32 = 0;

    /// `WebGL2RenderingContext.INVALID_ENUM`.
    pub const INVALID_ENUM: u32 = 0x0500;
}
