// What `webrtc-encoded-transform` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcRtpScriptTransformer {
    /// `RTCRtpScriptTransformer.readable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.readable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "readable"))]
    pub fn readable(&self) -> ReadableStream {
        match self.absent {}
    }

    /// `RTCRtpScriptTransformer.generateKeyFrame`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.generateKeyFrame`).
    #[cfg_attr(rydshift, rydshift::host(method = "generateKeyFrame", throws, promise))]
    pub fn generate_key_frame(
        &self,
        feature: crate::features::RtcRtpScriptTransformerGenerateKeyFrame,
    ) -> Promised<Result<(), RtcRtpScriptTransformerGenerateKeyFrameError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCRtpScriptTransformer.generateKeyFrame`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.generateKeyFrame`).
    #[cfg_attr(rydshift, rydshift::host(method = "generateKeyFrame", throws, promise))]
    pub fn generate_key_frame_with_rid(
        &self,
        feature: crate::features::RtcRtpScriptTransformerGenerateKeyFrame,
        rid: &str,
    ) -> Promised<Result<(), RtcRtpScriptTransformerGenerateKeyFrameError>> {
        let _ = (feature, rid);
        match self.absent {}
    }

    /// `RTCRtpScriptTransformer.sendKeyFrameRequest`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.sendKeyFrameRequest`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "sendKeyFrameRequest", throws, promise)
    )]
    pub fn send_key_frame_request(&self) -> Promised<Result<(), InvalidStateError>> {
        match self.absent {}
    }

    /// `RTCRtpScriptTransformer.writable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.writable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "writable"))]
    pub fn writable(&self) -> WritableStream {
        match self.absent {}
    }

    /// `RTCRtpScriptTransformer.options`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.options`).
    #[cfg_attr(rydshift, rydshift::host(getter = "options"))]
    pub fn options(&self) -> JsValue {
        match self.absent {}
    }
}

/// `RTCTransformEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCTransformEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCTransformEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "RTCTransformEvent"))]
pub struct RtcTransformEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for RtcTransformEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for RtcTransformEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcTransformEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcTransformEvent {}

impl Handle for RtcTransformEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcTransformEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCTransformEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcTransformEvent {
    /// `RTCTransformEvent.transformer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCTransformEvent.transformer`).
    #[cfg_attr(rydshift, rydshift::host(getter = "transformer"))]
    pub fn transformer(&self) -> RtcRtpScriptTransformer {
        match self.absent {}
    }
}

/// The dictionary `RTCEncodedVideoFrameOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcEncodedVideoFrameOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "metadata"))]
    pub metadata: Option<RtcEncodedVideoFrameMetadata>,
}

/// The dictionary `RTCEncodedVideoFrameMetadata`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcEncodedVideoFrameMetadata {
    #[cfg_attr(rydshift, rydshift::host(member = "synchronizationSource"))]
    pub synchronization_source: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "payloadType"))]
    pub payload_type: Option<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "contributingSources"))]
    pub contributing_sources: Option<Vec<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "rtpTimestamp"))]
    pub rtp_timestamp: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "receiveTime"))]
    pub receive_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "captureTime"))]
    pub capture_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "senderCaptureTimeOffset"))]
    pub sender_capture_time_offset: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "mimeType"))]
    pub mime_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "frameId"))]
    pub frame_id: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "dependencies"))]
    pub dependencies: Option<Vec<u64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "spatialIndex"))]
    pub spatial_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "temporalIndex"))]
    pub temporal_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: Option<i64>,
}

/// The dictionary `RTCEncodedFrameMetadata`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcEncodedFrameMetadata {
    #[cfg_attr(rydshift, rydshift::host(member = "synchronizationSource"))]
    pub synchronization_source: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "payloadType"))]
    pub payload_type: Option<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "contributingSources"))]
    pub contributing_sources: Option<Vec<u32>>,
    #[cfg_attr(rydshift, rydshift::host(member = "rtpTimestamp"))]
    pub rtp_timestamp: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "receiveTime"))]
    pub receive_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "captureTime"))]
    pub capture_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "senderCaptureTimeOffset"))]
    pub sender_capture_time_offset: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "mimeType"))]
    pub mime_type: Option<String>,
}

/// The dictionary `RTCEncodedAudioFrameOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcEncodedAudioFrameOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "metadata"))]
    pub metadata: Option<RtcEncodedAudioFrameMetadata>,
}
