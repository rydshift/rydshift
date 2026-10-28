// What `WEBGL_compressed_texture_s3tc_srgb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_compressed_texture_s3tc_srgb`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_compressed_texture_s3tc_srgb).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc_srgb`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WEBGL_compressed_texture_s3tc_srgb")
)]
pub struct WebglCompressedTextureS3TcSrgb {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglCompressedTextureS3TcSrgb {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglCompressedTextureS3TcSrgb {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglCompressedTextureS3TcSrgb {}

impl Handle for WebglCompressedTextureS3TcSrgb {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglCompressedTextureS3TcSrgb {
    /// `WEBGL_compressed_texture_s3tc_srgb.COMPRESSED_SRGB_S3TC_DXT1_EXT`.
    pub const COMPRESSED_SRGB_S3TC_DXT1_EXT: u32 = 0x8C4C;

    /// `WEBGL_compressed_texture_s3tc_srgb.COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT`.
    pub const COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT: u32 = 0x8C4D;

    /// `WEBGL_compressed_texture_s3tc_srgb.COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT`.
    pub const COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT: u32 = 0x8C4E;

    /// `WEBGL_compressed_texture_s3tc_srgb.COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT`.
    pub const COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT: u32 = 0x8C4F;
}
