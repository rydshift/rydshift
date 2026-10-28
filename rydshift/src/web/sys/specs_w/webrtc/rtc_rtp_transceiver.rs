// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCRtpTransceiver`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCRtpTransceiver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCRtpTransceiver"))]
pub struct RtcRtpTransceiver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcRtpTransceiver {}

impl Handle for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCRtpTransceiver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcRtpTransceiver {
    /// `RTCRtpTransceiver.mid`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mid"))]
    pub fn mid(&self) -> Option<String> {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.sender`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sender"))]
    pub fn sender(&self) -> RtcRtpSender {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.receiver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "receiver"))]
    pub fn receiver(&self) -> RtcRtpReceiver {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.direction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(&self) -> RtcRtpTransceiverDirection {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.direction`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "direction", throws))]
    pub fn set_direction(
        &self,
        value: RtcRtpTransceiverDirection,
    ) -> Result<(), RtcRtpTransceiverSetDirectionError> {
        let _ = value;
        match self.absent {}
    }

    /// `RTCRtpTransceiver.currentDirection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentDirection"))]
    pub fn current_direction(&self) -> Option<RtcRtpTransceiverDirection> {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.stop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop", throws))]
    pub fn stop(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.setCodecPreferences`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpTransceiver.setCodecPreferences`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setCodecPreferences"))]
    pub fn set_codec_preferences(
        &self,
        feature: crate::web::sys::features::RtcRtpTransceiverSetCodecPreferences,
        codecs: &[RtcRtpCodec],
    ) {
        let _ = (feature, codecs);
        match self.absent {}
    }
}

/// `RTCDtlsTransport`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCDtlsTransport).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCDtlsTransport"))]
pub struct RtcDtlsTransport {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcDtlsTransport {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcDtlsTransport {}

impl Handle for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCDtlsTransport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
