// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.INT`.
    pub const INT: u32 = 0x1404;

    /// `WebGL2RenderingContext.UNSIGNED_INT`.
    pub const UNSIGNED_INT: u32 = 0x1405;

    /// `WebGL2RenderingContext.FLOAT`.
    pub const FLOAT: u32 = 0x1406;

    /// `WebGL2RenderingContext.DEPTH_COMPONENT`.
    pub const DEPTH_COMPONENT: u32 = 0x1902;

    /// `WebGL2RenderingContext.ALPHA`.
    pub const ALPHA: u32 = 0x1906;

    /// `WebGL2RenderingContext.RGB`.
    pub const RGB: u32 = 0x1907;

    /// `WebGL2RenderingContext.RGBA`.
    pub const RGBA: u32 = 0x1908;

    /// `WebGL2RenderingContext.LUMINANCE`.
    pub const LUMINANCE: u32 = 0x1909;

    /// `WebGL2RenderingContext.LUMINANCE_ALPHA`.
    pub const LUMINANCE_ALPHA: u32 = 0x190A;

    /// `WebGL2RenderingContext.UNSIGNED_SHORT_4_4_4_4`.
    pub const UNSIGNED_SHORT_4_4_4_4: u32 = 0x8033;

    /// `WebGL2RenderingContext.UNSIGNED_SHORT_5_5_5_1`.
    pub const UNSIGNED_SHORT_5_5_5_1: u32 = 0x8034;

    /// `WebGL2RenderingContext.UNSIGNED_SHORT_5_6_5`.
    pub const UNSIGNED_SHORT_5_6_5: u32 = 0x8363;

    /// `WebGL2RenderingContext.FRAGMENT_SHADER`.
    pub const FRAGMENT_SHADER: u32 = 0x8B30;

    /// `WebGL2RenderingContext.VERTEX_SHADER`.
    pub const VERTEX_SHADER: u32 = 0x8B31;

    /// `WebGL2RenderingContext.MAX_VERTEX_ATTRIBS`.
    pub const MAX_VERTEX_ATTRIBS: u32 = 0x8869;

    /// `WebGL2RenderingContext.MAX_VERTEX_UNIFORM_VECTORS`.
    pub const MAX_VERTEX_UNIFORM_VECTORS: u32 = 0x8DFB;

    /// `WebGL2RenderingContext.MAX_VARYING_VECTORS`.
    pub const MAX_VARYING_VECTORS: u32 = 0x8DFC;

    /// `WebGL2RenderingContext.MAX_COMBINED_TEXTURE_IMAGE_UNITS`.
    pub const MAX_COMBINED_TEXTURE_IMAGE_UNITS: u32 = 0x8B4D;

    /// `WebGL2RenderingContext.MAX_VERTEX_TEXTURE_IMAGE_UNITS`.
    pub const MAX_VERTEX_TEXTURE_IMAGE_UNITS: u32 = 0x8B4C;

    /// `WebGL2RenderingContext.MAX_TEXTURE_IMAGE_UNITS`.
    pub const MAX_TEXTURE_IMAGE_UNITS: u32 = 0x8872;

    /// `WebGL2RenderingContext.MAX_FRAGMENT_UNIFORM_VECTORS`.
    pub const MAX_FRAGMENT_UNIFORM_VECTORS: u32 = 0x8DFD;

    /// `WebGL2RenderingContext.SHADER_TYPE`.
    pub const SHADER_TYPE: u32 = 0x8B4F;

    /// `WebGL2RenderingContext.DELETE_STATUS`.
    pub const DELETE_STATUS: u32 = 0x8B80;

    /// `WebGL2RenderingContext.LINK_STATUS`.
    pub const LINK_STATUS: u32 = 0x8B82;

    /// `WebGL2RenderingContext.VALIDATE_STATUS`.
    pub const VALIDATE_STATUS: u32 = 0x8B83;

    /// `WebGL2RenderingContext.ATTACHED_SHADERS`.
    pub const ATTACHED_SHADERS: u32 = 0x8B85;

    /// `WebGL2RenderingContext.ACTIVE_UNIFORMS`.
    pub const ACTIVE_UNIFORMS: u32 = 0x8B86;

    /// `WebGL2RenderingContext.ACTIVE_ATTRIBUTES`.
    pub const ACTIVE_ATTRIBUTES: u32 = 0x8B89;

    /// `WebGL2RenderingContext.SHADING_LANGUAGE_VERSION`.
    pub const SHADING_LANGUAGE_VERSION: u32 = 0x8B8C;

    /// `WebGL2RenderingContext.CURRENT_PROGRAM`.
    pub const CURRENT_PROGRAM: u32 = 0x8B8D;

    /// `WebGL2RenderingContext.NEVER`.
    pub const NEVER: u32 = 0x0200;

    /// `WebGL2RenderingContext.LESS`.
    pub const LESS: u32 = 0x0201;

    /// `WebGL2RenderingContext.EQUAL`.
    pub const EQUAL: u32 = 0x0202;

    /// `WebGL2RenderingContext.LEQUAL`.
    pub const LEQUAL: u32 = 0x0203;

    /// `WebGL2RenderingContext.GREATER`.
    pub const GREATER: u32 = 0x0204;

    /// `WebGL2RenderingContext.NOTEQUAL`.
    pub const NOTEQUAL: u32 = 0x0205;

    /// `WebGL2RenderingContext.GEQUAL`.
    pub const GEQUAL: u32 = 0x0206;

    /// `WebGL2RenderingContext.ALWAYS`.
    pub const ALWAYS: u32 = 0x0207;

    /// `WebGL2RenderingContext.KEEP`.
    pub const KEEP: u32 = 0x1E00;

    /// `WebGL2RenderingContext.REPLACE`.
    pub const REPLACE: u32 = 0x1E01;

    /// `WebGL2RenderingContext.INCR`.
    pub const INCR: u32 = 0x1E02;

    /// `WebGL2RenderingContext.DECR`.
    pub const DECR: u32 = 0x1E03;

    /// `WebGL2RenderingContext.INVERT`.
    pub const INVERT: u32 = 0x150A;

    /// `WebGL2RenderingContext.INCR_WRAP`.
    pub const INCR_WRAP: u32 = 0x8507;

    /// `WebGL2RenderingContext.DECR_WRAP`.
    pub const DECR_WRAP: u32 = 0x8508;

    /// `WebGL2RenderingContext.VENDOR`.
    pub const VENDOR: u32 = 0x1F00;

    /// `WebGL2RenderingContext.RENDERER`.
    pub const RENDERER: u32 = 0x1F01;

    /// `WebGL2RenderingContext.VERSION`.
    pub const VERSION: u32 = 0x1F02;

    /// `WebGL2RenderingContext.NEAREST`.
    pub const NEAREST: u32 = 0x2600;

    /// `WebGL2RenderingContext.LINEAR`.
    pub const LINEAR: u32 = 0x2601;

    /// `WebGL2RenderingContext.NEAREST_MIPMAP_NEAREST`.
    pub const NEAREST_MIPMAP_NEAREST: u32 = 0x2700;

    /// `WebGL2RenderingContext.LINEAR_MIPMAP_NEAREST`.
    pub const LINEAR_MIPMAP_NEAREST: u32 = 0x2701;

    /// `WebGL2RenderingContext.NEAREST_MIPMAP_LINEAR`.
    pub const NEAREST_MIPMAP_LINEAR: u32 = 0x2702;

    /// `WebGL2RenderingContext.LINEAR_MIPMAP_LINEAR`.
    pub const LINEAR_MIPMAP_LINEAR: u32 = 0x2703;

    /// `WebGL2RenderingContext.TEXTURE_MAG_FILTER`.
    pub const TEXTURE_MAG_FILTER: u32 = 0x2800;

    /// `WebGL2RenderingContext.TEXTURE_MIN_FILTER`.
    pub const TEXTURE_MIN_FILTER: u32 = 0x2801;

    /// `WebGL2RenderingContext.TEXTURE_WRAP_S`.
    pub const TEXTURE_WRAP_S: u32 = 0x2802;

    /// `WebGL2RenderingContext.TEXTURE_WRAP_T`.
    pub const TEXTURE_WRAP_T: u32 = 0x2803;

    /// `WebGL2RenderingContext.TEXTURE_2D`.
    pub const TEXTURE_2D: u32 = 0x0DE1;

    /// `WebGL2RenderingContext.TEXTURE`.
    pub const TEXTURE: u32 = 0x1702;
}
