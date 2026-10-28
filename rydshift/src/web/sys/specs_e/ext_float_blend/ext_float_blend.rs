// What `EXT_float_blend` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_float_blend`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_float_blend).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_float_blend`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EXT_float_blend"))]
pub struct ExtFloatBlend {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtFloatBlend {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtFloatBlend {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtFloatBlend {}

impl Handle for ExtFloatBlend {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}
