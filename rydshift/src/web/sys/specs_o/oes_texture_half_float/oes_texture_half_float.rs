// What `OES_texture_half_float` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OES_texture_half_float`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_texture_half_float).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_texture_half_float"))]
pub struct OesTextureHalfFloat {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesTextureHalfFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesTextureHalfFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesTextureHalfFloat {}

impl Handle for OesTextureHalfFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl OesTextureHalfFloat {
    /// `OES_texture_half_float.HALF_FLOAT_OES`.
    pub const HALF_FLOAT_OES: u32 = 0x8D61;
}
