// What `webrtc-encoded-transform` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcEncodedAudioFrame {
    /// `new RTCEncodedAudioFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedAudioFrame.RTCEncodedAudioFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "RTCEncodedAudioFrame"))]
    pub fn new(scope: &Global, original_frame: &RtcEncodedAudioFrame) -> RtcEncodedAudioFrame {
        let _ = original_frame;
        match scope.absent {}
    }

    /// `new RTCEncodedAudioFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCEncodedAudioFrame.RTCEncodedAudioFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "RTCEncodedAudioFrame"))]
    pub fn new_with_options(
        scope: &Global,
        original_frame: &RtcEncodedAudioFrame,
        options: &RtcEncodedAudioFrameOptions,
    ) -> RtcEncodedAudioFrame {
        let _ = (original_frame, options);
        match scope.absent {}
    }

    /// `RTCEncodedAudioFrame.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `RTCEncodedAudioFrame.data`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "data"))]
    pub fn set_data(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCEncodedAudioFrame.getMetadata`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getMetadata"))]
    pub fn get_metadata(&self) -> RtcEncodedAudioFrameMetadata {
        match self.absent {}
    }
}

/// `RTCRtpScriptTransform`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCRtpScriptTransform).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransform`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCRtpScriptTransform"))]
pub struct RtcRtpScriptTransform {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcRtpScriptTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcRtpScriptTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcRtpScriptTransform {}

impl Handle for RtcRtpScriptTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcRtpScriptTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCRtpScriptTransform"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcRtpScriptTransform {
    /// `new RTCRtpScriptTransform(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransform.RTCRtpScriptTransform`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCRtpScriptTransform", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::RtcRtpScriptTransform,
        worker_or_worker_and_parameters: WorkerOrWorkerAndParameters,
    ) -> Result<RtcRtpScriptTransform, JsError> {
        let _ = (feature, worker_or_worker_and_parameters);
        match scope.absent {}
    }

    /// `new RTCRtpScriptTransform(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransform.RTCRtpScriptTransform`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCRtpScriptTransform", throws)
    )]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::web::sys::features::RtcRtpScriptTransform,
        worker_or_worker_and_parameters: WorkerOrWorkerAndParameters,
        options: &JsValue,
    ) -> Result<RtcRtpScriptTransform, JsError> {
        let _ = (feature, worker_or_worker_and_parameters, options);
        match scope.absent {}
    }

    /// `new RTCRtpScriptTransform(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransform.RTCRtpScriptTransform`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCRtpScriptTransform", throws)
    )]
    pub fn new_with_options_and_transfer(
        scope: &Window,
        feature: crate::web::sys::features::RtcRtpScriptTransform,
        worker_or_worker_and_parameters: WorkerOrWorkerAndParameters,
        options: &JsValue,
        transfer: &[JsValue],
    ) -> Result<RtcRtpScriptTransform, JsError> {
        let _ = (feature, worker_or_worker_and_parameters, options, transfer);
        match scope.absent {}
    }
}

/// `RTCRtpScriptTransformer`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCRtpScriptTransformer).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCRtpScriptTransformer"))]
pub struct RtcRtpScriptTransformer {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcRtpScriptTransformer {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcRtpScriptTransformer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcRtpScriptTransformer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcRtpScriptTransformer {}

impl Handle for RtcRtpScriptTransformer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcRtpScriptTransformer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCRtpScriptTransformer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
