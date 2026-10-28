// What `WEBGL_compressed_texture_etc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_compressed_texture_etc`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_compressed_texture_etc).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WEBGL_compressed_texture_etc")
)]
pub struct WebglCompressedTextureEtc {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglCompressedTextureEtc {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglCompressedTextureEtc {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglCompressedTextureEtc {}

impl Handle for WebglCompressedTextureEtc {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglCompressedTextureEtc {
    /// `WEBGL_compressed_texture_etc.COMPRESSED_R11_EAC`.
    pub const COMPRESSED_R11_EAC: u32 = 0x9270;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_SIGNED_R11_EAC`.
    pub const COMPRESSED_SIGNED_R11_EAC: u32 = 0x9271;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_RG11_EAC`.
    pub const COMPRESSED_RG11_EAC: u32 = 0x9272;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_SIGNED_RG11_EAC`.
    pub const COMPRESSED_SIGNED_RG11_EAC: u32 = 0x9273;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_RGB8_ETC2`.
    pub const COMPRESSED_RGB8_ETC2: u32 = 0x9274;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_SRGB8_ETC2`.
    pub const COMPRESSED_SRGB8_ETC2: u32 = 0x9275;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2`.
    pub const COMPRESSED_RGB8_PUNCHTHROUGH_ALPHA1_ETC2: u32 = 0x9276;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2`.
    pub const COMPRESSED_SRGB8_PUNCHTHROUGH_ALPHA1_ETC2: u32 = 0x9277;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_RGBA8_ETC2_EAC`.
    pub const COMPRESSED_RGBA8_ETC2_EAC: u32 = 0x9278;

    /// `WEBGL_compressed_texture_etc.COMPRESSED_SRGB8_ALPHA8_ETC2_EAC`.
    pub const COMPRESSED_SRGB8_ALPHA8_ETC2_EAC: u32 = 0x9279;
}
