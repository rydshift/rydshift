// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.VERTEX_ATTRIB_ARRAY_ENABLED`.
    pub const VERTEX_ATTRIB_ARRAY_ENABLED: u32 = 0x8622;

    /// `WebGLRenderingContext.VERTEX_ATTRIB_ARRAY_SIZE`.
    pub const VERTEX_ATTRIB_ARRAY_SIZE: u32 = 0x8623;

    /// `WebGLRenderingContext.VERTEX_ATTRIB_ARRAY_STRIDE`.
    pub const VERTEX_ATTRIB_ARRAY_STRIDE: u32 = 0x8624;

    /// `WebGLRenderingContext.VERTEX_ATTRIB_ARRAY_TYPE`.
    pub const VERTEX_ATTRIB_ARRAY_TYPE: u32 = 0x8625;

    /// `WebGLRenderingContext.VERTEX_ATTRIB_ARRAY_NORMALIZED`.
    pub const VERTEX_ATTRIB_ARRAY_NORMALIZED: u32 = 0x886A;

    /// `WebGLRenderingContext.VERTEX_ATTRIB_ARRAY_POINTER`.
    pub const VERTEX_ATTRIB_ARRAY_POINTER: u32 = 0x8645;

    /// `WebGLRenderingContext.VERTEX_ATTRIB_ARRAY_BUFFER_BINDING`.
    pub const VERTEX_ATTRIB_ARRAY_BUFFER_BINDING: u32 = 0x889F;

    /// `WebGLRenderingContext.IMPLEMENTATION_COLOR_READ_TYPE`.
    pub const IMPLEMENTATION_COLOR_READ_TYPE: u32 = 0x8B9A;

    /// `WebGLRenderingContext.IMPLEMENTATION_COLOR_READ_FORMAT`.
    pub const IMPLEMENTATION_COLOR_READ_FORMAT: u32 = 0x8B9B;

    /// `WebGLRenderingContext.COMPILE_STATUS`.
    pub const COMPILE_STATUS: u32 = 0x8B81;

    /// `WebGLRenderingContext.LOW_FLOAT`.
    pub const LOW_FLOAT: u32 = 0x8DF0;

    /// `WebGLRenderingContext.MEDIUM_FLOAT`.
    pub const MEDIUM_FLOAT: u32 = 0x8DF1;

    /// `WebGLRenderingContext.HIGH_FLOAT`.
    pub const HIGH_FLOAT: u32 = 0x8DF2;

    /// `WebGLRenderingContext.LOW_INT`.
    pub const LOW_INT: u32 = 0x8DF3;

    /// `WebGLRenderingContext.MEDIUM_INT`.
    pub const MEDIUM_INT: u32 = 0x8DF4;

    /// `WebGLRenderingContext.HIGH_INT`.
    pub const HIGH_INT: u32 = 0x8DF5;

    /// `WebGLRenderingContext.FRAMEBUFFER`.
    pub const FRAMEBUFFER: u32 = 0x8D40;

    /// `WebGLRenderingContext.RENDERBUFFER`.
    pub const RENDERBUFFER: u32 = 0x8D41;

    /// `WebGLRenderingContext.RGBA4`.
    pub const RGBA4: u32 = 0x8056;

    /// `WebGLRenderingContext.RGB5_A1`.
    pub const RGB5_A1: u32 = 0x8057;

    /// `WebGLRenderingContext.RGBA8`.
    pub const RGBA8: u32 = 0x8058;

    /// `WebGLRenderingContext.RGB565`.
    pub const RGB565: u32 = 0x8D62;

    /// `WebGLRenderingContext.DEPTH_COMPONENT16`.
    pub const DEPTH_COMPONENT16: u32 = 0x81A5;

    /// `WebGLRenderingContext.STENCIL_INDEX8`.
    pub const STENCIL_INDEX8: u32 = 0x8D48;

    /// `WebGLRenderingContext.DEPTH_STENCIL`.
    pub const DEPTH_STENCIL: u32 = 0x84F9;

    /// `WebGLRenderingContext.RENDERBUFFER_WIDTH`.
    pub const RENDERBUFFER_WIDTH: u32 = 0x8D42;

    /// `WebGLRenderingContext.RENDERBUFFER_HEIGHT`.
    pub const RENDERBUFFER_HEIGHT: u32 = 0x8D43;

    /// `WebGLRenderingContext.RENDERBUFFER_INTERNAL_FORMAT`.
    pub const RENDERBUFFER_INTERNAL_FORMAT: u32 = 0x8D44;

    /// `WebGLRenderingContext.RENDERBUFFER_RED_SIZE`.
    pub const RENDERBUFFER_RED_SIZE: u32 = 0x8D50;

    /// `WebGLRenderingContext.RENDERBUFFER_GREEN_SIZE`.
    pub const RENDERBUFFER_GREEN_SIZE: u32 = 0x8D51;

    /// `WebGLRenderingContext.RENDERBUFFER_BLUE_SIZE`.
    pub const RENDERBUFFER_BLUE_SIZE: u32 = 0x8D52;

    /// `WebGLRenderingContext.RENDERBUFFER_ALPHA_SIZE`.
    pub const RENDERBUFFER_ALPHA_SIZE: u32 = 0x8D53;

    /// `WebGLRenderingContext.RENDERBUFFER_DEPTH_SIZE`.
    pub const RENDERBUFFER_DEPTH_SIZE: u32 = 0x8D54;

    /// `WebGLRenderingContext.RENDERBUFFER_STENCIL_SIZE`.
    pub const RENDERBUFFER_STENCIL_SIZE: u32 = 0x8D55;

    /// `WebGLRenderingContext.FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE`.
    pub const FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE: u32 = 0x8CD0;

    /// `WebGLRenderingContext.FRAMEBUFFER_ATTACHMENT_OBJECT_NAME`.
    pub const FRAMEBUFFER_ATTACHMENT_OBJECT_NAME: u32 = 0x8CD1;

    /// `WebGLRenderingContext.FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL`.
    pub const FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL: u32 = 0x8CD2;

    /// `WebGLRenderingContext.FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE`.
    pub const FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE: u32 = 0x8CD3;

    /// `WebGLRenderingContext.COLOR_ATTACHMENT0`.
    pub const COLOR_ATTACHMENT0: u32 = 0x8CE0;

    /// `WebGLRenderingContext.DEPTH_ATTACHMENT`.
    pub const DEPTH_ATTACHMENT: u32 = 0x8D00;

    /// `WebGLRenderingContext.STENCIL_ATTACHMENT`.
    pub const STENCIL_ATTACHMENT: u32 = 0x8D20;

    /// `WebGLRenderingContext.DEPTH_STENCIL_ATTACHMENT`.
    pub const DEPTH_STENCIL_ATTACHMENT: u32 = 0x821A;

    /// `WebGLRenderingContext.NONE`.
    pub const NONE: u32 = 0;

    /// `WebGLRenderingContext.FRAMEBUFFER_COMPLETE`.
    pub const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;

    /// `WebGLRenderingContext.FRAMEBUFFER_INCOMPLETE_ATTACHMENT`.
    pub const FRAMEBUFFER_INCOMPLETE_ATTACHMENT: u32 = 0x8CD6;

    /// `WebGLRenderingContext.FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT`.
    pub const FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT: u32 = 0x8CD7;

    /// `WebGLRenderingContext.FRAMEBUFFER_INCOMPLETE_DIMENSIONS`.
    pub const FRAMEBUFFER_INCOMPLETE_DIMENSIONS: u32 = 0x8CD9;

    /// `WebGLRenderingContext.FRAMEBUFFER_UNSUPPORTED`.
    pub const FRAMEBUFFER_UNSUPPORTED: u32 = 0x8CDD;

    /// `WebGLRenderingContext.FRAMEBUFFER_BINDING`.
    pub const FRAMEBUFFER_BINDING: u32 = 0x8CA6;

    /// `WebGLRenderingContext.RENDERBUFFER_BINDING`.
    pub const RENDERBUFFER_BINDING: u32 = 0x8CA7;

    /// `WebGLRenderingContext.MAX_RENDERBUFFER_SIZE`.
    pub const MAX_RENDERBUFFER_SIZE: u32 = 0x84E8;

    /// `WebGLRenderingContext.INVALID_FRAMEBUFFER_OPERATION`.
    pub const INVALID_FRAMEBUFFER_OPERATION: u32 = 0x0506;

    /// `WebGLRenderingContext.UNPACK_FLIP_Y_WEBGL`.
    pub const UNPACK_FLIP_Y_WEBGL: u32 = 0x9240;

    /// `WebGLRenderingContext.UNPACK_PREMULTIPLY_ALPHA_WEBGL`.
    pub const UNPACK_PREMULTIPLY_ALPHA_WEBGL: u32 = 0x9241;

    /// `WebGLRenderingContext.CONTEXT_LOST_WEBGL`.
    pub const CONTEXT_LOST_WEBGL: u32 = 0x9242;

    /// `WebGLRenderingContext.UNPACK_COLORSPACE_CONVERSION_WEBGL`.
    pub const UNPACK_COLORSPACE_CONVERSION_WEBGL: u32 = 0x9243;

    /// `WebGLRenderingContext.BROWSER_DEFAULT_WEBGL`.
    pub const BROWSER_DEFAULT_WEBGL: u32 = 0x9244;
}
