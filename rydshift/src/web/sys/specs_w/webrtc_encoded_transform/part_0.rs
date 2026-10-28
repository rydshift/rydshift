// What `webrtc-encoded-transform` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DedicatedWorkerGlobalScope {
    /// `DedicatedWorkerGlobalScope.onrtctransform`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DedicatedWorkerGlobalScope.rtctransform_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onrtctransform"))]
    pub fn onrtctransform(
        &self,
        feature: crate::web::sys::features::DedicatedWorkerGlobalScopeOnrtctransform,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `DedicatedWorkerGlobalScope.onrtctransform`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DedicatedWorkerGlobalScope.rtctransform_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onrtctransform"))]
    pub fn set_onrtctransform(
        &self,
        feature: crate::web::sys::features::DedicatedWorkerGlobalScopeOnrtctransform,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `RTCEncodedVideoFrame`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCEncodedVideoFrame).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCEncodedVideoFrame"))]
pub struct RtcEncodedVideoFrame {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcEncodedVideoFrame {}

impl Handle for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcEncodedVideoFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCEncodedVideoFrame"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcEncodedVideoFrame {
    /// `new RTCEncodedVideoFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedVideoFrame.RTCEncodedVideoFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "RTCEncodedVideoFrame"))]
    pub fn new(scope: &Global, original_frame: &RtcEncodedVideoFrame) -> RtcEncodedVideoFrame {
        let _ = original_frame;
        match scope.absent {}
    }

    /// `new RTCEncodedVideoFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedVideoFrame.RTCEncodedVideoFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "RTCEncodedVideoFrame"))]
    pub fn new_with_options(
        scope: &Global,
        original_frame: &RtcEncodedVideoFrame,
        options: &RtcEncodedVideoFrameOptions,
    ) -> RtcEncodedVideoFrame {
        let _ = (original_frame, options);
        match scope.absent {}
    }

    /// `RTCEncodedVideoFrame.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> EncodedVideoChunkType {
        match self.absent {}
    }

    /// `RTCEncodedVideoFrame.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `RTCEncodedVideoFrame.data`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "data"))]
    pub fn set_data(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCEncodedVideoFrame.getMetadata`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getMetadata"))]
    pub fn get_metadata(&self) -> RtcEncodedVideoFrameMetadata {
        match self.absent {}
    }
}

/// `RTCEncodedAudioFrame`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCEncodedAudioFrame).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCEncodedAudioFrame"))]
pub struct RtcEncodedAudioFrame {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcEncodedAudioFrame {}

impl Handle for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcEncodedAudioFrame {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCEncodedAudioFrame"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
