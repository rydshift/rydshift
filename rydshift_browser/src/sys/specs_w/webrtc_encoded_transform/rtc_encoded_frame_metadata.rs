// What `webrtc-encoded-transform` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// The dictionary `RTCEncodedAudioFrameMetadata`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcEncodedAudioFrameMetadata {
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
    #[cfg_attr(rydshift, rydshift::host(member = "sequenceNumber"))]
    pub sequence_number: Option<i16>,
    #[cfg_attr(rydshift, rydshift::host(member = "audioLevel"))]
    pub audio_level: Option<f64>,
}

/// The dictionary `WorkerAndParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct WorkerAndParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "worker"))]
    pub worker: Worker,
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<RtcRtpScriptTransformType>,
}

/// The enumeration `RTCRtpScriptTransformType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcRtpScriptTransformType {
    #[cfg_attr(rydshift, rydshift::host(value = "sframe"))]
    Sframe,
}
