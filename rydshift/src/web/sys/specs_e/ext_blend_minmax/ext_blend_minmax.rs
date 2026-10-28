// What `EXT_blend_minmax` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EXT_blend_minmax`: [MDN](https://developer.mozilla.org/docs/Web/API/EXT_blend_minmax).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EXT_blend_minmax"))]
pub struct ExtBlendMinmax {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ExtBlendMinmax {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtBlendMinmax {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtBlendMinmax {}

impl Handle for ExtBlendMinmax {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl ExtBlendMinmax {
    /// `EXT_blend_minmax.MIN_EXT`.
    pub const MIN_EXT: u32 = 0x8007;

    /// `EXT_blend_minmax.MAX_EXT`.
    pub const MAX_EXT: u32 = 0x8008;
}
