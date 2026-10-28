// What `EXT_frag_depth` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_frag_depth`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_frag_depth).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_frag_depth`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EXT_frag_depth"))]
pub struct ExtFragDepth {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtFragDepth {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtFragDepth {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtFragDepth {}

impl Handle for ExtFragDepth {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}
