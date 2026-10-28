// What `EXT_texture_norm16` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_texture_norm16`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_texture_norm16).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.EXT_texture_norm16`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EXT_texture_norm16"))]
pub struct ExtTextureNorm16 {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtTextureNorm16 {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtTextureNorm16 {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtTextureNorm16 {}

impl Handle for ExtTextureNorm16 {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtTextureNorm16 {
    /// `EXT_texture_norm16.R16_EXT`.
    pub const R16_EXT: u32 = 0x822A;

    /// `EXT_texture_norm16.RG16_EXT`.
    pub const RG16_EXT: u32 = 0x822C;

    /// `EXT_texture_norm16.RGB16_EXT`.
    pub const RGB16_EXT: u32 = 0x8054;

    /// `EXT_texture_norm16.RGBA16_EXT`.
    pub const RGBA16_EXT: u32 = 0x805B;

    /// `EXT_texture_norm16.R16_SNORM_EXT`.
    pub const R16_SNORM_EXT: u32 = 0x8F98;

    /// `EXT_texture_norm16.RG16_SNORM_EXT`.
    pub const RG16_SNORM_EXT: u32 = 0x8F99;

    /// `EXT_texture_norm16.RGB16_SNORM_EXT`.
    pub const RGB16_SNORM_EXT: u32 = 0x8F9A;

    /// `EXT_texture_norm16.RGBA16_SNORM_EXT`.
    pub const RGBA16_SNORM_EXT: u32 = 0x8F9B;
}
