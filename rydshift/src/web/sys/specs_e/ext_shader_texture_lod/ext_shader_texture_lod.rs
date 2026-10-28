// What `EXT_shader_texture_lod` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_shader_texture_lod`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_shader_texture_lod).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EXT_shader_texture_lod"))]
pub struct ExtShaderTextureLod {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtShaderTextureLod {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtShaderTextureLod {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtShaderTextureLod {}

impl Handle for ExtShaderTextureLod {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}
