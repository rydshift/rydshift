// What `WEBGL_compressed_texture_s3tc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_compressed_texture_s3tc`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_compressed_texture_s3tc).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_s3tc`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WEBGL_compressed_texture_s3tc")
)]
pub struct WebglCompressedTextureS3Tc {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglCompressedTextureS3Tc {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglCompressedTextureS3Tc {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglCompressedTextureS3Tc {}

impl Handle for WebglCompressedTextureS3Tc {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglCompressedTextureS3Tc {
    /// `WEBGL_compressed_texture_s3tc.COMPRESSED_RGB_S3TC_DXT1_EXT`.
    pub const COMPRESSED_RGB_S3TC_DXT1_EXT: u32 = 0x83F0;

    /// `WEBGL_compressed_texture_s3tc.COMPRESSED_RGBA_S3TC_DXT1_EXT`.
    pub const COMPRESSED_RGBA_S3TC_DXT1_EXT: u32 = 0x83F1;

    /// `WEBGL_compressed_texture_s3tc.COMPRESSED_RGBA_S3TC_DXT3_EXT`.
    pub const COMPRESSED_RGBA_S3TC_DXT3_EXT: u32 = 0x83F2;

    /// `WEBGL_compressed_texture_s3tc.COMPRESSED_RGBA_S3TC_DXT5_EXT`.
    pub const COMPRESSED_RGBA_S3TC_DXT5_EXT: u32 = 0x83F3;
}
