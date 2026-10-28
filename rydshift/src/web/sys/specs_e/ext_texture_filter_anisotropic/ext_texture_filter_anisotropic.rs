// What `EXT_texture_filter_anisotropic` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_texture_filter_anisotropic`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_texture_filter_anisotropic).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "EXT_texture_filter_anisotropic")
)]
pub struct ExtTextureFilterAnisotropic {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtTextureFilterAnisotropic {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtTextureFilterAnisotropic {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtTextureFilterAnisotropic {}

impl Handle for ExtTextureFilterAnisotropic {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtTextureFilterAnisotropic {
    /// `EXT_texture_filter_anisotropic.TEXTURE_MAX_ANISOTROPY_EXT`.
    pub const TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FE;

    /// `EXT_texture_filter_anisotropic.MAX_TEXTURE_MAX_ANISOTROPY_EXT`.
    pub const MAX_TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FF;
}
