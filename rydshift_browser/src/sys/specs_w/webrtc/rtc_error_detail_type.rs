// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RTCErrorDetailType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcErrorDetailType {
    #[cfg_attr(rydshift, rydshift::web(value = "data-channel-failure"))]
    DataChannelFailure,
    #[cfg_attr(rydshift, rydshift::web(value = "dtls-failure"))]
    DtlsFailure,
    #[cfg_attr(rydshift, rydshift::web(value = "fingerprint-failure"))]
    FingerprintFailure,
    #[cfg_attr(rydshift, rydshift::web(value = "sctp-failure"))]
    SctpFailure,
    #[cfg_attr(rydshift, rydshift::web(value = "sdp-syntax-error"))]
    SdpSyntaxError,
    #[cfg_attr(rydshift, rydshift::web(value = "hardware-encoder-not-available"))]
    HardwareEncoderNotAvailable,
    #[cfg_attr(rydshift, rydshift::web(value = "hardware-encoder-error"))]
    HardwareEncoderError,
}

/// The dictionary `RTCErrorEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct RtcErrorEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "error"))]
    pub error: RtcError,
}

/// The dictionary `RTCIceServer`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct RtcIceServer {
    #[cfg_attr(rydshift, rydshift::web(member = "urls"))]
    pub urls: StringOrStringSequence,
    #[cfg_attr(rydshift, rydshift::web(member = "username"))]
    pub username: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "credential"))]
    pub credential: Option<String>,
}

/// The enumeration `RTCIceTransportPolicy`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceTransportPolicy {
    #[cfg_attr(rydshift, rydshift::web(value = "relay"))]
    Relay,
    #[cfg_attr(rydshift, rydshift::web(value = "all"))]
    All,
}

/// The enumeration `RTCBundlePolicy`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcBundlePolicy {
    #[cfg_attr(rydshift, rydshift::web(value = "balanced"))]
    Balanced,
    #[cfg_attr(rydshift, rydshift::web(value = "max-compat"))]
    MaxCompat,
    #[cfg_attr(rydshift, rydshift::web(value = "max-bundle"))]
    MaxBundle,
}

/// The enumeration `RTCRtcpMuxPolicy`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcRtcpMuxPolicy {
    #[cfg_attr(rydshift, rydshift::web(value = "require"))]
    Require,
}

/// The dictionary `RTCRtpHeaderExtensionCapability`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct RtcRtpHeaderExtensionCapability {
    #[cfg_attr(rydshift, rydshift::web(member = "uri"))]
    pub uri: String,
}

/// The dictionary `RTCRtpHeaderExtensionParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct RtcRtpHeaderExtensionParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "uri"))]
    pub uri: String,
    #[cfg_attr(rydshift, rydshift::web(member = "id"))]
    pub id: u16,
    #[cfg_attr(rydshift, rydshift::web(member = "encrypted"))]
    pub encrypted: Option<bool>,
}

/// The dictionary `RTCRtcpParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtcpParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "cname"))]
    pub cname: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "reducedSize"))]
    pub reduced_size: Option<bool>,
}

/// The dictionary `RTCRtpCodecParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct RtcRtpCodecParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "mimeType"))]
    pub mime_type: String,
    #[cfg_attr(rydshift, rydshift::web(member = "clockRate"))]
    pub clock_rate: u32,
    #[cfg_attr(rydshift, rydshift::web(member = "channels"))]
    pub channels: Option<u16>,
    #[cfg_attr(rydshift, rydshift::web(member = "sdpFmtpLine"))]
    pub sdp_fmtp_line: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "payloadType"))]
    pub payload_type: u8,
}

/// The dictionary `RTCRtpEncodingParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtpEncodingParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "rid"))]
    pub rid: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "active"))]
    pub active: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "codec"))]
    pub codec: Option<RtcRtpCodec>,
    #[cfg_attr(rydshift, rydshift::web(member = "maxBitrate"))]
    pub max_bitrate: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "maxFramerate"))]
    pub max_framerate: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "scaleResolutionDownBy"))]
    pub scale_resolution_down_by: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "priority"))]
    pub priority: Option<RtcPriorityType>,
    #[cfg_attr(rydshift, rydshift::web(member = "networkPriority"))]
    pub network_priority: Option<RtcPriorityType>,
    #[cfg_attr(rydshift, rydshift::web(member = "scalabilityMode"))]
    pub scalability_mode: Option<String>,
}

/// The dictionary `RTCRtpCodingParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtpCodingParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "rid"))]
    pub rid: Option<String>,
}
