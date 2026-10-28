// What `webxr-depth-sensing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrcpuDepthInformation {
    /// `XRCPUDepthInformation.data`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation.data`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `XRCPUDepthInformation.getDepthInMeters`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation.getDepthInMeters`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDepthInMeters"))]
    pub fn get_depth_in_meters(&self, x: f32, y: f32) -> f32 {
        let _ = (x, y);
        match self.absent {}
    }
}

/// `XRWebGLDepthInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/XRWebGLDepthInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLDepthInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRWebGLDepthInformation"))]
pub struct XrWebGlDepthInformation {
    pub(in crate::web::sys) parent: XrDepthInformation,
}

impl std::ops::Deref for XrWebGlDepthInformation {
    type Target = XrDepthInformation;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrDepthInformation {
        &self.parent
    }
}

impl Clone for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrWebGlDepthInformation {}

impl Handle for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRWebGLDepthInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrWebGlDepthInformation {
    /// `XRWebGLDepthInformation.texture`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLDepthInformation.texture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "texture"))]
    pub fn texture(&self) -> WebGlTexture {
        match self.absent {}
    }
}

impl XrWebGlBinding {
    /// `XRWebGLBinding.getDepthInformation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getDepthInformation`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDepthInformation"))]
    pub fn get_depth_information(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingGetDepthInformation,
        view: &XrView,
    ) -> Option<XrWebGlDepthInformation> {
        let _ = (feature, view);
        match self.absent {}
    }
}

/// The enumeration `XRDepthUsage`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrDepthUsage {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "cpu-optimized"))]
    CpuOptimized,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "gpu-optimized"))]
    GpuOptimized,
}

/// The enumeration `XRDepthDataFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrDepthDataFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "luminance-alpha"))]
    LuminanceAlpha,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "float32"))]
    Float32,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unsigned-short"))]
    UnsignedShort,
}

/// The enumeration `XRDepthType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrDepthType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "raw"))]
    Raw,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "smooth"))]
    Smooth,
}

/// The dictionary `XRDepthStateInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrDepthStateInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usagePreference"))]
    pub usage_preference: Vec<XrDepthUsage>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dataFormatPreference"))]
    pub data_format_preference: Vec<XrDepthDataFormat>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthTypeRequest"))]
    pub depth_type_request: Option<Vec<XrDepthType>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "matchDepthView"))]
    pub match_depth_view: Option<bool>,
}
