// What `WEBGL_compressed_texture_etc1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_compressed_texture_etc1`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_compressed_texture_etc1).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WEBGL_compressed_texture_etc1")
)]
pub struct WebglCompressedTextureEtc1 {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglCompressedTextureEtc1 {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglCompressedTextureEtc1 {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglCompressedTextureEtc1 {}

impl Handle for WebglCompressedTextureEtc1 {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglCompressedTextureEtc1 {
    /// `WEBGL_compressed_texture_etc1.COMPRESSED_RGB_ETC1_WEBGL`.
    pub const COMPRESSED_RGB_ETC1_WEBGL: u32 = 0x8D64;
}
