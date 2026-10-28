// What `EXT_color_buffer_half_float` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_color_buffer_half_float`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_color_buffer_half_float).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "EXT_color_buffer_half_float")
)]
pub struct ExtColorBufferHalfFloat {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtColorBufferHalfFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtColorBufferHalfFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtColorBufferHalfFloat {}

impl Handle for ExtColorBufferHalfFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtColorBufferHalfFloat {
    /// `EXT_color_buffer_half_float.RGBA16F_EXT`.
    pub const RGBA16F_EXT: u32 = 0x881A;

    /// `EXT_color_buffer_half_float.RGB16F_EXT`.
    pub const RGB16F_EXT: u32 = 0x881B;

    /// `EXT_color_buffer_half_float.FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT`.
    pub const FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT: u32 = 0x8211;

    /// `EXT_color_buffer_half_float.UNSIGNED_NORMALIZED_EXT`.
    pub const UNSIGNED_NORMALIZED_EXT: u32 = 0x8C17;
}
