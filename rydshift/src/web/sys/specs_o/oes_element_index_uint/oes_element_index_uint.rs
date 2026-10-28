// What `OES_element_index_uint` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OES_element_index_uint`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_element_index_uint).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_element_index_uint"))]
pub struct OesElementIndexUint {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesElementIndexUint {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesElementIndexUint {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesElementIndexUint {}

impl Handle for OesElementIndexUint {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}
