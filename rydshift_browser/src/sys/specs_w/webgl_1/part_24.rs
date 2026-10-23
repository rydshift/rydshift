// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.INVALID_VALUE`.
    pub const INVALID_VALUE: u32 = 0x0501;

    /// `WebGL2RenderingContext.INVALID_OPERATION`.
    pub const INVALID_OPERATION: u32 = 0x0502;

    /// `WebGL2RenderingContext.OUT_OF_MEMORY`.
    pub const OUT_OF_MEMORY: u32 = 0x0505;

    /// `WebGL2RenderingContext.CW`.
    pub const CW: u32 = 0x0900;

    /// `WebGL2RenderingContext.CCW`.
    pub const CCW: u32 = 0x0901;

    /// `WebGL2RenderingContext.LINE_WIDTH`.
    pub const LINE_WIDTH: u32 = 0x0B21;

    /// `WebGL2RenderingContext.ALIASED_POINT_SIZE_RANGE`.
    pub const ALIASED_POINT_SIZE_RANGE: u32 = 0x846D;

    /// `WebGL2RenderingContext.ALIASED_LINE_WIDTH_RANGE`.
    pub const ALIASED_LINE_WIDTH_RANGE: u32 = 0x846E;

    /// `WebGL2RenderingContext.CULL_FACE_MODE`.
    pub const CULL_FACE_MODE: u32 = 0x0B45;

    /// `WebGL2RenderingContext.FRONT_FACE`.
    pub const FRONT_FACE: u32 = 0x0B46;

    /// `WebGL2RenderingContext.DEPTH_RANGE`.
    pub const DEPTH_RANGE: u32 = 0x0B70;

    /// `WebGL2RenderingContext.DEPTH_WRITEMASK`.
    pub const DEPTH_WRITEMASK: u32 = 0x0B72;

    /// `WebGL2RenderingContext.DEPTH_CLEAR_VALUE`.
    pub const DEPTH_CLEAR_VALUE: u32 = 0x0B73;

    /// `WebGL2RenderingContext.DEPTH_FUNC`.
    pub const DEPTH_FUNC: u32 = 0x0B74;

    /// `WebGL2RenderingContext.STENCIL_CLEAR_VALUE`.
    pub const STENCIL_CLEAR_VALUE: u32 = 0x0B91;

    /// `WebGL2RenderingContext.STENCIL_FUNC`.
    pub const STENCIL_FUNC: u32 = 0x0B92;

    /// `WebGL2RenderingContext.STENCIL_FAIL`.
    pub const STENCIL_FAIL: u32 = 0x0B94;

    /// `WebGL2RenderingContext.STENCIL_PASS_DEPTH_FAIL`.
    pub const STENCIL_PASS_DEPTH_FAIL: u32 = 0x0B95;

    /// `WebGL2RenderingContext.STENCIL_PASS_DEPTH_PASS`.
    pub const STENCIL_PASS_DEPTH_PASS: u32 = 0x0B96;

    /// `WebGL2RenderingContext.STENCIL_REF`.
    pub const STENCIL_REF: u32 = 0x0B97;

    /// `WebGL2RenderingContext.STENCIL_VALUE_MASK`.
    pub const STENCIL_VALUE_MASK: u32 = 0x0B93;

    /// `WebGL2RenderingContext.STENCIL_WRITEMASK`.
    pub const STENCIL_WRITEMASK: u32 = 0x0B98;

    /// `WebGL2RenderingContext.STENCIL_BACK_FUNC`.
    pub const STENCIL_BACK_FUNC: u32 = 0x8800;

    /// `WebGL2RenderingContext.STENCIL_BACK_FAIL`.
    pub const STENCIL_BACK_FAIL: u32 = 0x8801;

    /// `WebGL2RenderingContext.STENCIL_BACK_PASS_DEPTH_FAIL`.
    pub const STENCIL_BACK_PASS_DEPTH_FAIL: u32 = 0x8802;

    /// `WebGL2RenderingContext.STENCIL_BACK_PASS_DEPTH_PASS`.
    pub const STENCIL_BACK_PASS_DEPTH_PASS: u32 = 0x8803;

    /// `WebGL2RenderingContext.STENCIL_BACK_REF`.
    pub const STENCIL_BACK_REF: u32 = 0x8CA3;

    /// `WebGL2RenderingContext.STENCIL_BACK_VALUE_MASK`.
    pub const STENCIL_BACK_VALUE_MASK: u32 = 0x8CA4;

    /// `WebGL2RenderingContext.STENCIL_BACK_WRITEMASK`.
    pub const STENCIL_BACK_WRITEMASK: u32 = 0x8CA5;

    /// `WebGL2RenderingContext.VIEWPORT`.
    pub const VIEWPORT: u32 = 0x0BA2;

    /// `WebGL2RenderingContext.SCISSOR_BOX`.
    pub const SCISSOR_BOX: u32 = 0x0C10;

    /// `WebGL2RenderingContext.COLOR_CLEAR_VALUE`.
    pub const COLOR_CLEAR_VALUE: u32 = 0x0C22;

    /// `WebGL2RenderingContext.COLOR_WRITEMASK`.
    pub const COLOR_WRITEMASK: u32 = 0x0C23;

    /// `WebGL2RenderingContext.UNPACK_ALIGNMENT`.
    pub const UNPACK_ALIGNMENT: u32 = 0x0CF5;

    /// `WebGL2RenderingContext.PACK_ALIGNMENT`.
    pub const PACK_ALIGNMENT: u32 = 0x0D05;

    /// `WebGL2RenderingContext.MAX_TEXTURE_SIZE`.
    pub const MAX_TEXTURE_SIZE: u32 = 0x0D33;

    /// `WebGL2RenderingContext.MAX_VIEWPORT_DIMS`.
    pub const MAX_VIEWPORT_DIMS: u32 = 0x0D3A;

    /// `WebGL2RenderingContext.SUBPIXEL_BITS`.
    pub const SUBPIXEL_BITS: u32 = 0x0D50;

    /// `WebGL2RenderingContext.RED_BITS`.
    pub const RED_BITS: u32 = 0x0D52;

    /// `WebGL2RenderingContext.GREEN_BITS`.
    pub const GREEN_BITS: u32 = 0x0D53;

    /// `WebGL2RenderingContext.BLUE_BITS`.
    pub const BLUE_BITS: u32 = 0x0D54;

    /// `WebGL2RenderingContext.ALPHA_BITS`.
    pub const ALPHA_BITS: u32 = 0x0D55;

    /// `WebGL2RenderingContext.DEPTH_BITS`.
    pub const DEPTH_BITS: u32 = 0x0D56;

    /// `WebGL2RenderingContext.STENCIL_BITS`.
    pub const STENCIL_BITS: u32 = 0x0D57;

    /// `WebGL2RenderingContext.POLYGON_OFFSET_UNITS`.
    pub const POLYGON_OFFSET_UNITS: u32 = 0x2A00;

    /// `WebGL2RenderingContext.POLYGON_OFFSET_FACTOR`.
    pub const POLYGON_OFFSET_FACTOR: u32 = 0x8038;

    /// `WebGL2RenderingContext.TEXTURE_BINDING_2D`.
    pub const TEXTURE_BINDING_2D: u32 = 0x8069;

    /// `WebGL2RenderingContext.SAMPLE_BUFFERS`.
    pub const SAMPLE_BUFFERS: u32 = 0x80A8;

    /// `WebGL2RenderingContext.SAMPLES`.
    pub const SAMPLES: u32 = 0x80A9;

    /// `WebGL2RenderingContext.SAMPLE_COVERAGE_VALUE`.
    pub const SAMPLE_COVERAGE_VALUE: u32 = 0x80AA;

    /// `WebGL2RenderingContext.SAMPLE_COVERAGE_INVERT`.
    pub const SAMPLE_COVERAGE_INVERT: u32 = 0x80AB;

    /// `WebGL2RenderingContext.COMPRESSED_TEXTURE_FORMATS`.
    pub const COMPRESSED_TEXTURE_FORMATS: u32 = 0x86A3;

    /// `WebGL2RenderingContext.DONT_CARE`.
    pub const DONT_CARE: u32 = 0x1100;

    /// `WebGL2RenderingContext.FASTEST`.
    pub const FASTEST: u32 = 0x1101;

    /// `WebGL2RenderingContext.NICEST`.
    pub const NICEST: u32 = 0x1102;

    /// `WebGL2RenderingContext.GENERATE_MIPMAP_HINT`.
    pub const GENERATE_MIPMAP_HINT: u32 = 0x8192;

    /// `WebGL2RenderingContext.BYTE`.
    pub const BYTE: u32 = 0x1400;

    /// `WebGL2RenderingContext.UNSIGNED_BYTE`.
    pub const UNSIGNED_BYTE: u32 = 0x1401;

    /// `WebGL2RenderingContext.SHORT`.
    pub const SHORT: u32 = 0x1402;

    /// `WebGL2RenderingContext.UNSIGNED_SHORT`.
    pub const UNSIGNED_SHORT: u32 = 0x1403;
}
