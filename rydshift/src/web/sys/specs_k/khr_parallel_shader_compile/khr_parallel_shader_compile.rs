// What `KHR_parallel_shader_compile` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `KHR_parallel_shader_compile`: [MDN](https://developer.mozilla.org/docs/Web/API/KHR_parallel_shader_compile).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.KHR_parallel_shader_compile`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "KHR_parallel_shader_compile")
)]
pub struct KhrParallelShaderCompile {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for KhrParallelShaderCompile {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for KhrParallelShaderCompile {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for KhrParallelShaderCompile {}

impl Handle for KhrParallelShaderCompile {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl KhrParallelShaderCompile {
    /// `KHR_parallel_shader_compile.COMPLETION_STATUS_KHR`.
    pub const COMPLETION_STATUS_KHR: u32 = 0x91B1;
}
