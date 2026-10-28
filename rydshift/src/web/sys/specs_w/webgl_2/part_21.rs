// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.SAMPLER_2D_ARRAY`.
    pub const SAMPLER_2D_ARRAY: u32 = 0x8DC1;

    /// `WebGL2RenderingContext.SAMPLER_2D_ARRAY_SHADOW`.
    pub const SAMPLER_2D_ARRAY_SHADOW: u32 = 0x8DC4;

    /// `WebGL2RenderingContext.SAMPLER_CUBE_SHADOW`.
    pub const SAMPLER_CUBE_SHADOW: u32 = 0x8DC5;

    /// `WebGL2RenderingContext.UNSIGNED_INT_VEC2`.
    pub const UNSIGNED_INT_VEC2: u32 = 0x8DC6;

    /// `WebGL2RenderingContext.UNSIGNED_INT_VEC3`.
    pub const UNSIGNED_INT_VEC3: u32 = 0x8DC7;

    /// `WebGL2RenderingContext.UNSIGNED_INT_VEC4`.
    pub const UNSIGNED_INT_VEC4: u32 = 0x8DC8;

    /// `WebGL2RenderingContext.INT_SAMPLER_2D`.
    pub const INT_SAMPLER_2D: u32 = 0x8DCA;

    /// `WebGL2RenderingContext.INT_SAMPLER_3D`.
    pub const INT_SAMPLER_3D: u32 = 0x8DCB;

    /// `WebGL2RenderingContext.INT_SAMPLER_CUBE`.
    pub const INT_SAMPLER_CUBE: u32 = 0x8DCC;

    /// `WebGL2RenderingContext.INT_SAMPLER_2D_ARRAY`.
    pub const INT_SAMPLER_2D_ARRAY: u32 = 0x8DCF;

    /// `WebGL2RenderingContext.UNSIGNED_INT_SAMPLER_2D`.
    pub const UNSIGNED_INT_SAMPLER_2D: u32 = 0x8DD2;

    /// `WebGL2RenderingContext.UNSIGNED_INT_SAMPLER_3D`.
    pub const UNSIGNED_INT_SAMPLER_3D: u32 = 0x8DD3;

    /// `WebGL2RenderingContext.UNSIGNED_INT_SAMPLER_CUBE`.
    pub const UNSIGNED_INT_SAMPLER_CUBE: u32 = 0x8DD4;

    /// `WebGL2RenderingContext.UNSIGNED_INT_SAMPLER_2D_ARRAY`.
    pub const UNSIGNED_INT_SAMPLER_2D_ARRAY: u32 = 0x8DD7;

    /// `WebGL2RenderingContext.DEPTH_COMPONENT32F`.
    pub const DEPTH_COMPONENT32F: u32 = 0x8CAC;

    /// `WebGL2RenderingContext.DEPTH32F_STENCIL8`.
    pub const DEPTH32F_STENCIL8: u32 = 0x8CAD;

    /// `WebGL2RenderingContext.FLOAT_32_UNSIGNED_INT_24_8_REV`.
    pub const FLOAT_32_UNSIGNED_INT_24_8_REV: u32 = 0x8DAD;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING`.
    pub const FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING: u32 = 0x8210;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE`.
    pub const FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE: u32 = 0x8211;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_RED_SIZE`.
    pub const FRAMEBUFFER_ATTACHMENT_RED_SIZE: u32 = 0x8212;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_GREEN_SIZE`.
    pub const FRAMEBUFFER_ATTACHMENT_GREEN_SIZE: u32 = 0x8213;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_BLUE_SIZE`.
    pub const FRAMEBUFFER_ATTACHMENT_BLUE_SIZE: u32 = 0x8214;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE`.
    pub const FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE: u32 = 0x8215;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE`.
    pub const FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE: u32 = 0x8216;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE`.
    pub const FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE: u32 = 0x8217;

    /// `WebGL2RenderingContext.FRAMEBUFFER_DEFAULT`.
    pub const FRAMEBUFFER_DEFAULT: u32 = 0x8218;

    /// `WebGL2RenderingContext.UNSIGNED_INT_24_8`.
    pub const UNSIGNED_INT_24_8: u32 = 0x84FA;

    /// `WebGL2RenderingContext.DEPTH24_STENCIL8`.
    pub const DEPTH24_STENCIL8: u32 = 0x88F0;

    /// `WebGL2RenderingContext.UNSIGNED_NORMALIZED`.
    pub const UNSIGNED_NORMALIZED: u32 = 0x8C17;

    /// `WebGL2RenderingContext.DRAW_FRAMEBUFFER_BINDING`.
    pub const DRAW_FRAMEBUFFER_BINDING: u32 = 0x8CA6;

    /// `WebGL2RenderingContext.READ_FRAMEBUFFER`.
    pub const READ_FRAMEBUFFER: u32 = 0x8CA8;

    /// `WebGL2RenderingContext.DRAW_FRAMEBUFFER`.
    pub const DRAW_FRAMEBUFFER: u32 = 0x8CA9;

    /// `WebGL2RenderingContext.READ_FRAMEBUFFER_BINDING`.
    pub const READ_FRAMEBUFFER_BINDING: u32 = 0x8CAA;

    /// `WebGL2RenderingContext.RENDERBUFFER_SAMPLES`.
    pub const RENDERBUFFER_SAMPLES: u32 = 0x8CAB;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER`.
    pub const FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER: u32 = 0x8CD4;

    /// `WebGL2RenderingContext.MAX_COLOR_ATTACHMENTS`.
    pub const MAX_COLOR_ATTACHMENTS: u32 = 0x8CDF;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT1`.
    pub const COLOR_ATTACHMENT1: u32 = 0x8CE1;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT2`.
    pub const COLOR_ATTACHMENT2: u32 = 0x8CE2;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT3`.
    pub const COLOR_ATTACHMENT3: u32 = 0x8CE3;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT4`.
    pub const COLOR_ATTACHMENT4: u32 = 0x8CE4;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT5`.
    pub const COLOR_ATTACHMENT5: u32 = 0x8CE5;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT6`.
    pub const COLOR_ATTACHMENT6: u32 = 0x8CE6;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT7`.
    pub const COLOR_ATTACHMENT7: u32 = 0x8CE7;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT8`.
    pub const COLOR_ATTACHMENT8: u32 = 0x8CE8;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT9`.
    pub const COLOR_ATTACHMENT9: u32 = 0x8CE9;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT10`.
    pub const COLOR_ATTACHMENT10: u32 = 0x8CEA;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT11`.
    pub const COLOR_ATTACHMENT11: u32 = 0x8CEB;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT12`.
    pub const COLOR_ATTACHMENT12: u32 = 0x8CEC;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT13`.
    pub const COLOR_ATTACHMENT13: u32 = 0x8CED;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT14`.
    pub const COLOR_ATTACHMENT14: u32 = 0x8CEE;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT15`.
    pub const COLOR_ATTACHMENT15: u32 = 0x8CEF;

    /// `WebGL2RenderingContext.FRAMEBUFFER_INCOMPLETE_MULTISAMPLE`.
    pub const FRAMEBUFFER_INCOMPLETE_MULTISAMPLE: u32 = 0x8D56;

    /// `WebGL2RenderingContext.MAX_SAMPLES`.
    pub const MAX_SAMPLES: u32 = 0x8D57;

    /// `WebGL2RenderingContext.HALF_FLOAT`.
    pub const HALF_FLOAT: u32 = 0x140B;

    /// `WebGL2RenderingContext.RG`.
    pub const RG: u32 = 0x8227;

    /// `WebGL2RenderingContext.RG_INTEGER`.
    pub const RG_INTEGER: u32 = 0x8228;

    /// `WebGL2RenderingContext.R8`.
    pub const R8: u32 = 0x8229;

    /// `WebGL2RenderingContext.RG8`.
    pub const RG8: u32 = 0x822B;

    /// `WebGL2RenderingContext.R16F`.
    pub const R16F: u32 = 0x822D;

    /// `WebGL2RenderingContext.R32F`.
    pub const R32F: u32 = 0x822E;
}
