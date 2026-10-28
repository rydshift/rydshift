// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaDevices {
    /// `MediaDevices.ondevicechange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.devicechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondevicechange"))]
    pub fn ondevicechange(
        &self,
        feature: crate::web::sys::features::MediaDevicesOndevicechange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaDevices.ondevicechange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaDevices.devicechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondevicechange"))]
    pub fn set_ondevicechange(
        &self,
        feature: crate::web::sys::features::MediaDevicesOndevicechange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MediaDevices.enumerateDevices`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enumerateDevices", promise))]
    pub fn enumerate_devices(&self) -> Promised<Vec<MediaDeviceInfo>> {
        match self.absent {}
    }

    /// `MediaDevices.getSupportedConstraints`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSupportedConstraints"))]
    pub fn get_supported_constraints(&self) -> MediaTrackSupportedConstraints {
        match self.absent {}
    }

    /// `MediaDevices.getUserMedia`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getUserMedia", throws, promise))]
    pub fn get_user_media(&self) -> Promised<Result<MediaStream, JsError>> {
        match self.absent {}
    }

    /// `MediaDevices.getUserMedia`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getUserMedia", throws, promise))]
    pub fn get_user_media_with_constraints(
        &self,
        constraints: &MediaStreamConstraints,
    ) -> Promised<Result<MediaStream, JsError>> {
        let _ = constraints;
        match self.absent {}
    }
}

/// `MediaDeviceInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaDeviceInfo).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaDeviceInfo"))]
pub struct MediaDeviceInfo {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MediaDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaDeviceInfo {}

impl Handle for MediaDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaDeviceInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaDeviceInfo {
    /// `MediaDeviceInfo.deviceId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deviceId"))]
    pub fn device_id(&self) -> String {
        match self.absent {}
    }

    /// `MediaDeviceInfo.kind`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kind"))]
    pub fn kind(&self) -> MediaDeviceKind {
        match self.absent {}
    }

    /// `MediaDeviceInfo.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `MediaDeviceInfo.groupId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "groupId"))]
    pub fn group_id(&self) -> String {
        match self.absent {}
    }

    /// `MediaDeviceInfo.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> JsValue {
        match self.absent {}
    }
}

/// `InputDeviceInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/InputDeviceInfo).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InputDeviceInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "InputDeviceInfo"))]
pub struct InputDeviceInfo {
    pub(in crate::web::sys) parent: MediaDeviceInfo,
}

impl std::ops::Deref for InputDeviceInfo {
    type Target = MediaDeviceInfo;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MediaDeviceInfo {
        &self.parent
    }
}

impl Clone for InputDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for InputDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for InputDeviceInfo {}

impl Handle for InputDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for InputDeviceInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "InputDeviceInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl InputDeviceInfo {
    /// `InputDeviceInfo.getCapabilities`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InputDeviceInfo.getCapabilities`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCapabilities"))]
    pub fn get_capabilities(
        &self,
        feature: crate::web::sys::features::InputDeviceInfoGetCapabilities,
    ) -> MediaTrackCapabilities {
        let _ = feature;
        match self.absent {}
    }
}
