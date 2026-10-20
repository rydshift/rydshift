// What `webxr-depth-sensing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.depthUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthUsage`).
    #[cfg_attr(rydshift, rydshift::host(getter = "depthUsage"))]
    pub fn depth_usage(&self, feature: crate::features::XrSessionDepthUsage) -> XrDepthUsage {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.depthDataFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthDataFormat`).
    #[cfg_attr(rydshift, rydshift::host(getter = "depthDataFormat"))]
    pub fn depth_data_format(
        &self,
        feature: crate::features::XrSessionDepthDataFormat,
    ) -> XrDepthDataFormat {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.depthType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "depthType"))]
    pub fn depth_type(&self, feature: crate::features::XrSessionDepthType) -> Option<XrDepthType> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.depthActive`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthActive`).
    #[cfg_attr(rydshift, rydshift::host(getter = "depthActive"))]
    pub fn depth_active(&self, feature: crate::features::XrSessionDepthActive) -> Option<bool> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.pauseDepthSensing`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.pauseDepthSensing`).
    #[cfg_attr(rydshift, rydshift::host(method = "pauseDepthSensing"))]
    pub fn pause_depth_sensing(&self, feature: crate::features::XrSessionPauseDepthSensing) {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.resumeDepthSensing`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.resumeDepthSensing`).
    #[cfg_attr(rydshift, rydshift::host(method = "resumeDepthSensing"))]
    pub fn resume_depth_sensing(&self, feature: crate::features::XrSessionResumeDepthSensing) {
        let _ = feature;
        match self.absent {}
    }
}

impl XrFrame {
    /// `XRFrame.getDepthInformation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getDepthInformation`).
    #[cfg_attr(rydshift, rydshift::host(method = "getDepthInformation"))]
    pub fn get_depth_information(
        &self,
        feature: crate::features::XrFrameGetDepthInformation,
        view: &XrView,
    ) -> Option<XrcpuDepthInformation> {
        let _ = (feature, view);
        match self.absent {}
    }
}

impl XrWebGlBinding {
    /// `XRWebGLBinding.getDepthInformation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getDepthInformation`).
    #[cfg_attr(rydshift, rydshift::host(method = "getDepthInformation"))]
    pub fn get_depth_information(
        &self,
        feature: crate::features::XrWebGlBindingGetDepthInformation,
        view: &XrView,
    ) -> Option<XrWebGlDepthInformation> {
        let _ = (feature, view);
        match self.absent {}
    }
}

/// The enumeration `XRDepthUsage`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrDepthUsage {
    #[cfg_attr(rydshift, rydshift::host(value = "cpu-optimized"))]
    CpuOptimized,
    #[cfg_attr(rydshift, rydshift::host(value = "gpu-optimized"))]
    GpuOptimized,
}

/// The enumeration `XRDepthDataFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrDepthDataFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "luminance-alpha"))]
    LuminanceAlpha,
    #[cfg_attr(rydshift, rydshift::host(value = "float32"))]
    Float32,
    #[cfg_attr(rydshift, rydshift::host(value = "unsigned-short"))]
    UnsignedShort,
}

/// The enumeration `XRDepthType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrDepthType {
    #[cfg_attr(rydshift, rydshift::host(value = "raw"))]
    Raw,
    #[cfg_attr(rydshift, rydshift::host(value = "smooth"))]
    Smooth,
}

/// The dictionary `XRDepthStateInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrDepthStateInit {
    #[cfg_attr(rydshift, rydshift::host(member = "usagePreference"))]
    pub usage_preference: Vec<XrDepthUsage>,
    #[cfg_attr(rydshift, rydshift::host(member = "dataFormatPreference"))]
    pub data_format_preference: Vec<XrDepthDataFormat>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthTypeRequest"))]
    pub depth_type_request: Option<Vec<XrDepthType>>,
    #[cfg_attr(rydshift, rydshift::host(member = "matchDepthView"))]
    pub match_depth_view: Option<bool>,
}
