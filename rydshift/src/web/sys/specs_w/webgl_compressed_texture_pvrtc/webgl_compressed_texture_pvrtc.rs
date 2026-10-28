// What `WEBGL_compressed_texture_pvrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_compressed_texture_pvrtc`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_compressed_texture_pvrtc).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_pvrtc`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WEBGL_compressed_texture_pvrtc")
)]
pub struct WebglCompressedTexturePvrtc {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglCompressedTexturePvrtc {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglCompressedTexturePvrtc {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglCompressedTexturePvrtc {}

impl Handle for WebglCompressedTexturePvrtc {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglCompressedTexturePvrtc {
    /// `WEBGL_compressed_texture_pvrtc.COMPRESSED_RGB_PVRTC_4BPPV1_IMG`.
    pub const COMPRESSED_RGB_PVRTC_4BPPV1_IMG: u32 = 0x8C00;

    /// `WEBGL_compressed_texture_pvrtc.COMPRESSED_RGB_PVRTC_2BPPV1_IMG`.
    pub const COMPRESSED_RGB_PVRTC_2BPPV1_IMG: u32 = 0x8C01;

    /// `WEBGL_compressed_texture_pvrtc.COMPRESSED_RGBA_PVRTC_4BPPV1_IMG`.
    pub const COMPRESSED_RGBA_PVRTC_4BPPV1_IMG: u32 = 0x8C02;

    /// `WEBGL_compressed_texture_pvrtc.COMPRESSED_RGBA_PVRTC_2BPPV1_IMG`.
    pub const COMPRESSED_RGBA_PVRTC_2BPPV1_IMG: u32 = 0x8C03;
}
