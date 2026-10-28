// What `WEBGL_debug_renderer_info` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_debug_renderer_info`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_debug_renderer_info).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WEBGL_debug_renderer_info"))]
pub struct WebglDebugRendererInfo {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglDebugRendererInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglDebugRendererInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglDebugRendererInfo {}

impl Handle for WebglDebugRendererInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglDebugRendererInfo {
    /// `WEBGL_debug_renderer_info.UNMASKED_VENDOR_WEBGL`.
    pub const UNMASKED_VENDOR_WEBGL: u32 = 0x9245;

    /// `WEBGL_debug_renderer_info.UNMASKED_RENDERER_WEBGL`.
    pub const UNMASKED_RENDERER_WEBGL: u32 = 0x9246;
}
