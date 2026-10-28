// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLVertexArrayObject`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLVertexArrayObject).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLVertexArrayObject"))]
pub struct WebGlVertexArrayObject {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlVertexArrayObject {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlVertexArrayObject {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlVertexArrayObject {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlVertexArrayObject {}

impl Handle for WebGlVertexArrayObject {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlVertexArrayObject {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLVertexArrayObject"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGL2RenderingContext`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGL2RenderingContext).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGL2RenderingContext"))]
pub struct WebGl2RenderingContext {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebGl2RenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGl2RenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGl2RenderingContext {}

impl Handle for WebGl2RenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGl2RenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGL2RenderingContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `WebGl2RenderingContext::blit_framebuffer`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextBlitFramebufferArguments {
    pub src_x_0: i32,
    pub src_y_0: i32,
    pub src_x_1: i32,
    pub src_y_1: i32,
    pub dst_x_0: i32,
    pub dst_y_0: i32,
    pub dst_x_1: i32,
    pub dst_y_1: i32,
    pub mask: u32,
    pub filter: u32,
}

/// The arguments of `WebGl2RenderingContext::tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_g_lintptr`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexImage3DPboOffsetArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub format: u32,
    pub type_: u32,
    pub pbo_offset: i64,
}

/// The arguments of `WebGl2RenderingContext::tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexImage3DSourceArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub format: u32,
    pub type_: u32,
    pub source: TexImageSource,
}

/// The arguments of `WebGl2RenderingContext::tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexImage3DSrcDataArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub format: u32,
    pub type_: u32,
    pub src_data: Option<&'a [u8]>,
}

/// The arguments of `WebGl2RenderingContext::tex_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view_and_unsigned_long_long`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexImage3DSrcDataSrcOffsetArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub border: i32,
    pub format: u32,
    pub type_: u32,
    pub src_data: &'a [u8],
    pub src_offset: u64,
}

/// The arguments of `WebGl2RenderingContext::tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_g_lintptr`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexSubImage3DPboOffsetArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub type_: u32,
    pub pbo_offset: i64,
}

/// The arguments of `WebGl2RenderingContext::tex_sub_image_3_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_tex_image_source`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGl2RenderingContextTexSubImage3DSourceArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub zoffset: i32,
    pub width: i32,
    pub height: i32,
    pub depth: i32,
    pub format: u32,
    pub type_: u32,
    pub source: TexImageSource,
}
