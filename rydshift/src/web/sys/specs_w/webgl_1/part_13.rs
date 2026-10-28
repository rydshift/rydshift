// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.INT`.
    pub const INT: u32 = 0x1404;

    /// `WebGLRenderingContext.UNSIGNED_INT`.
    pub const UNSIGNED_INT: u32 = 0x1405;

    /// `WebGLRenderingContext.FLOAT`.
    pub const FLOAT: u32 = 0x1406;

    /// `WebGLRenderingContext.DEPTH_COMPONENT`.
    pub const DEPTH_COMPONENT: u32 = 0x1902;

    /// `WebGLRenderingContext.ALPHA`.
    pub const ALPHA: u32 = 0x1906;

    /// `WebGLRenderingContext.RGB`.
    pub const RGB: u32 = 0x1907;

    /// `WebGLRenderingContext.RGBA`.
    pub const RGBA: u32 = 0x1908;

    /// `WebGLRenderingContext.LUMINANCE`.
    pub const LUMINANCE: u32 = 0x1909;

    /// `WebGLRenderingContext.LUMINANCE_ALPHA`.
    pub const LUMINANCE_ALPHA: u32 = 0x190A;

    /// `WebGLRenderingContext.UNSIGNED_SHORT_4_4_4_4`.
    pub const UNSIGNED_SHORT_4_4_4_4: u32 = 0x8033;

    /// `WebGLRenderingContext.UNSIGNED_SHORT_5_5_5_1`.
    pub const UNSIGNED_SHORT_5_5_5_1: u32 = 0x8034;

    /// `WebGLRenderingContext.UNSIGNED_SHORT_5_6_5`.
    pub const UNSIGNED_SHORT_5_6_5: u32 = 0x8363;

    /// `WebGLRenderingContext.FRAGMENT_SHADER`.
    pub const FRAGMENT_SHADER: u32 = 0x8B30;

    /// `WebGLRenderingContext.VERTEX_SHADER`.
    pub const VERTEX_SHADER: u32 = 0x8B31;

    /// `WebGLRenderingContext.MAX_VERTEX_ATTRIBS`.
    pub const MAX_VERTEX_ATTRIBS: u32 = 0x8869;

    /// `WebGLRenderingContext.MAX_VERTEX_UNIFORM_VECTORS`.
    pub const MAX_VERTEX_UNIFORM_VECTORS: u32 = 0x8DFB;

    /// `WebGLRenderingContext.MAX_VARYING_VECTORS`.
    pub const MAX_VARYING_VECTORS: u32 = 0x8DFC;

    /// `WebGLRenderingContext.MAX_COMBINED_TEXTURE_IMAGE_UNITS`.
    pub const MAX_COMBINED_TEXTURE_IMAGE_UNITS: u32 = 0x8B4D;

    /// `WebGLRenderingContext.MAX_VERTEX_TEXTURE_IMAGE_UNITS`.
    pub const MAX_VERTEX_TEXTURE_IMAGE_UNITS: u32 = 0x8B4C;

    /// `WebGLRenderingContext.MAX_TEXTURE_IMAGE_UNITS`.
    pub const MAX_TEXTURE_IMAGE_UNITS: u32 = 0x8872;

    /// `WebGLRenderingContext.MAX_FRAGMENT_UNIFORM_VECTORS`.
    pub const MAX_FRAGMENT_UNIFORM_VECTORS: u32 = 0x8DFD;

    /// `WebGLRenderingContext.SHADER_TYPE`.
    pub const SHADER_TYPE: u32 = 0x8B4F;

    /// `WebGLRenderingContext.DELETE_STATUS`.
    pub const DELETE_STATUS: u32 = 0x8B80;

    /// `WebGLRenderingContext.LINK_STATUS`.
    pub const LINK_STATUS: u32 = 0x8B82;

    /// `WebGLRenderingContext.VALIDATE_STATUS`.
    pub const VALIDATE_STATUS: u32 = 0x8B83;

    /// `WebGLRenderingContext.ATTACHED_SHADERS`.
    pub const ATTACHED_SHADERS: u32 = 0x8B85;

    /// `WebGLRenderingContext.ACTIVE_UNIFORMS`.
    pub const ACTIVE_UNIFORMS: u32 = 0x8B86;

    /// `WebGLRenderingContext.ACTIVE_ATTRIBUTES`.
    pub const ACTIVE_ATTRIBUTES: u32 = 0x8B89;

    /// `WebGLRenderingContext.SHADING_LANGUAGE_VERSION`.
    pub const SHADING_LANGUAGE_VERSION: u32 = 0x8B8C;

    /// `WebGLRenderingContext.CURRENT_PROGRAM`.
    pub const CURRENT_PROGRAM: u32 = 0x8B8D;

    /// `WebGLRenderingContext.NEVER`.
    pub const NEVER: u32 = 0x0200;

    /// `WebGLRenderingContext.LESS`.
    pub const LESS: u32 = 0x0201;

    /// `WebGLRenderingContext.EQUAL`.
    pub const EQUAL: u32 = 0x0202;

    /// `WebGLRenderingContext.LEQUAL`.
    pub const LEQUAL: u32 = 0x0203;

    /// `WebGLRenderingContext.GREATER`.
    pub const GREATER: u32 = 0x0204;

    /// `WebGLRenderingContext.NOTEQUAL`.
    pub const NOTEQUAL: u32 = 0x0205;

    /// `WebGLRenderingContext.GEQUAL`.
    pub const GEQUAL: u32 = 0x0206;

    /// `WebGLRenderingContext.ALWAYS`.
    pub const ALWAYS: u32 = 0x0207;

    /// `WebGLRenderingContext.KEEP`.
    pub const KEEP: u32 = 0x1E00;

    /// `WebGLRenderingContext.REPLACE`.
    pub const REPLACE: u32 = 0x1E01;

    /// `WebGLRenderingContext.INCR`.
    pub const INCR: u32 = 0x1E02;

    /// `WebGLRenderingContext.DECR`.
    pub const DECR: u32 = 0x1E03;

    /// `WebGLRenderingContext.INVERT`.
    pub const INVERT: u32 = 0x150A;

    /// `WebGLRenderingContext.INCR_WRAP`.
    pub const INCR_WRAP: u32 = 0x8507;

    /// `WebGLRenderingContext.DECR_WRAP`.
    pub const DECR_WRAP: u32 = 0x8508;

    /// `WebGLRenderingContext.VENDOR`.
    pub const VENDOR: u32 = 0x1F00;

    /// `WebGLRenderingContext.RENDERER`.
    pub const RENDERER: u32 = 0x1F01;

    /// `WebGLRenderingContext.VERSION`.
    pub const VERSION: u32 = 0x1F02;

    /// `WebGLRenderingContext.NEAREST`.
    pub const NEAREST: u32 = 0x2600;

    /// `WebGLRenderingContext.LINEAR`.
    pub const LINEAR: u32 = 0x2601;

    /// `WebGLRenderingContext.NEAREST_MIPMAP_NEAREST`.
    pub const NEAREST_MIPMAP_NEAREST: u32 = 0x2700;

    /// `WebGLRenderingContext.LINEAR_MIPMAP_NEAREST`.
    pub const LINEAR_MIPMAP_NEAREST: u32 = 0x2701;

    /// `WebGLRenderingContext.NEAREST_MIPMAP_LINEAR`.
    pub const NEAREST_MIPMAP_LINEAR: u32 = 0x2702;

    /// `WebGLRenderingContext.LINEAR_MIPMAP_LINEAR`.
    pub const LINEAR_MIPMAP_LINEAR: u32 = 0x2703;

    /// `WebGLRenderingContext.TEXTURE_MAG_FILTER`.
    pub const TEXTURE_MAG_FILTER: u32 = 0x2800;

    /// `WebGLRenderingContext.TEXTURE_MIN_FILTER`.
    pub const TEXTURE_MIN_FILTER: u32 = 0x2801;

    /// `WebGLRenderingContext.TEXTURE_WRAP_S`.
    pub const TEXTURE_WRAP_S: u32 = 0x2802;

    /// `WebGLRenderingContext.TEXTURE_WRAP_T`.
    pub const TEXTURE_WRAP_T: u32 = 0x2803;

    /// `WebGLRenderingContext.TEXTURE_2D`.
    pub const TEXTURE_2D: u32 = 0x0DE1;

    /// `WebGLRenderingContext.TEXTURE`.
    pub const TEXTURE: u32 = 0x1702;
}
