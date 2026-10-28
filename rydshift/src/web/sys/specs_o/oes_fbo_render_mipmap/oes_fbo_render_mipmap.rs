// What `OES_fbo_render_mipmap` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OES_fbo_render_mipmap`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_fbo_render_mipmap).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_fbo_render_mipmap"))]
pub struct OesFboRenderMipmap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesFboRenderMipmap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesFboRenderMipmap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesFboRenderMipmap {}

impl Handle for OesFboRenderMipmap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}
