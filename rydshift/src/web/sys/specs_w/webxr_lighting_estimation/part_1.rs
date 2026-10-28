// What `webxr-lighting-estimation` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrWebGlBinding {
    /// `XRWebGLBinding.getReflectionCubeMap`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getReflectionCubeMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getReflectionCubeMap", throws))]
    pub fn get_reflection_cube_map(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingGetReflectionCubeMap,
        light_probe: &XrLightProbe,
    ) -> Result<Option<WebGlTexture>, InvalidStateError> {
        let _ = (feature, light_probe);
        match self.absent {}
    }
}

/// The dictionary `XRLightProbeInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct XrLightProbeInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "reflectionFormat"))]
    pub reflection_format: Option<XrReflectionFormat>,
}

/// The enumeration `XRReflectionFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrReflectionFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "srgba8"))]
    Srgba8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "rgba16f"))]
    Rgba16F,
}
