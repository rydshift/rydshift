// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RTCIceCandidateType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceCandidateType {
    #[cfg_attr(rydshift, rydshift::host(value = "host"))]
    Host,
    #[cfg_attr(rydshift, rydshift::host(value = "srflx"))]
    Srflx,
    #[cfg_attr(rydshift, rydshift::host(value = "prflx"))]
    Prflx,
    #[cfg_attr(rydshift, rydshift::host(value = "relay"))]
    Relay,
}

/// The enumeration `RTCIceTcpCandidateType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceTcpCandidateType {
    #[cfg_attr(rydshift, rydshift::host(value = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift::host(value = "passive"))]
    Passive,
    #[cfg_attr(rydshift, rydshift::host(value = "so"))]
    So,
}

/// The enumeration `RTCIceServerTransportProtocol`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceServerTransportProtocol {
    #[cfg_attr(rydshift, rydshift::host(value = "udp"))]
    Udp,
    #[cfg_attr(rydshift, rydshift::host(value = "tcp"))]
    Tcp,
    #[cfg_attr(rydshift, rydshift::host(value = "tls"))]
    Tls,
}

/// The dictionary `RTCPeerConnectionIceEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcPeerConnectionIceEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "candidate"))]
    pub candidate: Option<Option<RtcIceCandidate>>,
    #[cfg_attr(rydshift, rydshift::host(member = "url"))]
    pub url: Option<Option<String>>,
}

/// The dictionary `RTCPeerConnectionIceErrorEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcPeerConnectionIceErrorEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "address"))]
    pub address: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "port"))]
    pub port: Option<Option<u16>>,
    #[cfg_attr(rydshift, rydshift::host(member = "url"))]
    pub url: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "errorCode"))]
    pub error_code: u16,
    #[cfg_attr(rydshift, rydshift::host(member = "errorText"))]
    pub error_text: Option<String>,
}

/// The dictionary `RTCDtlsFingerprint`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcDtlsFingerprint {
    #[cfg_attr(rydshift, rydshift::host(member = "algorithm"))]
    pub algorithm: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "value"))]
    pub value: Option<String>,
}

/// The dictionary `RTCRtpCapabilities`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpCapabilities {
    #[cfg_attr(rydshift, rydshift::host(member = "codecs"))]
    pub codecs: Vec<RtcRtpCodec>,
    #[cfg_attr(rydshift, rydshift::host(member = "headerExtensions"))]
    pub header_extensions: Vec<RtcRtpHeaderExtensionCapability>,
}

/// The dictionary `RTCRtpSendParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpSendParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "headerExtensions"))]
    pub header_extensions: Option<
        crate::Detected<
            crate::features::RtcRtpParametersHeaderExtensions,
            Vec<RtcRtpHeaderExtensionParameters>,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "rtcp"))]
    pub rtcp: Option<crate::Detected<crate::features::RtcRtpParametersRtcp, RtcRtcpParameters>>,
    #[cfg_attr(rydshift, rydshift::host(member = "codecs"))]
    pub codecs: Option<
        crate::Detected<crate::features::RtcRtpParametersCodecs, Vec<RtcRtpCodecParameters>>,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "transactionId"))]
    pub transaction_id: String,
    #[cfg_attr(rydshift, rydshift::host(member = "encodings"))]
    pub encodings: Vec<RtcRtpEncodingParameters>,
    #[cfg_attr(rydshift, rydshift::host(member = "degradationPreference"))]
    pub degradation_preference: Option<
        crate::Detected<
            crate::features::RtcRtpSendParametersDegradationPreference,
            RtcDegradationPreference,
        >,
    >,
}

/// The dictionary `RTCSetParameterOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcSetParameterOptions {}

/// The dictionary `RTCRtpParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtpParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "headerExtensions"))]
    pub header_extensions: Option<
        crate::Detected<
            crate::features::RtcRtpParametersHeaderExtensions,
            Vec<RtcRtpHeaderExtensionParameters>,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "rtcp"))]
    pub rtcp: Option<crate::Detected<crate::features::RtcRtpParametersRtcp, RtcRtcpParameters>>,
    #[cfg_attr(rydshift, rydshift::host(member = "codecs"))]
    pub codecs: Option<
        crate::Detected<crate::features::RtcRtpParametersCodecs, Vec<RtcRtpCodecParameters>>,
    >,
}

/// The dictionary `RTCRtpReceiveParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtpReceiveParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "headerExtensions"))]
    pub header_extensions: Option<
        crate::Detected<
            crate::features::RtcRtpParametersHeaderExtensions,
            Vec<RtcRtpHeaderExtensionParameters>,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "rtcp"))]
    pub rtcp: Option<crate::Detected<crate::features::RtcRtpParametersRtcp, RtcRtcpParameters>>,
    #[cfg_attr(rydshift, rydshift::host(member = "codecs"))]
    pub codecs: Option<
        crate::Detected<crate::features::RtcRtpParametersCodecs, Vec<RtcRtpCodecParameters>>,
    >,
}

/// The dictionary `RTCRtpContributingSource`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpContributingSource {
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "audioLevel"))]
    pub audio_level: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "rtpTimestamp"))]
    pub rtp_timestamp: u32,
}

/// The dictionary `RTCRtpSynchronizationSource`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpSynchronizationSource {
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "audioLevel"))]
    pub audio_level: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "rtpTimestamp"))]
    pub rtp_timestamp: u32,
}
