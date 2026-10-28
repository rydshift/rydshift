// What `webxr-depth-sensing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.depthUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthUsage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthUsage"))]
    pub fn depth_usage(
        &self,
        feature: crate::web::sys::features::XrSessionDepthUsage,
    ) -> XrDepthUsage {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.depthDataFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthDataFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthDataFormat"))]
    pub fn depth_data_format(
        &self,
        feature: crate::web::sys::features::XrSessionDepthDataFormat,
    ) -> XrDepthDataFormat {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.depthType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthType"))]
    pub fn depth_type(
        &self,
        feature: crate::web::sys::features::XrSessionDepthType,
    ) -> Option<XrDepthType> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.depthActive`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthActive`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthActive"))]
    pub fn depth_active(
        &self,
        feature: crate::web::sys::features::XrSessionDepthActive,
    ) -> Option<bool> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.pauseDepthSensing`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.pauseDepthSensing`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pauseDepthSensing"))]
    pub fn pause_depth_sensing(
        &self,
        feature: crate::web::sys::features::XrSessionPauseDepthSensing,
    ) {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.resumeDepthSensing`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.resumeDepthSensing`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resumeDepthSensing"))]
    pub fn resume_depth_sensing(
        &self,
        feature: crate::web::sys::features::XrSessionResumeDepthSensing,
    ) {
        let _ = feature;
        match self.absent {}
    }
}

impl XrFrame {
    /// `XRFrame.getDepthInformation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getDepthInformation`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDepthInformation"))]
    pub fn get_depth_information(
        &self,
        feature: crate::web::sys::features::XrFrameGetDepthInformation,
        view: &XrView,
    ) -> Option<XrcpuDepthInformation> {
        let _ = (feature, view);
        match self.absent {}
    }
}

/// `XRDepthInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/XRDepthInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRDepthInformation"))]
pub struct XrDepthInformation {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrDepthInformation {}

impl Handle for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRDepthInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrDepthInformation {
    /// `XRDepthInformation.width`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `XRDepthInformation.height`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `XRDepthInformation.normDepthBufferFromNormView`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.normDepthBufferFromNormView`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "normDepthBufferFromNormView"))]
    pub fn norm_depth_buffer_from_norm_view(&self) -> XrRigidTransform {
        match self.absent {}
    }

    /// `XRDepthInformation.rawValueToMeters`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.rawValueToMeters`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rawValueToMeters"))]
    pub fn raw_value_to_meters(&self) -> f32 {
        match self.absent {}
    }
}

/// `XRCPUDepthInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/XRCPUDepthInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRCPUDepthInformation"))]
pub struct XrcpuDepthInformation {
    pub(in crate::web::sys) parent: XrDepthInformation,
}

impl std::ops::Deref for XrcpuDepthInformation {
    type Target = XrDepthInformation;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrDepthInformation {
        &self.parent
    }
}

impl Clone for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrcpuDepthInformation {}

impl Handle for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRCPUDepthInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
