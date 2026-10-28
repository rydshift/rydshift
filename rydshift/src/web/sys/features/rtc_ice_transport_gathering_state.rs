// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RTCIceTransport.gatheringState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.gatheringState`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGatheringState {
    _detected: (),
}

impl RtcIceTransportGatheringState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.gatheringState")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getLocalCandidates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getLocalCandidates`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetLocalCandidates {
    _detected: (),
}

impl RtcIceTransportGetLocalCandidates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.getLocalCandidates")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getRemoteCandidates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getRemoteCandidates`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetRemoteCandidates {
    _detected: (),
}

impl RtcIceTransportGetRemoteCandidates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.getRemoteCandidates")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getSelectedCandidatePair`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.getSelectedCandidatePair`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetSelectedCandidatePair {
    _detected: (),
}

impl RtcIceTransportGetSelectedCandidatePair {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.getSelectedCandidatePair")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getLocalParameters`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getLocalParameters`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetLocalParameters {
    _detected: (),
}

impl RtcIceTransportGetLocalParameters {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.getLocalParameters")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getRemoteParameters`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getRemoteParameters`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportGetRemoteParameters {
    _detected: (),
}

impl RtcIceTransportGetRemoteParameters {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.getRemoteParameters")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.onstatechange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.statechange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportOnstatechange {
    _detected: (),
}

impl RtcIceTransportOnstatechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.onstatechange")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.ongatheringstatechange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.gatheringstatechange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportOngatheringstatechange {
    _detected: (),
}

impl RtcIceTransportOngatheringstatechange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.ongatheringstatechange")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.onselectedcandidatepairchange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.selectedcandidatepairchange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportOnselectedcandidatepairchange {
    _detected: (),
}

impl RtcIceTransportOnselectedcandidatepairchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCIceTransport.onselectedcandidatepairchange")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceCandidatePair`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.RTCIceCandidatePair`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceCandidatePair {
    _detected: (),
}

impl RtcIceCandidatePair {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "RTCIceCandidatePair"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
