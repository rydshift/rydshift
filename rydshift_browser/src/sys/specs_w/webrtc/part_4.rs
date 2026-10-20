// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcIceCandidate {
    /// `new RTCIceCandidate(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCIceCandidate", throws))]
    pub fn new(scope: &Window) -> Result<RtcIceCandidate, TypeError> {
        match scope.absent {}
    }

    /// `new RTCIceCandidate(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "RTCIceCandidate", throws))]
    pub fn new_with_candidate_init_dict(
        scope: &Window,
        candidate_init_dict: &RtcLocalIceCandidateInit,
    ) -> Result<RtcIceCandidate, TypeError> {
        let _ = candidate_init_dict;
        match scope.absent {}
    }

    /// `RTCIceCandidate.candidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "candidate"))]
    pub fn candidate(&self) -> String {
        match self.absent {}
    }

    /// `RTCIceCandidate.sdpMid`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sdpMid"))]
    pub fn sdp_mid(&self) -> Option<String> {
        match self.absent {}
    }

    /// `RTCIceCandidate.sdpMLineIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sdpMLineIndex"))]
    pub fn sdp_m_line_index(&self) -> Option<u16> {
        match self.absent {}
    }

    /// `RTCIceCandidate.foundation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.foundation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "foundation"))]
    pub fn foundation(
        &self,
        feature: crate::features::RtcIceCandidateFoundation,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.component`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.component`).
    #[cfg_attr(rydshift, rydshift::host(getter = "component"))]
    pub fn component(
        &self,
        feature: crate::features::RtcIceCandidateComponent,
    ) -> Option<RtcIceComponent> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.priority`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.priority`).
    #[cfg_attr(rydshift, rydshift::host(getter = "priority"))]
    pub fn priority(&self, feature: crate::features::RtcIceCandidatePriority) -> Option<u32> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.address`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.address`).
    #[cfg_attr(rydshift, rydshift::host(getter = "address"))]
    pub fn address(&self, feature: crate::features::RtcIceCandidateAddress) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.protocol`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.protocol`).
    #[cfg_attr(rydshift, rydshift::host(getter = "protocol"))]
    pub fn protocol(
        &self,
        feature: crate::features::RtcIceCandidateProtocol,
    ) -> Option<RtcIceProtocol> {
        let _ = feature;
        match self.absent {}
    }
}

impl RtcIceCandidate {
    /// `RTCIceCandidate.port`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.port`).
    #[cfg_attr(rydshift, rydshift::host(getter = "port"))]
    pub fn port(&self, feature: crate::features::RtcIceCandidatePort) -> Option<u16> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(
        &self,
        feature: crate::features::RtcIceCandidateType,
    ) -> Option<RtcIceCandidateType> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.tcpType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.tcpType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "tcpType"))]
    pub fn tcp_type(
        &self,
        feature: crate::features::RtcIceCandidateTcpType,
    ) -> Option<RtcIceTcpCandidateType> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.relatedAddress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.relatedAddress`).
    #[cfg_attr(rydshift, rydshift::host(getter = "relatedAddress"))]
    pub fn related_address(
        &self,
        feature: crate::features::RtcIceCandidateRelatedAddress,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.relatedPort`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.relatedPort`).
    #[cfg_attr(rydshift, rydshift::host(getter = "relatedPort"))]
    pub fn related_port(
        &self,
        feature: crate::features::RtcIceCandidateRelatedPort,
    ) -> Option<u16> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.usernameFragment`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "usernameFragment"))]
    pub fn username_fragment(&self) -> Option<String> {
        match self.absent {}
    }

    /// `RTCIceCandidate.relayProtocol`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceCandidate.relayProtocol`).
    #[cfg_attr(rydshift, rydshift::host(getter = "relayProtocol"))]
    pub fn relay_protocol(
        &self,
        feature: crate::features::RtcIceCandidateRelayProtocol,
    ) -> Option<RtcIceServerTransportProtocol> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.url`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceCandidate.url`).
    #[cfg_attr(rydshift, rydshift::host(getter = "url"))]
    pub fn url(&self, feature: crate::features::RtcIceCandidateUrl) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceCandidate.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self) -> RtcIceCandidateInit {
        match self.absent {}
    }
}
