// What `WEBGL_compressed_texture_astc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_compressed_texture_astc`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_compressed_texture_astc).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WEBGL_compressed_texture_astc")
)]
pub struct WebglCompressedTextureAstc {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglCompressedTextureAstc {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglCompressedTextureAstc {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglCompressedTextureAstc {}

impl Handle for WebglCompressedTextureAstc {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglCompressedTextureAstc {
    /// `WEBGL_compressed_texture_astc.getSupportedProfiles`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSupportedProfiles"))]
    pub fn get_supported_profiles(&self) -> Vec<String> {
        match self.absent {}
    }
}

impl WebglCompressedTextureAstc {
    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_4x4_KHR`.
    pub const COMPRESSED_RGBA_ASTC_4X4_KHR: u32 = 0x93B0;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_5x4_KHR`.
    pub const COMPRESSED_RGBA_ASTC_5X4_KHR: u32 = 0x93B1;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_5x5_KHR`.
    pub const COMPRESSED_RGBA_ASTC_5X5_KHR: u32 = 0x93B2;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_6x5_KHR`.
    pub const COMPRESSED_RGBA_ASTC_6X5_KHR: u32 = 0x93B3;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_6x6_KHR`.
    pub const COMPRESSED_RGBA_ASTC_6X6_KHR: u32 = 0x93B4;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_8x5_KHR`.
    pub const COMPRESSED_RGBA_ASTC_8X5_KHR: u32 = 0x93B5;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_8x6_KHR`.
    pub const COMPRESSED_RGBA_ASTC_8X6_KHR: u32 = 0x93B6;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_8x8_KHR`.
    pub const COMPRESSED_RGBA_ASTC_8X8_KHR: u32 = 0x93B7;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_10x5_KHR`.
    pub const COMPRESSED_RGBA_ASTC_10X5_KHR: u32 = 0x93B8;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_10x6_KHR`.
    pub const COMPRESSED_RGBA_ASTC_10X6_KHR: u32 = 0x93B9;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_10x8_KHR`.
    pub const COMPRESSED_RGBA_ASTC_10X8_KHR: u32 = 0x93BA;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_10x10_KHR`.
    pub const COMPRESSED_RGBA_ASTC_10X10_KHR: u32 = 0x93BB;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_12x10_KHR`.
    pub const COMPRESSED_RGBA_ASTC_12X10_KHR: u32 = 0x93BC;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_RGBA_ASTC_12x12_KHR`.
    pub const COMPRESSED_RGBA_ASTC_12X12_KHR: u32 = 0x93BD;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_4X4_KHR: u32 = 0x93D0;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_5x4_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_5X4_KHR: u32 = 0x93D1;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_5x5_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_5X5_KHR: u32 = 0x93D2;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_6x5_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_6X5_KHR: u32 = 0x93D3;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_6X6_KHR: u32 = 0x93D4;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_8x5_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_8X5_KHR: u32 = 0x93D5;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_8x6_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_8X6_KHR: u32 = 0x93D6;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_8X8_KHR: u32 = 0x93D7;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x5_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_10X5_KHR: u32 = 0x93D8;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x6_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_10X6_KHR: u32 = 0x93D9;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x8_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_10X8_KHR: u32 = 0x93DA;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_10X10_KHR: u32 = 0x93DB;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_12x10_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_12X10_KHR: u32 = 0x93DC;

    /// `WEBGL_compressed_texture_astc.COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR`.
    pub const COMPRESSED_SRGB8_ALPHA8_ASTC_12X12_KHR: u32 = 0x93DD;
}
