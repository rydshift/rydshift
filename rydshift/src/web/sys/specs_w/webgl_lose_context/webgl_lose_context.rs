// What `WEBGL_lose_context` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WEBGL_lose_context`: [MDN](https://developer.mozilla.org/docs/Web/API/WEBGL_lose_context).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WEBGL_lose_context"))]
pub struct WebglLoseContext {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebglLoseContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebglLoseContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebglLoseContext {}

impl Handle for WebglLoseContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl WebglLoseContext {
    /// `WEBGL_lose_context.loseContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "loseContext"))]
    pub fn lose_context(&self) {
        match self.absent {}
    }

    /// `WEBGL_lose_context.restoreContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "restoreContext"))]
    pub fn restore_context(&self) {
        match self.absent {}
    }
}
