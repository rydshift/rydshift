// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLShaderPrecisionFormat`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLShaderPrecisionFormat).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLShaderPrecisionFormat"))]
pub struct WebGlShaderPrecisionFormat {
    pub(in crate::sys) absent: Absent,
}

impl Clone for WebGlShaderPrecisionFormat {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlShaderPrecisionFormat {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlShaderPrecisionFormat {}

impl Handle for WebGlShaderPrecisionFormat {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlShaderPrecisionFormat {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLShaderPrecisionFormat"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebGlShaderPrecisionFormat {
    /// `WebGLShaderPrecisionFormat.rangeMin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rangeMin"))]
    pub fn range_min(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLShaderPrecisionFormat.rangeMax`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rangeMax"))]
    pub fn range_max(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLShaderPrecisionFormat.precision`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "precision"))]
    pub fn precision(&self) -> i32 {
        match self.absent {}
    }
}

/// `WebGLRenderingContext`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLRenderingContext).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLRenderingContext"))]
pub struct WebGlRenderingContext {
    pub(in crate::sys) absent: Absent,
}

impl Clone for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlRenderingContext {}

impl Handle for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLRenderingContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `WebGlRenderingContext::copy_tex_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextCopyTexImage2DArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
}

/// The arguments of `WebGlRenderingContext::copy_tex_sub_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextCopyTexSubImage2DArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// The arguments of `WebGlRenderingContext::compressed_tex_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextCompressedTexImage2DArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
    pub data: &'a [u8],
}

/// The arguments of `WebGlRenderingContext::compressed_tex_sub_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextCompressedTexSubImage2DArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub data: &'a [u8],
}

/// The arguments of `WebGlRenderingContext::read_pixels`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextReadPixelsArguments<'a> {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub type_: u32,
    pub pixels: Option<&'a [u8]>,
}

/// The arguments of `WebGlRenderingContext::tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextTexImage2DWidthHeightBorderPixelsArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
    pub format: u32,
    pub type_: u32,
    pub pixels: Option<&'a [u8]>,
}

/// The arguments of `WebGlRenderingContext::tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextTexImage2DSourceArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub format: u32,
    pub type_: u32,
    pub source: TexImageSource,
}

/// The arguments of `WebGlRenderingContext::tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGlRenderingContextTexSubImage2DWidthHeightPixelsArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub type_: u32,
    pub pixels: Option<&'a [u8]>,
}
