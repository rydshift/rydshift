// What `EXT_texture_compression_bptc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_texture_compression_bptc`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_texture_compression_bptc).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_texture_compression_bptc`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "EXT_texture_compression_bptc")
)]
pub struct ExtTextureCompressionBptc {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtTextureCompressionBptc {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtTextureCompressionBptc {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtTextureCompressionBptc {}

impl Handle for ExtTextureCompressionBptc {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtTextureCompressionBptc {
    /// `EXT_texture_compression_bptc.COMPRESSED_RGBA_BPTC_UNORM_EXT`.
    pub const COMPRESSED_RGBA_BPTC_UNORM_EXT: u32 = 0x8E8C;

    /// `EXT_texture_compression_bptc.COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT`.
    pub const COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT: u32 = 0x8E8D;

    /// `EXT_texture_compression_bptc.COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT`.
    pub const COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT: u32 = 0x8E8E;

    /// `EXT_texture_compression_bptc.COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT`.
    pub const COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT: u32 = 0x8E8F;
}
