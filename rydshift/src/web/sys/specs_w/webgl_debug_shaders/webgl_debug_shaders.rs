// What `WEBGL_debug_shaders` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_debug_shaders`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_debug_shaders).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WEBGL_debug_shaders"))]
pub struct WebglDebugShaders {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglDebugShaders {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglDebugShaders {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglDebugShaders {}

impl Handle for WebglDebugShaders {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglDebugShaders {
    /// `WEBGL_debug_shaders.getTranslatedShaderSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTranslatedShaderSource"))]
    pub fn get_translated_shader_source(&self, shader: &WebGlShader) -> String {
        let _ = shader;
        match self.absent {}
    }
}
