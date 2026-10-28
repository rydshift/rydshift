// What `WEBGL_depth_texture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_depth_texture`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_depth_texture).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WEBGL_depth_texture"))]
pub struct WebglDepthTexture {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglDepthTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglDepthTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglDepthTexture {}

impl Handle for WebglDepthTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglDepthTexture {
    /// `WEBGL_depth_texture.UNSIGNED_INT_24_8_WEBGL`.
    pub const UNSIGNED_INT_24_8_WEBGL: u32 = 0x84FA;
}
