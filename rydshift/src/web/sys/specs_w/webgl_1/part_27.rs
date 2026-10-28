// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_ENABLED`.
    pub const VERTEX_ATTRIB_ARRAY_ENABLED: u32 = 0x8622;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_SIZE`.
    pub const VERTEX_ATTRIB_ARRAY_SIZE: u32 = 0x8623;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_STRIDE`.
    pub const VERTEX_ATTRIB_ARRAY_STRIDE: u32 = 0x8624;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_TYPE`.
    pub const VERTEX_ATTRIB_ARRAY_TYPE: u32 = 0x8625;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_NORMALIZED`.
    pub const VERTEX_ATTRIB_ARRAY_NORMALIZED: u32 = 0x886A;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_POINTER`.
    pub const VERTEX_ATTRIB_ARRAY_POINTER: u32 = 0x8645;

    /// `WebGL2RenderingContext.VERTEX_ATTRIB_ARRAY_BUFFER_BINDING`.
    pub const VERTEX_ATTRIB_ARRAY_BUFFER_BINDING: u32 = 0x889F;

    /// `WebGL2RenderingContext.IMPLEMENTATION_COLOR_READ_TYPE`.
    pub const IMPLEMENTATION_COLOR_READ_TYPE: u32 = 0x8B9A;

    /// `WebGL2RenderingContext.IMPLEMENTATION_COLOR_READ_FORMAT`.
    pub const IMPLEMENTATION_COLOR_READ_FORMAT: u32 = 0x8B9B;

    /// `WebGL2RenderingContext.COMPILE_STATUS`.
    pub const COMPILE_STATUS: u32 = 0x8B81;

    /// `WebGL2RenderingContext.LOW_FLOAT`.
    pub const LOW_FLOAT: u32 = 0x8DF0;

    /// `WebGL2RenderingContext.MEDIUM_FLOAT`.
    pub const MEDIUM_FLOAT: u32 = 0x8DF1;

    /// `WebGL2RenderingContext.HIGH_FLOAT`.
    pub const HIGH_FLOAT: u32 = 0x8DF2;

    /// `WebGL2RenderingContext.LOW_INT`.
    pub const LOW_INT: u32 = 0x8DF3;

    /// `WebGL2RenderingContext.MEDIUM_INT`.
    pub const MEDIUM_INT: u32 = 0x8DF4;

    /// `WebGL2RenderingContext.HIGH_INT`.
    pub const HIGH_INT: u32 = 0x8DF5;

    /// `WebGL2RenderingContext.FRAMEBUFFER`.
    pub const FRAMEBUFFER: u32 = 0x8D40;

    /// `WebGL2RenderingContext.RENDERBUFFER`.
    pub const RENDERBUFFER: u32 = 0x8D41;

    /// `WebGL2RenderingContext.RGBA4`.
    pub const RGBA4: u32 = 0x8056;

    /// `WebGL2RenderingContext.RGB5_A1`.
    pub const RGB5_A1: u32 = 0x8057;

    /// `WebGL2RenderingContext.RGBA8`.
    pub const RGBA8: u32 = 0x8058;

    /// `WebGL2RenderingContext.RGB565`.
    pub const RGB565: u32 = 0x8D62;

    /// `WebGL2RenderingContext.DEPTH_COMPONENT16`.
    pub const DEPTH_COMPONENT16: u32 = 0x81A5;

    /// `WebGL2RenderingContext.STENCIL_INDEX8`.
    pub const STENCIL_INDEX8: u32 = 0x8D48;

    /// `WebGL2RenderingContext.DEPTH_STENCIL`.
    pub const DEPTH_STENCIL: u32 = 0x84F9;

    /// `WebGL2RenderingContext.RENDERBUFFER_WIDTH`.
    pub const RENDERBUFFER_WIDTH: u32 = 0x8D42;

    /// `WebGL2RenderingContext.RENDERBUFFER_HEIGHT`.
    pub const RENDERBUFFER_HEIGHT: u32 = 0x8D43;

    /// `WebGL2RenderingContext.RENDERBUFFER_INTERNAL_FORMAT`.
    pub const RENDERBUFFER_INTERNAL_FORMAT: u32 = 0x8D44;

    /// `WebGL2RenderingContext.RENDERBUFFER_RED_SIZE`.
    pub const RENDERBUFFER_RED_SIZE: u32 = 0x8D50;

    /// `WebGL2RenderingContext.RENDERBUFFER_GREEN_SIZE`.
    pub const RENDERBUFFER_GREEN_SIZE: u32 = 0x8D51;

    /// `WebGL2RenderingContext.RENDERBUFFER_BLUE_SIZE`.
    pub const RENDERBUFFER_BLUE_SIZE: u32 = 0x8D52;

    /// `WebGL2RenderingContext.RENDERBUFFER_ALPHA_SIZE`.
    pub const RENDERBUFFER_ALPHA_SIZE: u32 = 0x8D53;

    /// `WebGL2RenderingContext.RENDERBUFFER_DEPTH_SIZE`.
    pub const RENDERBUFFER_DEPTH_SIZE: u32 = 0x8D54;

    /// `WebGL2RenderingContext.RENDERBUFFER_STENCIL_SIZE`.
    pub const RENDERBUFFER_STENCIL_SIZE: u32 = 0x8D55;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE`.
    pub const FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE: u32 = 0x8CD0;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_OBJECT_NAME`.
    pub const FRAMEBUFFER_ATTACHMENT_OBJECT_NAME: u32 = 0x8CD1;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL`.
    pub const FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL: u32 = 0x8CD2;

    /// `WebGL2RenderingContext.FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE`.
    pub const FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE: u32 = 0x8CD3;

    /// `WebGL2RenderingContext.COLOR_ATTACHMENT0`.
    pub const COLOR_ATTACHMENT0: u32 = 0x8CE0;

    /// `WebGL2RenderingContext.DEPTH_ATTACHMENT`.
    pub const DEPTH_ATTACHMENT: u32 = 0x8D00;

    /// `WebGL2RenderingContext.STENCIL_ATTACHMENT`.
    pub const STENCIL_ATTACHMENT: u32 = 0x8D20;

    /// `WebGL2RenderingContext.DEPTH_STENCIL_ATTACHMENT`.
    pub const DEPTH_STENCIL_ATTACHMENT: u32 = 0x821A;

    /// `WebGL2RenderingContext.NONE`.
    pub const NONE: u32 = 0;

    /// `WebGL2RenderingContext.FRAMEBUFFER_COMPLETE`.
    pub const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;

    /// `WebGL2RenderingContext.FRAMEBUFFER_INCOMPLETE_ATTACHMENT`.
    pub const FRAMEBUFFER_INCOMPLETE_ATTACHMENT: u32 = 0x8CD6;

    /// `WebGL2RenderingContext.FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT`.
    pub const FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT: u32 = 0x8CD7;

    /// `WebGL2RenderingContext.FRAMEBUFFER_INCOMPLETE_DIMENSIONS`.
    pub const FRAMEBUFFER_INCOMPLETE_DIMENSIONS: u32 = 0x8CD9;

    /// `WebGL2RenderingContext.FRAMEBUFFER_UNSUPPORTED`.
    pub const FRAMEBUFFER_UNSUPPORTED: u32 = 0x8CDD;

    /// `WebGL2RenderingContext.FRAMEBUFFER_BINDING`.
    pub const FRAMEBUFFER_BINDING: u32 = 0x8CA6;

    /// `WebGL2RenderingContext.RENDERBUFFER_BINDING`.
    pub const RENDERBUFFER_BINDING: u32 = 0x8CA7;

    /// `WebGL2RenderingContext.MAX_RENDERBUFFER_SIZE`.
    pub const MAX_RENDERBUFFER_SIZE: u32 = 0x84E8;

    /// `WebGL2RenderingContext.INVALID_FRAMEBUFFER_OPERATION`.
    pub const INVALID_FRAMEBUFFER_OPERATION: u32 = 0x0506;

    /// `WebGL2RenderingContext.UNPACK_FLIP_Y_WEBGL`.
    pub const UNPACK_FLIP_Y_WEBGL: u32 = 0x9240;

    /// `WebGL2RenderingContext.UNPACK_PREMULTIPLY_ALPHA_WEBGL`.
    pub const UNPACK_PREMULTIPLY_ALPHA_WEBGL: u32 = 0x9241;

    /// `WebGL2RenderingContext.CONTEXT_LOST_WEBGL`.
    pub const CONTEXT_LOST_WEBGL: u32 = 0x9242;

    /// `WebGL2RenderingContext.UNPACK_COLORSPACE_CONVERSION_WEBGL`.
    pub const UNPACK_COLORSPACE_CONVERSION_WEBGL: u32 = 0x9243;

    /// `WebGL2RenderingContext.BROWSER_DEFAULT_WEBGL`.
    pub const BROWSER_DEFAULT_WEBGL: u32 = 0x9244;
}

/// The dictionary `WebGLContextAttributes`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebGlContextAttributes {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alpha"))]
    pub alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depth"))]
    pub depth: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencil"))]
    pub stencil: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "antialias"))]
    pub antialias: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "premultipliedAlpha"))]
    pub premultiplied_alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preserveDrawingBuffer"))]
    pub preserve_drawing_buffer: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "powerPreference"))]
    pub power_preference: Option<WebGlPowerPreference>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "failIfMajorPerformanceCaveat"))]
    pub fail_if_major_performance_caveat: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "desynchronized"))]
    pub desynchronized: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "xrCompatible"))]
    pub xr_compatible: Option<bool>,
}

/// The dictionary `WebGLContextEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebGlContextEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "statusMessage"))]
    pub status_message: Option<String>,
}
