// What `EXT_texture_compression_rgtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_texture_compression_rgtc`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_texture_compression_rgtc).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_texture_compression_rgtc`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "EXT_texture_compression_rgtc")
)]
pub struct ExtTextureCompressionRgtc {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtTextureCompressionRgtc {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtTextureCompressionRgtc {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtTextureCompressionRgtc {}

impl Handle for ExtTextureCompressionRgtc {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtTextureCompressionRgtc {
    /// `EXT_texture_compression_rgtc.COMPRESSED_RED_RGTC1_EXT`.
    pub const COMPRESSED_RED_RGTC1_EXT: u32 = 0x8DBB;

    /// `EXT_texture_compression_rgtc.COMPRESSED_SIGNED_RED_RGTC1_EXT`.
    pub const COMPRESSED_SIGNED_RED_RGTC1_EXT: u32 = 0x8DBC;

    /// `EXT_texture_compression_rgtc.COMPRESSED_RED_GREEN_RGTC2_EXT`.
    pub const COMPRESSED_RED_GREEN_RGTC2_EXT: u32 = 0x8DBD;

    /// `EXT_texture_compression_rgtc.COMPRESSED_SIGNED_RED_GREEN_RGTC2_EXT`.
    pub const COMPRESSED_SIGNED_RED_GREEN_RGTC2_EXT: u32 = 0x8DBE;
}
