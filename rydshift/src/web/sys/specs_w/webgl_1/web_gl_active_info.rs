// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLActiveInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLActiveInfo).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLActiveInfo"))]
pub struct WebGlActiveInfo {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlActiveInfo {}

impl Handle for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLActiveInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebGlActiveInfo {
    /// `WebGLActiveInfo.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLActiveInfo.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> u32 {
        match self.absent {}
    }

    /// `WebGLActiveInfo.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }
}

/// `WebGLShaderPrecisionFormat`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLShaderPrecisionFormat).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLShaderPrecisionFormat"))]
pub struct WebGlShaderPrecisionFormat {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebGlShaderPrecisionFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlShaderPrecisionFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlShaderPrecisionFormat {}

impl Handle for WebGlShaderPrecisionFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlShaderPrecisionFormat {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "WebGLShaderPrecisionFormat")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebGlShaderPrecisionFormat {
    /// `WebGLShaderPrecisionFormat.rangeMin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rangeMin"))]
    pub fn range_min(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLShaderPrecisionFormat.rangeMax`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rangeMax"))]
    pub fn range_max(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLShaderPrecisionFormat.precision`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "precision"))]
    pub fn precision(&self) -> i32 {
        match self.absent {}
    }
}

/// `WebGLRenderingContext`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLRenderingContext).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLRenderingContext"))]
pub struct WebGlRenderingContext {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlRenderingContext {}

impl Handle for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLRenderingContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// The arguments of `WebGlRenderingContext::copy_tex_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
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
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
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
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGlRenderingContextCompressedTexImage2DArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
    pub data: &'a [u8],
}
