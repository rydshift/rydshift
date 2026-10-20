// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.TEXTURE_CUBE_MAP`.
    pub const TEXTURE_CUBE_MAP: u32 = 0x8513;

    /// `WebGL2RenderingContext.TEXTURE_BINDING_CUBE_MAP`.
    pub const TEXTURE_BINDING_CUBE_MAP: u32 = 0x8514;

    /// `WebGL2RenderingContext.TEXTURE_CUBE_MAP_POSITIVE_X`.
    pub const TEXTURE_CUBE_MAP_POSITIVE_X: u32 = 0x8515;

    /// `WebGL2RenderingContext.TEXTURE_CUBE_MAP_NEGATIVE_X`.
    pub const TEXTURE_CUBE_MAP_NEGATIVE_X: u32 = 0x8516;

    /// `WebGL2RenderingContext.TEXTURE_CUBE_MAP_POSITIVE_Y`.
    pub const TEXTURE_CUBE_MAP_POSITIVE_Y: u32 = 0x8517;

    /// `WebGL2RenderingContext.TEXTURE_CUBE_MAP_NEGATIVE_Y`.
    pub const TEXTURE_CUBE_MAP_NEGATIVE_Y: u32 = 0x8518;

    /// `WebGL2RenderingContext.TEXTURE_CUBE_MAP_POSITIVE_Z`.
    pub const TEXTURE_CUBE_MAP_POSITIVE_Z: u32 = 0x8519;

    /// `WebGL2RenderingContext.TEXTURE_CUBE_MAP_NEGATIVE_Z`.
    pub const TEXTURE_CUBE_MAP_NEGATIVE_Z: u32 = 0x851A;

    /// `WebGL2RenderingContext.MAX_CUBE_MAP_TEXTURE_SIZE`.
    pub const MAX_CUBE_MAP_TEXTURE_SIZE: u32 = 0x851C;

    /// `WebGL2RenderingContext.TEXTURE0`.
    pub const TEXTURE0: u32 = 0x84C0;

    /// `WebGL2RenderingContext.TEXTURE1`.
    pub const TEXTURE1: u32 = 0x84C1;

    /// `WebGL2RenderingContext.TEXTURE2`.
    pub const TEXTURE2: u32 = 0x84C2;

    /// `WebGL2RenderingContext.TEXTURE3`.
    pub const TEXTURE3: u32 = 0x84C3;

    /// `WebGL2RenderingContext.TEXTURE4`.
    pub const TEXTURE4: u32 = 0x84C4;

    /// `WebGL2RenderingContext.TEXTURE5`.
    pub const TEXTURE5: u32 = 0x84C5;

    /// `WebGL2RenderingContext.TEXTURE6`.
    pub const TEXTURE6: u32 = 0x84C6;

    /// `WebGL2RenderingContext.TEXTURE7`.
    pub const TEXTURE7: u32 = 0x84C7;

    /// `WebGL2RenderingContext.TEXTURE8`.
    pub const TEXTURE8: u32 = 0x84C8;

    /// `WebGL2RenderingContext.TEXTURE9`.
    pub const TEXTURE9: u32 = 0x84C9;

    /// `WebGL2RenderingContext.TEXTURE10`.
    pub const TEXTURE10: u32 = 0x84CA;

    /// `WebGL2RenderingContext.TEXTURE11`.
    pub const TEXTURE11: u32 = 0x84CB;

    /// `WebGL2RenderingContext.TEXTURE12`.
    pub const TEXTURE12: u32 = 0x84CC;

    /// `WebGL2RenderingContext.TEXTURE13`.
    pub const TEXTURE13: u32 = 0x84CD;

    /// `WebGL2RenderingContext.TEXTURE14`.
    pub const TEXTURE14: u32 = 0x84CE;

    /// `WebGL2RenderingContext.TEXTURE15`.
    pub const TEXTURE15: u32 = 0x84CF;

    /// `WebGL2RenderingContext.TEXTURE16`.
    pub const TEXTURE16: u32 = 0x84D0;

    /// `WebGL2RenderingContext.TEXTURE17`.
    pub const TEXTURE17: u32 = 0x84D1;

    /// `WebGL2RenderingContext.TEXTURE18`.
    pub const TEXTURE18: u32 = 0x84D2;

    /// `WebGL2RenderingContext.TEXTURE19`.
    pub const TEXTURE19: u32 = 0x84D3;

    /// `WebGL2RenderingContext.TEXTURE20`.
    pub const TEXTURE20: u32 = 0x84D4;

    /// `WebGL2RenderingContext.TEXTURE21`.
    pub const TEXTURE21: u32 = 0x84D5;

    /// `WebGL2RenderingContext.TEXTURE22`.
    pub const TEXTURE22: u32 = 0x84D6;

    /// `WebGL2RenderingContext.TEXTURE23`.
    pub const TEXTURE23: u32 = 0x84D7;

    /// `WebGL2RenderingContext.TEXTURE24`.
    pub const TEXTURE24: u32 = 0x84D8;

    /// `WebGL2RenderingContext.TEXTURE25`.
    pub const TEXTURE25: u32 = 0x84D9;

    /// `WebGL2RenderingContext.TEXTURE26`.
    pub const TEXTURE26: u32 = 0x84DA;

    /// `WebGL2RenderingContext.TEXTURE27`.
    pub const TEXTURE27: u32 = 0x84DB;

    /// `WebGL2RenderingContext.TEXTURE28`.
    pub const TEXTURE28: u32 = 0x84DC;

    /// `WebGL2RenderingContext.TEXTURE29`.
    pub const TEXTURE29: u32 = 0x84DD;

    /// `WebGL2RenderingContext.TEXTURE30`.
    pub const TEXTURE30: u32 = 0x84DE;

    /// `WebGL2RenderingContext.TEXTURE31`.
    pub const TEXTURE31: u32 = 0x84DF;

    /// `WebGL2RenderingContext.ACTIVE_TEXTURE`.
    pub const ACTIVE_TEXTURE: u32 = 0x84E0;

    /// `WebGL2RenderingContext.REPEAT`.
    pub const REPEAT: u32 = 0x2901;

    /// `WebGL2RenderingContext.CLAMP_TO_EDGE`.
    pub const CLAMP_TO_EDGE: u32 = 0x812F;

    /// `WebGL2RenderingContext.MIRRORED_REPEAT`.
    pub const MIRRORED_REPEAT: u32 = 0x8370;

    /// `WebGL2RenderingContext.FLOAT_VEC2`.
    pub const FLOAT_VEC2: u32 = 0x8B50;

    /// `WebGL2RenderingContext.FLOAT_VEC3`.
    pub const FLOAT_VEC3: u32 = 0x8B51;

    /// `WebGL2RenderingContext.FLOAT_VEC4`.
    pub const FLOAT_VEC4: u32 = 0x8B52;

    /// `WebGL2RenderingContext.INT_VEC2`.
    pub const INT_VEC2: u32 = 0x8B53;

    /// `WebGL2RenderingContext.INT_VEC3`.
    pub const INT_VEC3: u32 = 0x8B54;

    /// `WebGL2RenderingContext.INT_VEC4`.
    pub const INT_VEC4: u32 = 0x8B55;

    /// `WebGL2RenderingContext.BOOL`.
    pub const BOOL: u32 = 0x8B56;

    /// `WebGL2RenderingContext.BOOL_VEC2`.
    pub const BOOL_VEC2: u32 = 0x8B57;

    /// `WebGL2RenderingContext.BOOL_VEC3`.
    pub const BOOL_VEC3: u32 = 0x8B58;

    /// `WebGL2RenderingContext.BOOL_VEC4`.
    pub const BOOL_VEC4: u32 = 0x8B59;

    /// `WebGL2RenderingContext.FLOAT_MAT2`.
    pub const FLOAT_MAT2: u32 = 0x8B5A;

    /// `WebGL2RenderingContext.FLOAT_MAT3`.
    pub const FLOAT_MAT3: u32 = 0x8B5B;

    /// `WebGL2RenderingContext.FLOAT_MAT4`.
    pub const FLOAT_MAT4: u32 = 0x8B5C;

    /// `WebGL2RenderingContext.SAMPLER_2D`.
    pub const SAMPLER_2D: u32 = 0x8B5E;

    /// `WebGL2RenderingContext.SAMPLER_CUBE`.
    pub const SAMPLER_CUBE: u32 = 0x8B60;
}
