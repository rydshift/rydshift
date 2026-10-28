// What `EXT_sRGB` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_sRGB`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_sRGB).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EXT_sRGB"))]
pub struct ExtSRgb {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtSRgb {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtSRgb {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtSRgb {}

impl Handle for ExtSRgb {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtSRgb {
    /// `EXT_sRGB.SRGB_EXT`.
    pub const SRGB_EXT: u32 = 0x8C40;

    /// `EXT_sRGB.SRGB_ALPHA_EXT`.
    pub const SRGB_ALPHA_EXT: u32 = 0x8C42;

    /// `EXT_sRGB.SRGB8_ALPHA8_EXT`.
    pub const SRGB8_ALPHA8_EXT: u32 = 0x8C43;

    /// `EXT_sRGB.FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING_EXT`.
    pub const FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING_EXT: u32 = 0x8210;
}
