// What `OES_texture_float` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OES_texture_float`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_texture_float).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_texture_float"))]
pub struct OesTextureFloat {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesTextureFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesTextureFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesTextureFloat {}

impl Handle for OesTextureFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}
