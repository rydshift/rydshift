// What `OES_texture_float_linear` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OES_texture_float_linear`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_texture_float_linear).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_texture_float_linear"))]
pub struct OesTextureFloatLinear {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesTextureFloatLinear {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesTextureFloatLinear {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesTextureFloatLinear {}

impl Handle for OesTextureFloatLinear {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}
