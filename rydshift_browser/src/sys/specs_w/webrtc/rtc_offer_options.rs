// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `RTCOfferOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcOfferOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "iceRestart"))]
    pub ice_restart: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "offerToReceiveAudio"))]
    pub offer_to_receive_audio: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "offerToReceiveVideo"))]
    pub offer_to_receive_video: Option<bool>,
}

/// The dictionary `RTCAnswerOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcAnswerOptions {}

/// The dictionary `RTCLocalSessionDescriptionInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcLocalSessionDescriptionInit {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<RtcSdpType>,
    #[cfg_attr(rydshift, rydshift::host(member = "sdp"))]
    pub sdp: Option<String>,
}

/// The dictionary `RTCIceCandidateInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcIceCandidateInit {
    #[cfg_attr(rydshift, rydshift::host(member = "candidate"))]
    pub candidate: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "sdpMid"))]
    pub sdp_mid: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "sdpMLineIndex"))]
    pub sdp_m_line_index: Option<Option<u16>>,
    #[cfg_attr(rydshift, rydshift::host(member = "usernameFragment"))]
    pub username_fragment: Option<Option<String>>,
}

/// The enumeration `RTCSignalingState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcSignalingState {
    #[cfg_attr(rydshift, rydshift::host(value = "stable"))]
    Stable,
    #[cfg_attr(rydshift, rydshift::host(value = "have-local-offer"))]
    HaveLocalOffer,
    #[cfg_attr(rydshift, rydshift::host(value = "have-remote-offer"))]
    HaveRemoteOffer,
    #[cfg_attr(rydshift, rydshift::host(value = "have-local-pranswer"))]
    HaveLocalPranswer,
    #[cfg_attr(rydshift, rydshift::host(value = "have-remote-pranswer"))]
    HaveRemotePranswer,
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
}

/// The enumeration `RTCIceGatheringState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceGatheringState {
    #[cfg_attr(rydshift, rydshift::host(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift::host(value = "gathering"))]
    Gathering,
    #[cfg_attr(rydshift, rydshift::host(value = "complete"))]
    Complete,
}

/// The enumeration `RTCIceConnectionState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceConnectionState {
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

/// The enumeration `RTCPeerConnectionState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcPeerConnectionState {
    #[cfg_attr(rydshift, rydshift::host(value = "closed"))]
    Closed,
    #[cfg_attr(rydshift, rydshift::host(value = "failed"))]
    Failed,
    #[cfg_attr(rydshift, rydshift::host(value = "disconnected"))]
    Disconnected,
    #[cfg_attr(rydshift, rydshift::host(value = "new"))]
    New,
    #[cfg_attr(rydshift, rydshift::host(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift::host(value = "connected"))]
    Connected,
}

/// The dictionary `RTCRtpTransceiverInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcRtpTransceiverInit {
    #[cfg_attr(rydshift, rydshift::host(member = "direction"))]
    pub direction: Option<RtcRtpTransceiverDirection>,
    #[cfg_attr(rydshift, rydshift::host(member = "streams"))]
    pub streams: Option<Vec<MediaStream>>,
    #[cfg_attr(rydshift, rydshift::host(member = "sendEncodings"))]
    pub send_encodings: Option<Vec<RtcRtpEncodingParameters>>,
}

/// The dictionary `RTCDataChannelInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcDataChannelInit {
    #[cfg_attr(rydshift, rydshift::host(member = "ordered"))]
    pub ordered: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "maxPacketLifeTime"))]
    pub max_packet_life_time: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "maxRetransmits"))]
    pub max_retransmits: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "protocol"))]
    pub protocol: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "negotiated"))]
    pub negotiated: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "priority"))]
    pub priority: Option<RtcPriorityType>,
}

/// The enumeration `RTCSdpType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcSdpType {
    #[cfg_attr(rydshift, rydshift::host(value = "offer"))]
    Offer,
    #[cfg_attr(rydshift, rydshift::host(value = "pranswer"))]
    Pranswer,
    #[cfg_attr(rydshift, rydshift::host(value = "answer"))]
    Answer,
    #[cfg_attr(rydshift, rydshift::host(value = "rollback"))]
    Rollback,
}

/// The dictionary `RTCLocalIceCandidateInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RtcLocalIceCandidateInit {
    #[cfg_attr(rydshift, rydshift::host(member = "candidate"))]
    pub candidate: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "sdpMid"))]
    pub sdp_mid: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "sdpMLineIndex"))]
    pub sdp_m_line_index: Option<Option<u16>>,
    #[cfg_attr(rydshift, rydshift::host(member = "usernameFragment"))]
    pub username_fragment: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "relayProtocol"))]
    pub relay_protocol: Option<Option<RtcIceServerTransportProtocol>>,
    #[cfg_attr(rydshift, rydshift::host(member = "url"))]
    pub url: Option<Option<String>>,
}

/// The enumeration `RTCIceComponent`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceComponent {
    #[cfg_attr(rydshift, rydshift::host(value = "rtp"))]
    Rtp,
    #[cfg_attr(rydshift, rydshift::host(value = "rtcp"))]
    Rtcp,
}

/// The enumeration `RTCIceProtocol`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcIceProtocol {
    #[cfg_attr(rydshift, rydshift::host(value = "udp"))]
    Udp,
    #[cfg_attr(rydshift, rydshift::host(value = "tcp"))]
    Tcp,
}
