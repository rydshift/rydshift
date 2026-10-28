// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.READ_BUFFER`.
    pub const READ_BUFFER: u32 = 0x0C02;

    /// `WebGL2RenderingContext.UNPACK_ROW_LENGTH`.
    pub const UNPACK_ROW_LENGTH: u32 = 0x0CF2;

    /// `WebGL2RenderingContext.UNPACK_SKIP_ROWS`.
    pub const UNPACK_SKIP_ROWS: u32 = 0x0CF3;

    /// `WebGL2RenderingContext.UNPACK_SKIP_PIXELS`.
    pub const UNPACK_SKIP_PIXELS: u32 = 0x0CF4;

    /// `WebGL2RenderingContext.PACK_ROW_LENGTH`.
    pub const PACK_ROW_LENGTH: u32 = 0x0D02;

    /// `WebGL2RenderingContext.PACK_SKIP_ROWS`.
    pub const PACK_SKIP_ROWS: u32 = 0x0D03;

    /// `WebGL2RenderingContext.PACK_SKIP_PIXELS`.
    pub const PACK_SKIP_PIXELS: u32 = 0x0D04;

    /// `WebGL2RenderingContext.COLOR`.
    pub const COLOR: u32 = 0x1800;

    /// `WebGL2RenderingContext.DEPTH`.
    pub const DEPTH: u32 = 0x1801;

    /// `WebGL2RenderingContext.STENCIL`.
    pub const STENCIL: u32 = 0x1802;

    /// `WebGL2RenderingContext.RED`.
    pub const RED: u32 = 0x1903;

    /// `WebGL2RenderingContext.RGB8`.
    pub const RGB8: u32 = 0x8051;

    /// `WebGL2RenderingContext.RGB10_A2`.
    pub const RGB10_A2: u32 = 0x8059;

    /// `WebGL2RenderingContext.TEXTURE_BINDING_3D`.
    pub const TEXTURE_BINDING_3D: u32 = 0x806A;

    /// `WebGL2RenderingContext.UNPACK_SKIP_IMAGES`.
    pub const UNPACK_SKIP_IMAGES: u32 = 0x806D;

    /// `WebGL2RenderingContext.UNPACK_IMAGE_HEIGHT`.
    pub const UNPACK_IMAGE_HEIGHT: u32 = 0x806E;

    /// `WebGL2RenderingContext.TEXTURE_3D`.
    pub const TEXTURE_3D: u32 = 0x806F;

    /// `WebGL2RenderingContext.TEXTURE_WRAP_R`.
    pub const TEXTURE_WRAP_R: u32 = 0x8072;

    /// `WebGL2RenderingContext.MAX_3D_TEXTURE_SIZE`.
    pub const MAX_3D_TEXTURE_SIZE: u32 = 0x8073;

    /// `WebGL2RenderingContext.UNSIGNED_INT_2_10_10_10_REV`.
    pub const UNSIGNED_INT_2_10_10_10_REV: u32 = 0x8368;

    /// `WebGL2RenderingContext.MAX_ELEMENTS_VERTICES`.
    pub const MAX_ELEMENTS_VERTICES: u32 = 0x80E8;

    /// `WebGL2RenderingContext.MAX_ELEMENTS_INDICES`.
    pub const MAX_ELEMENTS_INDICES: u32 = 0x80E9;

    /// `WebGL2RenderingContext.TEXTURE_MIN_LOD`.
    pub const TEXTURE_MIN_LOD: u32 = 0x813A;

    /// `WebGL2RenderingContext.TEXTURE_MAX_LOD`.
    pub const TEXTURE_MAX_LOD: u32 = 0x813B;

    /// `WebGL2RenderingContext.TEXTURE_BASE_LEVEL`.
    pub const TEXTURE_BASE_LEVEL: u32 = 0x813C;

    /// `WebGL2RenderingContext.TEXTURE_MAX_LEVEL`.
    pub const TEXTURE_MAX_LEVEL: u32 = 0x813D;

    /// `WebGL2RenderingContext.MIN`.
    pub const MIN: u32 = 0x8007;

    /// `WebGL2RenderingContext.MAX`.
    pub const MAX: u32 = 0x8008;

    /// `WebGL2RenderingContext.DEPTH_COMPONENT24`.
    pub const DEPTH_COMPONENT24: u32 = 0x81A6;

    /// `WebGL2RenderingContext.MAX_TEXTURE_LOD_BIAS`.
    pub const MAX_TEXTURE_LOD_BIAS: u32 = 0x84FD;

    /// `WebGL2RenderingContext.TEXTURE_COMPARE_MODE`.
    pub const TEXTURE_COMPARE_MODE: u32 = 0x884C;

    /// `WebGL2RenderingContext.TEXTURE_COMPARE_FUNC`.
    pub const TEXTURE_COMPARE_FUNC: u32 = 0x884D;

    /// `WebGL2RenderingContext.CURRENT_QUERY`.
    pub const CURRENT_QUERY: u32 = 0x8865;

    /// `WebGL2RenderingContext.QUERY_RESULT`.
    pub const QUERY_RESULT: u32 = 0x8866;

    /// `WebGL2RenderingContext.QUERY_RESULT_AVAILABLE`.
    pub const QUERY_RESULT_AVAILABLE: u32 = 0x8867;

    /// `WebGL2RenderingContext.STREAM_READ`.
    pub const STREAM_READ: u32 = 0x88E1;

    /// `WebGL2RenderingContext.STREAM_COPY`.
    pub const STREAM_COPY: u32 = 0x88E2;

    /// `WebGL2RenderingContext.STATIC_READ`.
    pub const STATIC_READ: u32 = 0x88E5;

    /// `WebGL2RenderingContext.STATIC_COPY`.
    pub const STATIC_COPY: u32 = 0x88E6;

    /// `WebGL2RenderingContext.DYNAMIC_READ`.
    pub const DYNAMIC_READ: u32 = 0x88E9;

    /// `WebGL2RenderingContext.DYNAMIC_COPY`.
    pub const DYNAMIC_COPY: u32 = 0x88EA;

    /// `WebGL2RenderingContext.MAX_DRAW_BUFFERS`.
    pub const MAX_DRAW_BUFFERS: u32 = 0x8824;

    /// `WebGL2RenderingContext.DRAW_BUFFER0`.
    pub const DRAW_BUFFER0: u32 = 0x8825;

    /// `WebGL2RenderingContext.DRAW_BUFFER1`.
    pub const DRAW_BUFFER1: u32 = 0x8826;

    /// `WebGL2RenderingContext.DRAW_BUFFER2`.
    pub const DRAW_BUFFER2: u32 = 0x8827;

    /// `WebGL2RenderingContext.DRAW_BUFFER3`.
    pub const DRAW_BUFFER3: u32 = 0x8828;

    /// `WebGL2RenderingContext.DRAW_BUFFER4`.
    pub const DRAW_BUFFER4: u32 = 0x8829;

    /// `WebGL2RenderingContext.DRAW_BUFFER5`.
    pub const DRAW_BUFFER5: u32 = 0x882A;

    /// `WebGL2RenderingContext.DRAW_BUFFER6`.
    pub const DRAW_BUFFER6: u32 = 0x882B;

    /// `WebGL2RenderingContext.DRAW_BUFFER7`.
    pub const DRAW_BUFFER7: u32 = 0x882C;

    /// `WebGL2RenderingContext.DRAW_BUFFER8`.
    pub const DRAW_BUFFER8: u32 = 0x882D;

    /// `WebGL2RenderingContext.DRAW_BUFFER9`.
    pub const DRAW_BUFFER9: u32 = 0x882E;

    /// `WebGL2RenderingContext.DRAW_BUFFER10`.
    pub const DRAW_BUFFER10: u32 = 0x882F;

    /// `WebGL2RenderingContext.DRAW_BUFFER11`.
    pub const DRAW_BUFFER11: u32 = 0x8830;

    /// `WebGL2RenderingContext.DRAW_BUFFER12`.
    pub const DRAW_BUFFER12: u32 = 0x8831;

    /// `WebGL2RenderingContext.DRAW_BUFFER13`.
    pub const DRAW_BUFFER13: u32 = 0x8832;

    /// `WebGL2RenderingContext.DRAW_BUFFER14`.
    pub const DRAW_BUFFER14: u32 = 0x8833;

    /// `WebGL2RenderingContext.DRAW_BUFFER15`.
    pub const DRAW_BUFFER15: u32 = 0x8834;

    /// `WebGL2RenderingContext.MAX_FRAGMENT_UNIFORM_COMPONENTS`.
    pub const MAX_FRAGMENT_UNIFORM_COMPONENTS: u32 = 0x8B49;

    /// `WebGL2RenderingContext.MAX_VERTEX_UNIFORM_COMPONENTS`.
    pub const MAX_VERTEX_UNIFORM_COMPONENTS: u32 = 0x8B4A;
}
