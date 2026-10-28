// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcPeerConnection {
    /// `RTCPeerConnection.connectionState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connectionState"))]
    pub fn connection_state(&self) -> RtcPeerConnectionState {
        match self.absent {}
    }

    /// `RTCPeerConnection.canTrickleIceCandidates`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canTrickleIceCandidates"))]
    pub fn can_trickle_ice_candidates(&self) -> Option<bool> {
        match self.absent {}
    }

    /// `RTCPeerConnection.restartIce`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "restartIce"))]
    pub fn restart_ice(&self) {
        match self.absent {}
    }

    /// `RTCPeerConnection.getConfiguration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getConfiguration"))]
    pub fn get_configuration(&self) -> RtcConfiguration {
        match self.absent {}
    }

    /// `RTCPeerConnection.setConfiguration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setConfiguration", throws))]
    pub fn set_configuration(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `RTCPeerConnection.setConfiguration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setConfiguration", throws))]
    pub fn set_configuration_with_configuration(
        &self,
        configuration: &RtcConfiguration,
    ) -> Result<(), InvalidStateError> {
        let _ = configuration;
        match self.absent {}
    }

    /// `RTCPeerConnection.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `RTCPeerConnection.onnegotiationneeded`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onnegotiationneeded"))]
    pub fn onnegotiationneeded(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCPeerConnection.onnegotiationneeded`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onnegotiationneeded"))]
    pub fn set_onnegotiationneeded(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.onicecandidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onicecandidate"))]
    pub fn onicecandidate(&self) -> JsValue {
        match self.absent {}
    }
}

impl RtcPeerConnection {
    /// `RTCPeerConnection.onicecandidate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onicecandidate"))]
    pub fn set_onicecandidate(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.onicecandidateerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnection.icecandidateerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onicecandidateerror"))]
    pub fn onicecandidateerror(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionOnicecandidateerror,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCPeerConnection.onicecandidateerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnection.icecandidateerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onicecandidateerror"))]
    pub fn set_onicecandidateerror(
        &self,
        feature: crate::web::sys::features::RtcPeerConnectionOnicecandidateerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `RTCPeerConnection.onsignalingstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsignalingstatechange"))]
    pub fn onsignalingstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCPeerConnection.onsignalingstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsignalingstatechange"))]
    pub fn set_onsignalingstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.oniceconnectionstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oniceconnectionstatechange"))]
    pub fn oniceconnectionstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCPeerConnection.oniceconnectionstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oniceconnectionstatechange"))]
    pub fn set_oniceconnectionstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.onicegatheringstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onicegatheringstatechange"))]
    pub fn onicegatheringstatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCPeerConnection.onicegatheringstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onicegatheringstatechange"))]
    pub fn set_onicegatheringstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.onconnectionstatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnectionstatechange"))]
    pub fn onconnectionstatechange(&self) -> JsValue {
        match self.absent {}
    }
}
