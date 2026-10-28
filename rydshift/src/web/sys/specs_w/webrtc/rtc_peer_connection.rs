// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `RTCPeerConnection`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCPeerConnection).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCPeerConnection"))]
pub struct RtcPeerConnection {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for RtcPeerConnection {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RtcPeerConnection {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcPeerConnection {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcPeerConnection {}

impl Handle for RtcPeerConnection {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcPeerConnection {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCPeerConnection"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcPeerConnection {
    /// `new RTCPeerConnection(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCPeerConnection", throws)
    )]
    pub fn new(scope: &Window) -> Result<RtcPeerConnection, JsError> {
        match scope.absent {}
    }

    /// `new RTCPeerConnection(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "RTCPeerConnection", throws)
    )]
    pub fn new_with_configuration(
        scope: &Window,
        configuration: &RtcConfiguration,
    ) -> Result<RtcPeerConnection, JsError> {
        let _ = configuration;
        match scope.absent {}
    }

    /// `RTCPeerConnection.createOffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createOffer", throws, promise))]
    pub fn create_offer(&self) -> Promised<Result<RtcSessionDescriptionInit, JsError>> {
        match self.absent {}
    }

    /// `RTCPeerConnection.createOffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createOffer", throws, promise))]
    pub fn create_offer_with_rtc_offer_options(
        &self,
        options: &RtcOfferOptions,
    ) -> Promised<Result<RtcSessionDescriptionInit, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `RTCPeerConnection.createAnswer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createAnswer", throws, promise))]
    pub fn create_answer(&self) -> Promised<Result<RtcSessionDescriptionInit, JsError>> {
        match self.absent {}
    }

    /// `RTCPeerConnection.createAnswer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createAnswer", throws, promise))]
    pub fn create_answer_with_rtc_answer_options(
        &self,
        options: &RtcAnswerOptions,
    ) -> Promised<Result<RtcSessionDescriptionInit, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `RTCPeerConnection.setLocalDescription`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setLocalDescription", throws, promise)
    )]
    pub fn set_local_description(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `RTCPeerConnection.setLocalDescription`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setLocalDescription", throws, promise)
    )]
    pub fn set_local_description_with_rtc_local_session_description_init(
        &self,
        description: &RtcLocalSessionDescriptionInit,
    ) -> Promised<Result<(), JsError>> {
        let _ = description;
        match self.absent {}
    }

    /// `RTCPeerConnection.localDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "localDescription"))]
    pub fn local_description(&self) -> Option<RtcSessionDescription> {
        match self.absent {}
    }

    /// `RTCPeerConnection.currentLocalDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentLocalDescription"))]
    pub fn current_local_description(&self) -> Option<RtcSessionDescription> {
        match self.absent {}
    }
}

impl RtcPeerConnection {
    /// `RTCPeerConnection.pendingLocalDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pendingLocalDescription"))]
    pub fn pending_local_description(&self) -> Option<RtcSessionDescription> {
        match self.absent {}
    }

    /// `RTCPeerConnection.setRemoteDescription`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setRemoteDescription", throws, promise)
    )]
    pub fn set_remote_description_with_rtc_session_description_init(
        &self,
        description: &RtcSessionDescriptionInit,
    ) -> Promised<Result<(), JsError>> {
        let _ = description;
        match self.absent {}
    }

    /// `RTCPeerConnection.remoteDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "remoteDescription"))]
    pub fn remote_description(&self) -> Option<RtcSessionDescription> {
        match self.absent {}
    }

    /// `RTCPeerConnection.currentRemoteDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentRemoteDescription"))]
    pub fn current_remote_description(&self) -> Option<RtcSessionDescription> {
        match self.absent {}
    }

    /// `RTCPeerConnection.pendingRemoteDescription`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pendingRemoteDescription"))]
    pub fn pending_remote_description(&self) -> Option<RtcSessionDescription> {
        match self.absent {}
    }

    /// `RTCPeerConnection.addIceCandidate`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "addIceCandidate", throws, promise)
    )]
    pub fn add_ice_candidate(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `RTCPeerConnection.addIceCandidate`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "addIceCandidate", throws, promise)
    )]
    pub fn add_ice_candidate_with_rtc_ice_candidate_init(
        &self,
        candidate: &RtcIceCandidateInit,
    ) -> Promised<Result<(), JsError>> {
        let _ = candidate;
        match self.absent {}
    }

    /// `RTCPeerConnection.signalingState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "signalingState"))]
    pub fn signaling_state(&self) -> RtcSignalingState {
        match self.absent {}
    }

    /// `RTCPeerConnection.iceGatheringState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "iceGatheringState"))]
    pub fn ice_gathering_state(&self) -> RtcIceGatheringState {
        match self.absent {}
    }

    /// `RTCPeerConnection.iceConnectionState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "iceConnectionState"))]
    pub fn ice_connection_state(&self) -> RtcIceConnectionState {
        match self.absent {}
    }
}
