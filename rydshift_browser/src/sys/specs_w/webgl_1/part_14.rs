// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.TEXTURE_CUBE_MAP`.
    pub const TEXTURE_CUBE_MAP: u32 = 0x8513;

    /// `WebGLRenderingContext.TEXTURE_BINDING_CUBE_MAP`.
    pub const TEXTURE_BINDING_CUBE_MAP: u32 = 0x8514;

    /// `WebGLRenderingContext.TEXTURE_CUBE_MAP_POSITIVE_X`.
    pub const TEXTURE_CUBE_MAP_POSITIVE_X: u32 = 0x8515;

    /// `WebGLRenderingContext.TEXTURE_CUBE_MAP_NEGATIVE_X`.
    pub const TEXTURE_CUBE_MAP_NEGATIVE_X: u32 = 0x8516;

    /// `WebGLRenderingContext.TEXTURE_CUBE_MAP_POSITIVE_Y`.
    pub const TEXTURE_CUBE_MAP_POSITIVE_Y: u32 = 0x8517;

    /// `WebGLRenderingContext.TEXTURE_CUBE_MAP_NEGATIVE_Y`.
    pub const TEXTURE_CUBE_MAP_NEGATIVE_Y: u32 = 0x8518;

    /// `WebGLRenderingContext.TEXTURE_CUBE_MAP_POSITIVE_Z`.
    pub const TEXTURE_CUBE_MAP_POSITIVE_Z: u32 = 0x8519;

    /// `WebGLRenderingContext.TEXTURE_CUBE_MAP_NEGATIVE_Z`.
    pub const TEXTURE_CUBE_MAP_NEGATIVE_Z: u32 = 0x851A;

    /// `WebGLRenderingContext.MAX_CUBE_MAP_TEXTURE_SIZE`.
    pub const MAX_CUBE_MAP_TEXTURE_SIZE: u32 = 0x851C;

    /// `WebGLRenderingContext.TEXTURE0`.
    pub const TEXTURE0: u32 = 0x84C0;

    /// `WebGLRenderingContext.TEXTURE1`.
    pub const TEXTURE1: u32 = 0x84C1;

    /// `WebGLRenderingContext.TEXTURE2`.
    pub const TEXTURE2: u32 = 0x84C2;

    /// `WebGLRenderingContext.TEXTURE3`.
    pub const TEXTURE3: u32 = 0x84C3;

    /// `WebGLRenderingContext.TEXTURE4`.
    pub const TEXTURE4: u32 = 0x84C4;

    /// `WebGLRenderingContext.TEXTURE5`.
    pub const TEXTURE5: u32 = 0x84C5;

    /// `WebGLRenderingContext.TEXTURE6`.
    pub const TEXTURE6: u32 = 0x84C6;

    /// `WebGLRenderingContext.TEXTURE7`.
    pub const TEXTURE7: u32 = 0x84C7;

    /// `WebGLRenderingContext.TEXTURE8`.
    pub const TEXTURE8: u32 = 0x84C8;

    /// `WebGLRenderingContext.TEXTURE9`.
    pub const TEXTURE9: u32 = 0x84C9;

    /// `WebGLRenderingContext.TEXTURE10`.
    pub const TEXTURE10: u32 = 0x84CA;

    /// `WebGLRenderingContext.TEXTURE11`.
    pub const TEXTURE11: u32 = 0x84CB;

    /// `WebGLRenderingContext.TEXTURE12`.
    pub const TEXTURE12: u32 = 0x84CC;

    /// `WebGLRenderingContext.TEXTURE13`.
    pub const TEXTURE13: u32 = 0x84CD;

    /// `WebGLRenderingContext.TEXTURE14`.
    pub const TEXTURE14: u32 = 0x84CE;

    /// `WebGLRenderingContext.TEXTURE15`.
    pub const TEXTURE15: u32 = 0x84CF;

    /// `WebGLRenderingContext.TEXTURE16`.
    pub const TEXTURE16: u32 = 0x84D0;

    /// `WebGLRenderingContext.TEXTURE17`.
    pub const TEXTURE17: u32 = 0x84D1;

    /// `WebGLRenderingContext.TEXTURE18`.
    pub const TEXTURE18: u32 = 0x84D2;

    /// `WebGLRenderingContext.TEXTURE19`.
    pub const TEXTURE19: u32 = 0x84D3;

    /// `WebGLRenderingContext.TEXTURE20`.
    pub const TEXTURE20: u32 = 0x84D4;

    /// `WebGLRenderingContext.TEXTURE21`.
    pub const TEXTURE21: u32 = 0x84D5;

    /// `WebGLRenderingContext.TEXTURE22`.
    pub const TEXTURE22: u32 = 0x84D6;

    /// `WebGLRenderingContext.TEXTURE23`.
    pub const TEXTURE23: u32 = 0x84D7;

    /// `WebGLRenderingContext.TEXTURE24`.
    pub const TEXTURE24: u32 = 0x84D8;

    /// `WebGLRenderingContext.TEXTURE25`.
    pub const TEXTURE25: u32 = 0x84D9;

    /// `WebGLRenderingContext.TEXTURE26`.
    pub const TEXTURE26: u32 = 0x84DA;

    /// `WebGLRenderingContext.TEXTURE27`.
    pub const TEXTURE27: u32 = 0x84DB;

    /// `WebGLRenderingContext.TEXTURE28`.
    pub const TEXTURE28: u32 = 0x84DC;

    /// `WebGLRenderingContext.TEXTURE29`.
    pub const TEXTURE29: u32 = 0x84DD;

    /// `WebGLRenderingContext.TEXTURE30`.
    pub const TEXTURE30: u32 = 0x84DE;

    /// `WebGLRenderingContext.TEXTURE31`.
    pub const TEXTURE31: u32 = 0x84DF;

    /// `WebGLRenderingContext.ACTIVE_TEXTURE`.
    pub const ACTIVE_TEXTURE: u32 = 0x84E0;

    /// `WebGLRenderingContext.REPEAT`.
    pub const REPEAT: u32 = 0x2901;

    /// `WebGLRenderingContext.CLAMP_TO_EDGE`.
    pub const CLAMP_TO_EDGE: u32 = 0x812F;

    /// `WebGLRenderingContext.MIRRORED_REPEAT`.
    pub const MIRRORED_REPEAT: u32 = 0x8370;

    /// `WebGLRenderingContext.FLOAT_VEC2`.
    pub const FLOAT_VEC2: u32 = 0x8B50;

    /// `WebGLRenderingContext.FLOAT_VEC3`.
    pub const FLOAT_VEC3: u32 = 0x8B51;

    /// `WebGLRenderingContext.FLOAT_VEC4`.
    pub const FLOAT_VEC4: u32 = 0x8B52;

    /// `WebGLRenderingContext.INT_VEC2`.
    pub const INT_VEC2: u32 = 0x8B53;

    /// `WebGLRenderingContext.INT_VEC3`.
    pub const INT_VEC3: u32 = 0x8B54;

    /// `WebGLRenderingContext.INT_VEC4`.
    pub const INT_VEC4: u32 = 0x8B55;

    /// `WebGLRenderingContext.BOOL`.
    pub const BOOL: u32 = 0x8B56;

    /// `WebGLRenderingContext.BOOL_VEC2`.
    pub const BOOL_VEC2: u32 = 0x8B57;

    /// `WebGLRenderingContext.BOOL_VEC3`.
    pub const BOOL_VEC3: u32 = 0x8B58;

    /// `WebGLRenderingContext.BOOL_VEC4`.
    pub const BOOL_VEC4: u32 = 0x8B59;

    /// `WebGLRenderingContext.FLOAT_MAT2`.
    pub const FLOAT_MAT2: u32 = 0x8B5A;

    /// `WebGLRenderingContext.FLOAT_MAT3`.
    pub const FLOAT_MAT3: u32 = 0x8B5B;

    /// `WebGLRenderingContext.FLOAT_MAT4`.
    pub const FLOAT_MAT4: u32 = 0x8B5C;

    /// `WebGLRenderingContext.SAMPLER_2D`.
    pub const SAMPLER_2D: u32 = 0x8B5E;

    /// `WebGLRenderingContext.SAMPLER_CUBE`.
    pub const SAMPLER_CUBE: u32 = 0x8B60;
}
