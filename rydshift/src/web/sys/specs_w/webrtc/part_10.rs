// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcIceTransport {
    /// `RTCIceTransport.role`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.RTCIceTransport.role`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "role"))]
    pub fn role(&self, feature: crate::web::sys::features::RtcIceTransportRole) -> RtcIceRole {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.state`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> RtcIceTransportState {
        match self.absent {}
    }

    /// `RTCIceTransport.gatheringState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.gatheringState`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gatheringState"))]
    pub fn gathering_state(
        &self,
        feature: crate::web::sys::features::RtcIceTransportGatheringState,
    ) -> RtcIceGathererState {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.getLocalCandidates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getLocalCandidates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getLocalCandidates"))]
    pub fn get_local_candidates(
        &self,
        feature: crate::web::sys::features::RtcIceTransportGetLocalCandidates,
    ) -> Vec<RtcIceCandidate> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.getRemoteCandidates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getRemoteCandidates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRemoteCandidates"))]
    pub fn get_remote_candidates(
        &self,
        feature: crate::web::sys::features::RtcIceTransportGetRemoteCandidates,
    ) -> Vec<RtcIceCandidate> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.getSelectedCandidatePair`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.getSelectedCandidatePair`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSelectedCandidatePair"))]
    pub fn get_selected_candidate_pair(
        &self,
        feature: crate::web::sys::features::RtcIceTransportGetSelectedCandidatePair,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.getLocalParameters`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getLocalParameters`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getLocalParameters"))]
    pub fn get_local_parameters(
        &self,
        feature: crate::web::sys::features::RtcIceTransportGetLocalParameters,
    ) -> Option<RtcIceParameters> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.getRemoteParameters`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getRemoteParameters`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRemoteParameters"))]
    pub fn get_remote_parameters(
        &self,
        feature: crate::web::sys::features::RtcIceTransportGetRemoteParameters,
    ) -> Option<RtcIceParameters> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.onstatechange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.statechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstatechange"))]
    pub fn onstatechange(
        &self,
        feature: crate::web::sys::features::RtcIceTransportOnstatechange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.onstatechange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.statechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstatechange"))]
    pub fn set_onstatechange(
        &self,
        feature: crate::web::sys::features::RtcIceTransportOnstatechange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl RtcIceTransport {
    /// `RTCIceTransport.ongatheringstatechange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.gatheringstatechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongatheringstatechange"))]
    pub fn ongatheringstatechange(
        &self,
        feature: crate::web::sys::features::RtcIceTransportOngatheringstatechange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.ongatheringstatechange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.gatheringstatechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongatheringstatechange"))]
    pub fn set_ongatheringstatechange(
        &self,
        feature: crate::web::sys::features::RtcIceTransportOngatheringstatechange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `RTCIceTransport.onselectedcandidatepairchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.selectedcandidatepairchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onselectedcandidatepairchange"))]
    pub fn onselectedcandidatepairchange(
        &self,
        feature: crate::web::sys::features::RtcIceTransportOnselectedcandidatepairchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCIceTransport.onselectedcandidatepairchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.selectedcandidatepairchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onselectedcandidatepairchange"))]
    pub fn set_onselectedcandidatepairchange(
        &self,
        feature: crate::web::sys::features::RtcIceTransportOnselectedcandidatepairchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
