// What `OES_standard_derivatives` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `OES_standard_derivatives`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_standard_derivatives).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_standard_derivatives"))]
pub struct OesStandardDerivatives {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesStandardDerivatives {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesStandardDerivatives {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesStandardDerivatives {}

impl Handle for OesStandardDerivatives {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl OesStandardDerivatives {
    /// `OES_standard_derivatives.FRAGMENT_SHADER_DERIVATIVE_HINT_OES`.
    pub const FRAGMENT_SHADER_DERIVATIVE_HINT_OES: u32 = 0x8B8B;
}
