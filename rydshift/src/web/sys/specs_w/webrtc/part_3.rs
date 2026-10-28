// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcPeerConnection {
    /// `RTCPeerConnection.ondatachannel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondatachannel"))]
    pub fn ondatachannel(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCPeerConnection.ondatachannel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondatachannel"))]
    pub fn set_ondatachannel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.getStats`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getStats", throws, promise))]
    pub fn get_stats(&self) -> Promised<Result<RtcStatsReport, InvalidAccessError>> {
        match self.absent {}
    }

    /// `RTCPeerConnection.getStats`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getStats", throws, promise))]
    pub fn get_stats_with_selector(
        &self,
        selector: Option<&MediaStreamTrack>,
    ) -> Promised<Result<RtcStatsReport, InvalidAccessError>> {
        let _ = selector;
        match self.absent {}
    }
}

/// `RTCSessionDescription`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCSessionDescription).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCSessionDescription"))]
pub struct RtcSessionDescription {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcSessionDescription {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcSessionDescription {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcSessionDescription {}

impl Handle for RtcSessionDescription {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcSessionDescription {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCSessionDescription"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcSessionDescription {
    /// `new RTCSessionDescription(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCSessionDescription.RTCSessionDescription`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCSessionDescription", throws)
    )]
    pub fn new(
        scope: &Window,
        description_init_dict: &RtcSessionDescriptionInit,
    ) -> Result<RtcSessionDescription, JsError> {
        let _ = description_init_dict;
        match scope.absent {}
    }

    /// `RTCSessionDescription.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> RtcSdpType {
        match self.absent {}
    }

    /// `RTCSessionDescription.sdp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sdp"))]
    pub fn sdp(&self) -> String {
        match self.absent {}
    }

    /// `RTCSessionDescription.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> RtcSessionDescriptionInit {
        match self.absent {}
    }
}

/// `RTCIceCandidate`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCIceCandidate).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCIceCandidate"))]
pub struct RtcIceCandidate {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcIceCandidate {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcIceCandidate {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcIceCandidate {}

impl Handle for RtcIceCandidate {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcIceCandidate {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCIceCandidate"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
