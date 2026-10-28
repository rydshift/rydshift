// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RTCIceCandidate.tcpType`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.tcpType`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateTcpType {
    _detected: (),
}

impl RtcIceCandidateTcpType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.tcpType")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.relatedAddress`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.relatedAddress`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateRelatedAddress {
    _detected: (),
}

impl RtcIceCandidateRelatedAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.relatedAddress")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.relatedPort`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.relatedPort`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateRelatedPort {
    _detected: (),
}

impl RtcIceCandidateRelatedPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.relatedPort")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.relayProtocol`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceCandidate.relayProtocol`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateRelayProtocol {
    _detected: (),
}

impl RtcIceCandidateRelayProtocol {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.relayProtocol")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.url`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceCandidate.url`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateUrl {
    _detected: (),
}

impl RtcIceCandidateUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "RTCIceCandidate.url"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceEvent.url`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceEvent.url`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIceEventUrl {
    _detected: (),
}

impl RtcPeerConnectionIceEventUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCPeerConnectionIceEvent.url")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIceErrorEvent {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "RTCPeerConnectionIceErrorEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent.address`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.address`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIceErrorEventAddress {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEventAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCPeerConnectionIceErrorEvent.address")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent.port`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.port`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIceErrorEventPort {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEventPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCPeerConnectionIceErrorEvent.port")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCCertificate.getFingerprints`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCCertificate.getFingerprints`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcCertificateGetFingerprints {
    _detected: (),
}

impl RtcCertificateGetFingerprints {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCCertificate.getFingerprints")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
