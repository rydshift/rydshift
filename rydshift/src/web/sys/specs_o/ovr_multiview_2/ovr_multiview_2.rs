// What `OVR_multiview2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OVR_multiview2`: [MDN](https://developer.mozilla.org/docs/Web/API/OVR_multiview2).
/// Shipped by Blink, not by every engine (browser-compat-data `api.OVR_multiview2`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OVR_multiview2"))]
pub struct OvrMultiview2 {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OvrMultiview2 {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OvrMultiview2 {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OvrMultiview2 {}

impl Handle for OvrMultiview2 {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl OvrMultiview2 {
    /// `OVR_multiview2.framebufferTextureMultiviewOVR`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.OVR_multiview2.framebufferTextureMultiviewOVR`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "framebufferTextureMultiviewOVR")
    )]
    pub fn framebuffer_texture_multiview_ovr(
        &self,
        target: u32,
        attachment: u32,
        texture: Option<&WebGlTexture>,
        level: i32,
        base_view_index: i32,
        num_views: i32,
    ) {
        let _ = (
            target,
            attachment,
            texture,
            level,
            base_view_index,
            num_views,
        );
        match self.absent {}
    }
}

impl OvrMultiview2 {
    /// `OVR_multiview2.FRAMEBUFFER_ATTACHMENT_TEXTURE_NUM_VIEWS_OVR`.
    pub const FRAMEBUFFER_ATTACHMENT_TEXTURE_NUM_VIEWS_OVR: u32 = 0x9630;

    /// `OVR_multiview2.FRAMEBUFFER_ATTACHMENT_TEXTURE_BASE_VIEW_INDEX_OVR`.
    pub const FRAMEBUFFER_ATTACHMENT_TEXTURE_BASE_VIEW_INDEX_OVR: u32 = 0x9632;

    /// `OVR_multiview2.MAX_VIEWS_OVR`.
    pub const MAX_VIEWS_OVR: u32 = 0x9631;

    /// `OVR_multiview2.FRAMEBUFFER_INCOMPLETE_VIEW_TARGETS_OVR`.
    pub const FRAMEBUFFER_INCOMPLETE_VIEW_TARGETS_OVR: u32 = 0x9633;
}
