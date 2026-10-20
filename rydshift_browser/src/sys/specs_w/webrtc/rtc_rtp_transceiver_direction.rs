// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RTCRtpTransceiverDirection`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcRtpTransceiverDirection {
    #[cfg_attr(rydshift, rydshift::host(value = "sendrecv"))]
    Sendrecv,
    #[cfg_attr(rydshift, rydshift::host(value = "sendonly"))]
    Sendonly,
    #[cfg_attr(rydshift, rydshift::host(value = "recvonly"))]
    Recvonly,
    #[cfg_attr(rydshift, rydshift::host(value = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift::host(value = "stopped"))]
    Stopped,
}

/// The dictionary `RTCRtpCodec`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcRtpCodec {
    #[cfg_attr(rydshift, rydshift::host(member = "mimeType"))]
    pub mime_type: String,
    #[cfg_attr(rydshift, rydshift::host(member = "clockRate"))]
    pub clock_rate: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "channels"))]
    pub channels: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "sdpFmtpLine"))]
    pub sdp_fmtp_line: Option<String>,
}

/// The enumeration `RTCDtlsTransportState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcDtlsTransportState {
    #[cfg_attr(rydshift, rydshift::host(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift::host(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift::host(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::host(value = "failed"))]
    Failed,
}

/// The enumeration `RTCIceRole`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceRole {
    #[cfg_attr(rydshift, rydshift::host(value = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift::host(value = "controlling"))]
    Controlling,
    #[cfg_attr(rydshift, rydshift::host(value = "controlled"))]
    Controlled,
}

/// The enumeration `RTCIceTransportState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceTransportState {
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::host(value = "failed"))]
    Failed,
    #[cfg_attr(rydshift, rydshift::host(value = "disconnected"))]
    Disconnected,
    #[cfg_attr(rydshift, rydshift::host(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift::host(value = "checking"))]
    Checking,
    #[cfg_attr(rydshift, rydshift::host(value = "completed"))]
    Completed,
    #[cfg_attr(rydshift, rydshift::host(value = "connected"))]
    Connected,
}

/// The enumeration `RTCIceGathererState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceGathererState {
    #[cfg_attr(rydshift, rydshift::host(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift::host(value = "gathering"))]
    Gathering,
    #[cfg_attr(rydshift, rydshift::host(value = "complete"))]
    Complete,
}

/// The dictionary `RTCIceParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcIceParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "usernameFragment"))]
    pub username_fragment: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "password"))]
    pub password: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "iceLite"))]
    pub ice_lite: Option<bool>,
}

/// The dictionary `RTCTrackEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcTrackEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "receiver"))]
    pub receiver: RtcRtpReceiver,
    #[cfg_attr(rydshift, rydshift::host(member = "track"))]
    pub track: MediaStreamTrack,
    #[cfg_attr(rydshift, rydshift::host(member = "streams"))]
    pub streams: Option<Vec<MediaStream>>,
    #[cfg_attr(rydshift, rydshift::host(member = "transceiver"))]
    pub transceiver: RtcRtpTransceiver,
}

/// The enumeration `RTCSctpTransportState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcSctpTransportState {
    #[cfg_attr(rydshift, rydshift::host(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift::host(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
}

/// The enumeration `RTCDataChannelState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcDataChannelState {
    #[cfg_attr(rydshift, rydshift::host(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift::host(value = "open"))]
    Open,
    #[cfg_attr(rydshift, rydshift::host(value = "closing"))]
    Closing,
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
}

/// The dictionary `RTCDataChannelEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcDataChannelEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "channel"))]
    pub channel: RtcDataChannel,
}

/// The dictionary `RTCDTMFToneChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcdtmfToneChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "tone"))]
    pub tone: Option<String>,
}

/// The dictionary `RTCErrorInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RtcErrorInit {
    #[cfg_attr(rydshift, rydshift::host(member = "errorDetail"))]
    pub error_detail: RtcErrorDetailType,
    #[cfg_attr(rydshift, rydshift::host(member = "sdpLineNumber"))]
    pub sdp_line_number: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "sctpCauseCode"))]
    pub sctp_cause_code: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "receivedAlert"))]
    pub received_alert: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "sentAlert"))]
    pub sent_alert: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "httpRequestStatusCode"))]
    pub http_request_status_code: Option<i32>,
}
