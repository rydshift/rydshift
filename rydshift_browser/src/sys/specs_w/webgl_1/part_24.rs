// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.INVALID_VALUE`.
    pub const INVALID_VALUE: u32 = 0x0501;

    /// `WebGLRenderingContext.INVALID_OPERATION`.
    pub const INVALID_OPERATION: u32 = 0x0502;

    /// `WebGLRenderingContext.OUT_OF_MEMORY`.
    pub const OUT_OF_MEMORY: u32 = 0x0505;

    /// `WebGLRenderingContext.CW`.
    pub const CW: u32 = 0x0900;

    /// `WebGLRenderingContext.CCW`.
    pub const CCW: u32 = 0x0901;

    /// `WebGLRenderingContext.LINE_WIDTH`.
    pub const LINE_WIDTH: u32 = 0x0B21;

    /// `WebGLRenderingContext.ALIASED_POINT_SIZE_RANGE`.
    pub const ALIASED_POINT_SIZE_RANGE: u32 = 0x846D;

    /// `WebGLRenderingContext.ALIASED_LINE_WIDTH_RANGE`.
    pub const ALIASED_LINE_WIDTH_RANGE: u32 = 0x846E;

    /// `WebGLRenderingContext.CULL_FACE_MODE`.
    pub const CULL_FACE_MODE: u32 = 0x0B45;

    /// `WebGLRenderingContext.FRONT_FACE`.
    pub const FRONT_FACE: u32 = 0x0B46;

    /// `WebGLRenderingContext.DEPTH_RANGE`.
    pub const DEPTH_RANGE: u32 = 0x0B70;

    /// `WebGLRenderingContext.DEPTH_WRITEMASK`.
    pub const DEPTH_WRITEMASK: u32 = 0x0B72;

    /// `WebGLRenderingContext.DEPTH_CLEAR_VALUE`.
    pub const DEPTH_CLEAR_VALUE: u32 = 0x0B73;

    /// `WebGLRenderingContext.DEPTH_FUNC`.
    pub const DEPTH_FUNC: u32 = 0x0B74;

    /// `WebGLRenderingContext.STENCIL_CLEAR_VALUE`.
    pub const STENCIL_CLEAR_VALUE: u32 = 0x0B91;

    /// `WebGLRenderingContext.STENCIL_FUNC`.
    pub const STENCIL_FUNC: u32 = 0x0B92;

    /// `WebGLRenderingContext.STENCIL_FAIL`.
    pub const STENCIL_FAIL: u32 = 0x0B94;

    /// `WebGLRenderingContext.STENCIL_PASS_DEPTH_FAIL`.
    pub const STENCIL_PASS_DEPTH_FAIL: u32 = 0x0B95;

    /// `WebGLRenderingContext.STENCIL_PASS_DEPTH_PASS`.
    pub const STENCIL_PASS_DEPTH_PASS: u32 = 0x0B96;

    /// `WebGLRenderingContext.STENCIL_REF`.
    pub const STENCIL_REF: u32 = 0x0B97;

    /// `WebGLRenderingContext.STENCIL_VALUE_MASK`.
    pub const STENCIL_VALUE_MASK: u32 = 0x0B93;

    /// `WebGLRenderingContext.STENCIL_WRITEMASK`.
    pub const STENCIL_WRITEMASK: u32 = 0x0B98;

    /// `WebGLRenderingContext.STENCIL_BACK_FUNC`.
    pub const STENCIL_BACK_FUNC: u32 = 0x8800;

    /// `WebGLRenderingContext.STENCIL_BACK_FAIL`.
    pub const STENCIL_BACK_FAIL: u32 = 0x8801;

    /// `WebGLRenderingContext.STENCIL_BACK_PASS_DEPTH_FAIL`.
    pub const STENCIL_BACK_PASS_DEPTH_FAIL: u32 = 0x8802;

    /// `WebGLRenderingContext.STENCIL_BACK_PASS_DEPTH_PASS`.
    pub const STENCIL_BACK_PASS_DEPTH_PASS: u32 = 0x8803;

    /// `WebGLRenderingContext.STENCIL_BACK_REF`.
    pub const STENCIL_BACK_REF: u32 = 0x8CA3;

    /// `WebGLRenderingContext.STENCIL_BACK_VALUE_MASK`.
    pub const STENCIL_BACK_VALUE_MASK: u32 = 0x8CA4;

    /// `WebGLRenderingContext.STENCIL_BACK_WRITEMASK`.
    pub const STENCIL_BACK_WRITEMASK: u32 = 0x8CA5;

    /// `WebGLRenderingContext.VIEWPORT`.
    pub const VIEWPORT: u32 = 0x0BA2;

    /// `WebGLRenderingContext.SCISSOR_BOX`.
    pub const SCISSOR_BOX: u32 = 0x0C10;

    /// `WebGLRenderingContext.COLOR_CLEAR_VALUE`.
    pub const COLOR_CLEAR_VALUE: u32 = 0x0C22;

    /// `WebGLRenderingContext.COLOR_WRITEMASK`.
    pub const COLOR_WRITEMASK: u32 = 0x0C23;

    /// `WebGLRenderingContext.UNPACK_ALIGNMENT`.
    pub const UNPACK_ALIGNMENT: u32 = 0x0CF5;

    /// `WebGLRenderingContext.PACK_ALIGNMENT`.
    pub const PACK_ALIGNMENT: u32 = 0x0D05;

    /// `WebGLRenderingContext.MAX_TEXTURE_SIZE`.
    pub const MAX_TEXTURE_SIZE: u32 = 0x0D33;

    /// `WebGLRenderingContext.MAX_VIEWPORT_DIMS`.
    pub const MAX_VIEWPORT_DIMS: u32 = 0x0D3A;

    /// `WebGLRenderingContext.SUBPIXEL_BITS`.
    pub const SUBPIXEL_BITS: u32 = 0x0D50;

    /// `WebGLRenderingContext.RED_BITS`.
    pub const RED_BITS: u32 = 0x0D52;

    /// `WebGLRenderingContext.GREEN_BITS`.
    pub const GREEN_BITS: u32 = 0x0D53;

    /// `WebGLRenderingContext.BLUE_BITS`.
    pub const BLUE_BITS: u32 = 0x0D54;

    /// `WebGLRenderingContext.ALPHA_BITS`.
    pub const ALPHA_BITS: u32 = 0x0D55;

    /// `WebGLRenderingContext.DEPTH_BITS`.
    pub const DEPTH_BITS: u32 = 0x0D56;

    /// `WebGLRenderingContext.STENCIL_BITS`.
    pub const STENCIL_BITS: u32 = 0x0D57;

    /// `WebGLRenderingContext.POLYGON_OFFSET_UNITS`.
    pub const POLYGON_OFFSET_UNITS: u32 = 0x2A00;

    /// `WebGLRenderingContext.POLYGON_OFFSET_FACTOR`.
    pub const POLYGON_OFFSET_FACTOR: u32 = 0x8038;

    /// `WebGLRenderingContext.TEXTURE_BINDING_2D`.
    pub const TEXTURE_BINDING_2D: u32 = 0x8069;

    /// `WebGLRenderingContext.SAMPLE_BUFFERS`.
    pub const SAMPLE_BUFFERS: u32 = 0x80A8;

    /// `WebGLRenderingContext.SAMPLES`.
    pub const SAMPLES: u32 = 0x80A9;

    /// `WebGLRenderingContext.SAMPLE_COVERAGE_VALUE`.
    pub const SAMPLE_COVERAGE_VALUE: u32 = 0x80AA;

    /// `WebGLRenderingContext.SAMPLE_COVERAGE_INVERT`.
    pub const SAMPLE_COVERAGE_INVERT: u32 = 0x80AB;

    /// `WebGLRenderingContext.COMPRESSED_TEXTURE_FORMATS`.
    pub const COMPRESSED_TEXTURE_FORMATS: u32 = 0x86A3;

    /// `WebGLRenderingContext.DONT_CARE`.
    pub const DONT_CARE: u32 = 0x1100;

    /// `WebGLRenderingContext.FASTEST`.
    pub const FASTEST: u32 = 0x1101;

    /// `WebGLRenderingContext.NICEST`.
    pub const NICEST: u32 = 0x1102;

    /// `WebGLRenderingContext.GENERATE_MIPMAP_HINT`.
    pub const GENERATE_MIPMAP_HINT: u32 = 0x8192;

    /// `WebGLRenderingContext.BYTE`.
    pub const BYTE: u32 = 0x1400;

    /// `WebGLRenderingContext.UNSIGNED_BYTE`.
    pub const UNSIGNED_BYTE: u32 = 0x1401;

    /// `WebGLRenderingContext.SHORT`.
    pub const SHORT: u32 = 0x1402;

    /// `WebGLRenderingContext.UNSIGNED_SHORT`.
    pub const UNSIGNED_SHORT: u32 = 0x1403;
}
