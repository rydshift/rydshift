// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcRtpSender {
    /// `RTCRtpSender.track`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> Option<MediaStreamTrack> {
        match self.absent {}
    }

    /// `RTCRtpSender.transport`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transport"))]
    pub fn transport(&self) -> Option<RtcDtlsTransport> {
        match self.absent {}
    }

    /// `RTCRtpSender.getCapabilities`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "RTCRtpSender.getCapabilities")
    )]
    pub fn get_capabilities(scope: &Window, kind: &str) -> Option<RtcRtpCapabilities> {
        let _ = kind;
        match scope.absent {}
    }

    /// `RTCRtpSender.setParameters`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setParameters", throws, promise)
    )]
    pub fn set_parameters(
        &self,
        parameters: &RtcRtpSendParameters,
    ) -> Promised<Result<(), JsError>> {
        let _ = parameters;
        match self.absent {}
    }

    /// `RTCRtpSender.setParameters`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setParameters", throws, promise)
    )]
    pub fn set_parameters_with_set_parameter_options(
        &self,
        parameters: &RtcRtpSendParameters,
        set_parameter_options: &RtcSetParameterOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (parameters, set_parameter_options);
        match self.absent {}
    }

    /// `RTCRtpSender.getParameters`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getParameters"))]
    pub fn get_parameters(&self) -> RtcRtpSendParameters {
        match self.absent {}
    }

    /// `RTCRtpSender.replaceTrack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceTrack", throws, promise))]
    pub fn replace_track(
        &self,
        with_track: Option<&MediaStreamTrack>,
    ) -> Promised<Result<(), JsError>> {
        let _ = with_track;
        match self.absent {}
    }

    /// `RTCRtpSender.setStreams`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setStreams", throws, variadic))]
    pub fn set_streams(&self, streams: &[MediaStream]) -> Result<(), InvalidStateError> {
        let _ = streams;
        match self.absent {}
    }

    /// `RTCRtpSender.getStats`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getStats", promise))]
    pub fn get_stats(&self) -> Promised<RtcStatsReport> {
        match self.absent {}
    }

    /// `RTCRtpSender.dtmf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dtmf"))]
    pub fn dtmf(&self) -> Option<RtcdtmfSender> {
        match self.absent {}
    }
}

/// `RTCRtpReceiver`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCRtpReceiver).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RTCRtpReceiver"))]
pub struct RtcRtpReceiver {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for RtcRtpReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcRtpReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcRtpReceiver {}

impl Handle for RtcRtpReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcRtpReceiver {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RTCRtpReceiver"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcRtpReceiver {
    /// `RTCRtpReceiver.track`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> MediaStreamTrack {
        match self.absent {}
    }

    /// `RTCRtpReceiver.transport`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transport"))]
    pub fn transport(&self) -> Option<RtcDtlsTransport> {
        match self.absent {}
    }

    /// `RTCRtpReceiver.getCapabilities`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "RTCRtpReceiver.getCapabilities")
    )]
    pub fn get_capabilities(scope: &Window, kind: &str) -> Option<RtcRtpCapabilities> {
        let _ = kind;
        match scope.absent {}
    }

    /// `RTCRtpReceiver.getParameters`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.getParameters`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getParameters"))]
    pub fn get_parameters(
        &self,
        feature: crate::web::sys::features::RtcRtpReceiverGetParameters,
    ) -> RtcRtpReceiveParameters {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCRtpReceiver.getContributingSources`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContributingSources"))]
    pub fn get_contributing_sources(&self) -> Vec<RtcRtpContributingSource> {
        match self.absent {}
    }

    /// `RTCRtpReceiver.getSynchronizationSources`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSynchronizationSources"))]
    pub fn get_synchronization_sources(&self) -> Vec<RtcRtpSynchronizationSource> {
        match self.absent {}
    }

    /// `RTCRtpReceiver.getStats`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getStats", promise))]
    pub fn get_stats(&self) -> Promised<RtcStatsReport> {
        match self.absent {}
    }

    /// `RTCRtpReceiver.jitterBufferTarget`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.jitterBufferTarget`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "jitterBufferTarget"))]
    pub fn jitter_buffer_target(
        &self,
        feature: crate::web::sys::features::RtcRtpReceiverJitterBufferTarget,
    ) -> Option<f64> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCRtpReceiver.jitterBufferTarget`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.jitterBufferTarget`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "jitterBufferTarget", throws))]
    pub fn set_jitter_buffer_target(
        &self,
        feature: crate::web::sys::features::RtcRtpReceiverJitterBufferTarget,
        value: Option<f64>,
    ) -> Result<(), RangeError> {
        let _ = (feature, value);
        match self.absent {}
    }
}
