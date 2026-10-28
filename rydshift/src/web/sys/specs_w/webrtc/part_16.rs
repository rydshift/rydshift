// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcError {
    /// `new RTCError(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError.RTCError`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "RTCError"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::RtcError,
        init: &RtcErrorInit,
    ) -> RtcError {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `new RTCError(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError.RTCError`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "RTCError"))]
    pub fn new_with_message(
        scope: &Window,
        feature: crate::web::sys::features::RtcError,
        init: &RtcErrorInit,
        message: &str,
    ) -> RtcError {
        let _ = (feature, init, message);
        match scope.absent {}
    }

    /// `RTCError.errorDetail`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError.errorDetail`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "errorDetail"))]
    pub fn error_detail(&self) -> RtcErrorDetailType {
        match self.absent {}
    }

    /// `RTCError.sdpLineNumber`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError.sdpLineNumber`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sdpLineNumber"))]
    pub fn sdp_line_number(&self) -> Option<i32> {
        match self.absent {}
    }

    /// `RTCError.sctpCauseCode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError.sctpCauseCode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sctpCauseCode"))]
    pub fn sctp_cause_code(&self) -> Option<i32> {
        match self.absent {}
    }

    /// `RTCError.receivedAlert`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError.receivedAlert`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "receivedAlert"))]
    pub fn received_alert(&self) -> Option<u32> {
        match self.absent {}
    }

    /// `RTCError.sentAlert`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError.sentAlert`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sentAlert"))]
    pub fn sent_alert(&self) -> Option<u32> {
        match self.absent {}
    }
}

/// `RTCErrorEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCErrorEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCErrorEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCErrorEvent"))]
pub struct RtcErrorEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for RtcErrorEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcErrorEvent {}

impl Handle for RtcErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCErrorEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcErrorEvent {
    /// `new RTCErrorEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCErrorEvent.RTCErrorEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "RTCErrorEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::RtcErrorEvent,
        type_: &str,
        event_init_dict: &RtcErrorEventInit,
    ) -> RtcErrorEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `RTCErrorEvent.error`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCErrorEvent.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> RtcError {
        match self.absent {}
    }
}

/// The dictionary `RTCConfiguration`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iceServers"))]
    pub ice_servers: Option<Vec<RtcIceServer>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iceTransportPolicy"))]
    pub ice_transport_policy: Option<RtcIceTransportPolicy>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bundlePolicy"))]
    pub bundle_policy: Option<RtcBundlePolicy>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rtcpMuxPolicy"))]
    pub rtcp_mux_policy: Option<RtcRtcpMuxPolicy>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "certificates"))]
    pub certificates: Option<Vec<RtcCertificate>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iceCandidatePoolSize"))]
    pub ice_candidate_pool_size: Option<
        crate::web::host::Detected<
            crate::web::sys::features::RtcConfigurationIceCandidatePoolSize,
            u8,
        >,
    >,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "peerIdentity"))]
    pub peer_identity: Option<String>,
}

/// The dictionary `RTCSessionDescriptionInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct RtcSessionDescriptionInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: RtcSdpType,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sdp"))]
    pub sdp: Option<String>,
}
