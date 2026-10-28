// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RTCPeerConnection.getIdentityAssertion`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.getIdentityAssertion`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionGetIdentityAssertion {
    _detected: (),
}

impl RtcPeerConnectionGetIdentityAssertion {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCPeerConnection.getIdentityAssertion")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnection.peerIdentity`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.peerIdentity`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionPeerIdentity {
    _detected: (),
}

impl RtcPeerConnectionPeerIdentity {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCPeerConnection.peerIdentity")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnection.idpLoginUrl`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCPeerConnection.idpLoginUrl`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIdpLoginUrl {
    _detected: (),
}

impl RtcPeerConnectionIdpLoginUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCPeerConnection.idpLoginUrl")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.foundation`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.foundation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateFoundation {
    _detected: (),
}

impl RtcIceCandidateFoundation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.foundation")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.component`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.component`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateComponent {
    _detected: (),
}

impl RtcIceCandidateComponent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.component")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.priority`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.priority`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidatePriority {
    _detected: (),
}

impl RtcIceCandidatePriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.priority")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.address`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.address`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateAddress {
    _detected: (),
}

impl RtcIceCandidateAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.address")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.protocol`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.protocol`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateProtocol {
    _detected: (),
}

impl RtcIceCandidateProtocol {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceCandidate.protocol")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.port`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.port`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidatePort {
    _detected: (),
}

impl RtcIceCandidatePort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "RTCIceCandidate.port"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidate.type`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceCandidate.type`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidateType {
    _detected: (),
}

impl RtcIceCandidateType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "RTCIceCandidate.type"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
