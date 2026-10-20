// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCIceCandidatePair`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCIceCandidatePair).
/// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCIceCandidatePair`).
#[cfg_attr(rydshift, rydshift::host(interface = "RTCIceCandidatePair"))]
pub struct RtcIceCandidatePair {
    pub(in crate::sys) absent: Absent,
}

impl Clone for RtcIceCandidatePair {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcIceCandidatePair {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcIceCandidatePair {}

impl Handle for RtcIceCandidatePair {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcIceCandidatePair {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCIceCandidatePair"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcIceCandidatePair {
    /// `RTCIceCandidatePair.local`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCIceCandidatePair.local`).
    #[cfg_attr(rydshift, rydshift::host(getter = "local"))]
    pub fn local(&self) -> RtcIceCandidate {
        match self.absent {}
    }

    /// `RTCIceCandidatePair.remote`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCIceCandidatePair.remote`).
    #[cfg_attr(rydshift, rydshift::host(getter = "remote"))]
    pub fn remote(&self) -> RtcIceCandidate {
        match self.absent {}
    }
}

/// `RTCTrackEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCTrackEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCTrackEvent"))]
pub struct RtcTrackEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for RtcTrackEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcTrackEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcTrackEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcTrackEvent {}

impl Handle for RtcTrackEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcTrackEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCTrackEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcTrackEvent {
    /// `new RTCTrackEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCTrackEvent", throws))]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &RtcTrackEventInit,
    ) -> Result<RtcTrackEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `RTCTrackEvent.receiver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "receiver"))]
    pub fn receiver(&self) -> RtcRtpReceiver {
        match self.absent {}
    }

    /// `RTCTrackEvent.track`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "track"))]
    pub fn track(&self) -> MediaStreamTrack {
        match self.absent {}
    }

    /// `RTCTrackEvent.streams`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "streams"))]
    pub fn streams(&self) -> Vec<MediaStream> {
        match self.absent {}
    }

    /// `RTCTrackEvent.transceiver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "transceiver"))]
    pub fn transceiver(&self) -> RtcRtpTransceiver {
        match self.absent {}
    }
}

/// `RTCSctpTransport`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCSctpTransport).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCSctpTransport"))]
pub struct RtcSctpTransport {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcSctpTransport {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcSctpTransport {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcSctpTransport {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcSctpTransport {}

impl Handle for RtcSctpTransport {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcSctpTransport {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCSctpTransport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
