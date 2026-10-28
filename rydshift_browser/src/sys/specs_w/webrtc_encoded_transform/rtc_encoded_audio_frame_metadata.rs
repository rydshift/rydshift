// What `webrtc-encoded-transform` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `RTCEncodedAudioFrameMetadata`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcEncodedAudioFrameMetadata {
    #[cfg_attr(rydshift, rydshift::web(member = "synchronizationSource"))]
    pub synchronization_source: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "payloadType"))]
    pub payload_type: Option<u8>,
    #[cfg_attr(rydshift, rydshift::web(member = "contributingSources"))]
    pub contributing_sources: Option<Vec<u32>>,
    #[cfg_attr(rydshift, rydshift::web(member = "rtpTimestamp"))]
    pub rtp_timestamp: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "receiveTime"))]
    pub receive_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "captureTime"))]
    pub capture_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "senderCaptureTimeOffset"))]
    pub sender_capture_time_offset: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "mimeType"))]
    pub mime_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "sequenceNumber"))]
    pub sequence_number: Option<i16>,
    #[cfg_attr(rydshift, rydshift::web(member = "audioLevel"))]
    pub audio_level: Option<f64>,
}

/// The dictionary `WorkerAndParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct WorkerAndParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "worker"))]
    pub worker: Worker,
    #[cfg_attr(rydshift, rydshift::web(member = "type"))]
    pub type_: Option<RtcRtpScriptTransformType>,
}

/// The enumeration `RTCRtpScriptTransformType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcRtpScriptTransformType {
    #[cfg_attr(rydshift, rydshift::web(value = "sframe"))]
    Sframe,
}
