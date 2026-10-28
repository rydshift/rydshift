// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RTCRtpTransceiverDirection`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcRtpTransceiverDirection {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sendrecv"))]
    Sendrecv,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "sendonly"))]
    Sendonly,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "recvonly"))]
    Recvonly,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stopped"))]
    Stopped,
}

/// The dictionary `RTCRtpCodec`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct RtcRtpCodec {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mimeType"))]
    pub mime_type: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clockRate"))]
    pub clock_rate: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channels"))]
    pub channels: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sdpFmtpLine"))]
    pub sdp_fmtp_line: Option<String>,
}

/// The enumeration `RTCDtlsTransportState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcDtlsTransportState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "failed"))]
    Failed,
}

/// The enumeration `RTCIceRole`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceRole {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "controlling"))]
    Controlling,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "controlled"))]
    Controlled,
}

/// The enumeration `RTCIceTransportState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceTransportState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "failed"))]
    Failed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "disconnected"))]
    Disconnected,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "checking"))]
    Checking,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "completed"))]
    Completed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connected"))]
    Connected,
}

/// The enumeration `RTCIceGathererState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceGathererState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "gathering"))]
    Gathering,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "complete"))]
    Complete,
}

/// The dictionary `RTCIceParameters`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcIceParameters {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usernameFragment"))]
    pub username_fragment: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "password"))]
    pub password: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iceLite"))]
    pub ice_lite: Option<bool>,
}

/// The dictionary `RTCTrackEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct RtcTrackEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "receiver"))]
    pub receiver: RtcRtpReceiver,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "track"))]
    pub track: MediaStreamTrack,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "streams"))]
    pub streams: Option<Vec<MediaStream>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transceiver"))]
    pub transceiver: RtcRtpTransceiver,
}

/// The enumeration `RTCSctpTransportState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcSctpTransportState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
}

/// The enumeration `RTCDataChannelState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcDataChannelState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "open"))]
    Open,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closing"))]
    Closing,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "closed"))]
    Closed,
}

/// The dictionary `RTCDataChannelEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct RtcDataChannelEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channel"))]
    pub channel: RtcDataChannel,
}

/// The dictionary `RTCDTMFToneChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct RtcdtmfToneChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tone"))]
    pub tone: Option<String>,
}

/// The dictionary `RTCErrorInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct RtcErrorInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "errorDetail"))]
    pub error_detail: RtcErrorDetailType,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sdpLineNumber"))]
    pub sdp_line_number: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sctpCauseCode"))]
    pub sctp_cause_code: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "receivedAlert"))]
    pub received_alert: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sentAlert"))]
    pub sent_alert: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "httpRequestStatusCode"))]
    pub http_request_status_code: Option<i32>,
}
