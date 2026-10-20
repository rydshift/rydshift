// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RTCDtlsTransport.getRemoteCertificates`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.getRemoteCertificates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDtlsTransportGetRemoteCertificates {
    _detected: (),
}

impl RtcDtlsTransportGetRemoteCertificates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCDtlsTransport.getRemoteCertificates")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDtlsTransport.onerror`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.error_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDtlsTransportOnerror {
    _detected: (),
}

impl RtcDtlsTransportOnerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "RTCDtlsTransport.onerror"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransport {
    _detected: (),
}

impl RtcIceTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCIceTransport"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.role`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.RTCIceTransport.role`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportRole {
    _detected: (),
}

impl RtcIceTransportRole {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "RTCIceTransport.role"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.gatheringState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.gatheringState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGatheringState {
    _detected: (),
}

impl RtcIceTransportGatheringState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.gatheringState")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getLocalCandidates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getLocalCandidates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetLocalCandidates {
    _detected: (),
}

impl RtcIceTransportGetLocalCandidates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getLocalCandidates")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getRemoteCandidates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getRemoteCandidates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetRemoteCandidates {
    _detected: (),
}

impl RtcIceTransportGetRemoteCandidates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getRemoteCandidates")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getSelectedCandidatePair`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.getSelectedCandidatePair`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetSelectedCandidatePair {
    _detected: (),
}

impl RtcIceTransportGetSelectedCandidatePair {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getSelectedCandidatePair")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getLocalParameters`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getLocalParameters`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetLocalParameters {
    _detected: (),
}

impl RtcIceTransportGetLocalParameters {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getLocalParameters")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getRemoteParameters`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getRemoteParameters`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetRemoteParameters {
    _detected: (),
}

impl RtcIceTransportGetRemoteParameters {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getRemoteParameters")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
