// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcPeerConnection {
    /// `RTCPeerConnection.onconnectionstatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnectionstatechange"))]
    pub fn set_onconnectionstatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.createOffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createOffer", throws, promise))]
    pub fn create_offer_with_rtc_session_description_callback_and_rtc_peer_connection_error_callback(
        &self,
        success_callback: &JsFunction,
        failure_callback: &JsFunction,
    ) -> Promised<Result<(), JsError>> {
        let _ = (success_callback, failure_callback);
        match self.absent {}
    }

    /// `RTCPeerConnection.createOffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createOffer", throws, promise))]
    pub fn create_offer_with_rtc_session_description_callback_and_rtc_peer_connection_error_callback_and_rtc_offer_options(
        &self,
        success_callback: &JsFunction,
        failure_callback: &JsFunction,
        options: &RtcOfferOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (success_callback, failure_callback, options);
        match self.absent {}
    }

    /// `RTCPeerConnection.setLocalDescription`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setLocalDescription", throws, promise)
    )]
    pub fn set_local_description_with_rtc_local_session_description_init_and_void_function_and_rtc_peer_connection_error_callback(
        &self,
        description: &RtcLocalSessionDescriptionInit,
        success_callback: &JsFunction,
        failure_callback: &JsFunction,
    ) -> Promised<Result<(), JsError>> {
        let _ = (description, success_callback, failure_callback);
        match self.absent {}
    }

    /// `RTCPeerConnection.createAnswer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createAnswer", throws, promise))]
    pub fn create_answer_with_rtc_session_description_callback_and_rtc_peer_connection_error_callback(
        &self,
        success_callback: &JsFunction,
        failure_callback: &JsFunction,
    ) -> Promised<Result<(), JsError>> {
        let _ = (success_callback, failure_callback);
        match self.absent {}
    }

    /// `RTCPeerConnection.setRemoteDescription`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setRemoteDescription", throws, promise)
    )]
    pub fn set_remote_description_with_rtc_session_description_init_and_void_function_and_rtc_peer_connection_error_callback(
        &self,
        description: &RtcSessionDescriptionInit,
        success_callback: &JsFunction,
        failure_callback: &JsFunction,
    ) -> Promised<Result<(), JsError>> {
        let _ = (description, success_callback, failure_callback);
        match self.absent {}
    }

    /// `RTCPeerConnection.addIceCandidate`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "addIceCandidate", throws, promise)
    )]
    pub fn add_ice_candidate_with_rtc_ice_candidate_init_and_void_function_and_rtc_peer_connection_error_callback(
        &self,
        candidate: &RtcIceCandidateInit,
        success_callback: &JsFunction,
        failure_callback: &JsFunction,
    ) -> Promised<Result<(), JsError>> {
        let _ = (candidate, success_callback, failure_callback);
        match self.absent {}
    }

    /// `RTCPeerConnection.generateCertificate`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            static_method = "RTCPeerConnection.generateCertificate",
            throws,
            promise
        )
    )]
    pub fn generate_certificate(
        scope: &Window,
        keygen_algorithm: AlgorithmIdentifier,
    ) -> Promised<Result<RtcCertificate, JsError>> {
        let _ = keygen_algorithm;
        match scope.absent {}
    }

    /// `RTCPeerConnection.getSenders`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSenders"))]
    pub fn get_senders(&self) -> Vec<RtcRtpSender> {
        match self.absent {}
    }

    /// `RTCPeerConnection.getReceivers`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getReceivers"))]
    pub fn get_receivers(&self) -> Vec<RtcRtpReceiver> {
        match self.absent {}
    }
}

impl RtcPeerConnection {
    /// `RTCPeerConnection.getTransceivers`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTransceivers"))]
    pub fn get_transceivers(&self) -> Vec<RtcRtpTransceiver> {
        match self.absent {}
    }

    /// `RTCPeerConnection.addTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addTrack", throws, variadic))]
    pub fn add_track(
        &self,
        track: &MediaStreamTrack,
        streams: &[MediaStream],
    ) -> Result<RtcRtpSender, RtcPeerConnectionAddTrackError> {
        let _ = (track, streams);
        match self.absent {}
    }

    /// `RTCPeerConnection.removeTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeTrack", throws))]
    pub fn remove_track(
        &self,
        sender: &RtcRtpSender,
    ) -> Result<(), RtcPeerConnectionRemoveTrackError> {
        let _ = sender;
        match self.absent {}
    }

    /// `RTCPeerConnection.addTransceiver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addTransceiver"))]
    pub fn add_transceiver(&self, track_or_kind: MediaStreamTrackOrString) -> RtcRtpTransceiver {
        let _ = track_or_kind;
        match self.absent {}
    }

    /// `RTCPeerConnection.addTransceiver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addTransceiver"))]
    pub fn add_transceiver_with_init(
        &self,
        track_or_kind: MediaStreamTrackOrString,
        init: &RtcRtpTransceiverInit,
    ) -> RtcRtpTransceiver {
        let _ = (track_or_kind, init);
        match self.absent {}
    }

    /// `RTCPeerConnection.ontrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontrack"))]
    pub fn ontrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `RTCPeerConnection.ontrack`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontrack"))]
    pub fn set_ontrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RTCPeerConnection.sctp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sctp"))]
    pub fn sctp(&self) -> Option<RtcSctpTransport> {
        match self.absent {}
    }

    /// `RTCPeerConnection.createDataChannel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createDataChannel", throws))]
    pub fn create_data_channel(
        &self,
        label: &str,
    ) -> Result<RtcDataChannel, RtcPeerConnectionCreateDataChannelError> {
        let _ = label;
        match self.absent {}
    }

    /// `RTCPeerConnection.createDataChannel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createDataChannel", throws))]
    pub fn create_data_channel_with_data_channel_dict(
        &self,
        label: &str,
        data_channel_dict: &RtcDataChannelInit,
    ) -> Result<RtcDataChannel, RtcPeerConnectionCreateDataChannelError> {
        let _ = (label, data_channel_dict);
        match self.absent {}
    }
}
