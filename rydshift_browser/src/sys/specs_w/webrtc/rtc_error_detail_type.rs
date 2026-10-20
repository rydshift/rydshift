// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RTCErrorDetailType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcErrorDetailType {
    #[cfg_attr(rydshift, rydshift::host(value = "data-channel-failure"))]
    DataChannelFailure,
    #[cfg_attr(rydshift, rydshift::host(value = "dtls-failure"))]
    DtlsFailure,
    #[cfg_attr(rydshift, rydshift::host(value = "fingerprint-failure"))]
    FingerprintFailure,
    #[cfg_attr(rydshift, rydshift::host(value = "sctp-failure"))]
    SctpFailure,
    #[cfg_attr(rydshift, rydshift::host(value = "sdp-syntax-error"))]
    SdpSyntaxError,
    #[cfg_attr(rydshift, rydshift::host(value = "hardware-encoder-not-available"))]
    HardwareEncoderNotAvailable,
    #[cfg_attr(rydshift, rydshift::host(value = "hardware-encoder-error"))]
    HardwareEncoderError,
}

/// The dictionary `RTCErrorEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcErrorEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "error"))]
    pub error: RtcError,
}

/// The dictionary `RTCIceServer`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcIceServer {
    #[cfg_attr(rydshift, rydshift::host(member = "urls"))]
    pub urls: StringOrStringSequence,
    #[cfg_attr(rydshift, rydshift::host(member = "username"))]
    pub username: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "credential"))]
    pub credential: Option<String>,
}

/// The enumeration `RTCIceTransportPolicy`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceTransportPolicy {
    #[cfg_attr(rydshift, rydshift::host(value = "relay"))]
    Relay,
    #[cfg_attr(rydshift, rydshift::host(value = "all"))]
    All,
}

/// The enumeration `RTCBundlePolicy`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcBundlePolicy {
    #[cfg_attr(rydshift, rydshift::host(value = "balanced"))]
    Balanced,
    #[cfg_attr(rydshift, rydshift::host(value = "max-compat"))]
    MaxCompat,
    #[cfg_attr(rydshift, rydshift::host(value = "max-bundle"))]
    MaxBundle,
}

/// The enumeration `RTCRtcpMuxPolicy`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcRtcpMuxPolicy {
    #[cfg_attr(rydshift, rydshift::host(value = "require"))]
    Require,
}

/// The dictionary `RTCRtpHeaderExtensionCapability`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpHeaderExtensionCapability {
    #[cfg_attr(rydshift, rydshift::host(member = "uri"))]
    pub uri: String,
}

/// The dictionary `RTCRtpHeaderExtensionParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpHeaderExtensionParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "uri"))]
    pub uri: String,
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: u16,
    #[cfg_attr(rydshift, rydshift::host(member = "encrypted"))]
    pub encrypted: Option<bool>,
}

/// The dictionary `RTCRtcpParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtcpParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "cname"))]
    pub cname: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "reducedSize"))]
    pub reduced_size: Option<bool>,
}

/// The dictionary `RTCRtpCodecParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpCodecParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "mimeType"))]
    pub mime_type: String,
    #[cfg_attr(rydshift, rydshift::host(member = "clockRate"))]
    pub clock_rate: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "channels"))]
    pub channels: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "sdpFmtpLine"))]
    pub sdp_fmtp_line: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "payloadType"))]
    pub payload_type: u8,
}

/// The dictionary `RTCRtpEncodingParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtpEncodingParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "rid"))]
    pub rid: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "active"))]
    pub active: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "codec"))]
    pub codec: Option<RtcRtpCodec>,
    #[cfg_attr(rydshift, rydshift::host(member = "maxBitrate"))]
    pub max_bitrate: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "maxFramerate"))]
    pub max_framerate: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "scaleResolutionDownBy"))]
    pub scale_resolution_down_by: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "priority"))]
    pub priority: Option<RtcPriorityType>,
    #[cfg_attr(rydshift, rydshift::host(member = "networkPriority"))]
    pub network_priority: Option<RtcPriorityType>,
    #[cfg_attr(rydshift, rydshift::host(member = "scalabilityMode"))]
    pub scalability_mode: Option<String>,
}

/// The dictionary `RTCRtpCodingParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtpCodingParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "rid"))]
    pub rid: Option<String>,
}
