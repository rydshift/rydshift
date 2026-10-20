// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCRtpTransceiver`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCRtpTransceiver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCRtpTransceiver"))]
pub struct RtcRtpTransceiver {
    pub(in crate::sys) absent: Absent,
}

impl Clone for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcRtpTransceiver {}

impl Handle for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcRtpTransceiver {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCRtpTransceiver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcRtpTransceiver {
    /// `RTCRtpTransceiver.mid`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mid"))]
    pub fn mid(&self) -> Option<String> {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.sender`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sender"))]
    pub fn sender(&self) -> RtcRtpSender {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.receiver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "receiver"))]
    pub fn receiver(&self) -> RtcRtpReceiver {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.direction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "direction"))]
    pub fn direction(&self) -> RtcRtpTransceiverDirection {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.direction`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "direction", throws))]
    pub fn set_direction(
        &self,
        value: RtcRtpTransceiverDirection,
    ) -> Result<(), RtcRtpTransceiverSetDirectionError> {
        let _ = value;
        match self.absent {}
    }

    /// `RTCRtpTransceiver.currentDirection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "currentDirection"))]
    pub fn current_direction(&self) -> Option<RtcRtpTransceiverDirection> {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.stop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stop", throws))]
    pub fn stop(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `RTCRtpTransceiver.setCodecPreferences`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpTransceiver.setCodecPreferences`).
    #[cfg_attr(rydshift, rydshift::host(method = "setCodecPreferences"))]
    pub fn set_codec_preferences(
        &self,
        feature: crate::features::RtcRtpTransceiverSetCodecPreferences,
        codecs: &[RtcRtpCodec],
    ) {
        let _ = (feature, codecs);
        match self.absent {}
    }
}

/// `RTCDtlsTransport`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCDtlsTransport).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCDtlsTransport"))]
pub struct RtcDtlsTransport {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcDtlsTransport {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcDtlsTransport {}

impl Handle for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcDtlsTransport {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCDtlsTransport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
