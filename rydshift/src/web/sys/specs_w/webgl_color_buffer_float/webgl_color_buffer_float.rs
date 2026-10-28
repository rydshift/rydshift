// What `WEBGL_color_buffer_float` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_color_buffer_float`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_color_buffer_float).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WEBGL_color_buffer_float"))]
pub struct WebglColorBufferFloat {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglColorBufferFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglColorBufferFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglColorBufferFloat {}

impl Handle for WebglColorBufferFloat {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglColorBufferFloat {
    /// `WEBGL_color_buffer_float.RGBA32F_EXT`.
    pub const RGBA32F_EXT: u32 = 0x8814;

    /// `WEBGL_color_buffer_float.FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT`.
    pub const FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT: u32 = 0x8211;

    /// `WEBGL_color_buffer_float.UNSIGNED_NORMALIZED_EXT`.
    pub const UNSIGNED_NORMALIZED_EXT: u32 = 0x8C17;
}
