// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WebTransportSendGroup`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendGroup`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportSendGroup {
    _detected: (),
}

impl WebTransportSendGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "WebTransportSendGroup"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportReceiveStream`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportReceiveStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportReceiveStream {
    _detected: (),
}

impl WebTransportReceiveStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "WebTransportReceiveStream")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportBidirectionalStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportBidirectionalStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportBidirectionalStream {
    _detected: (),
}

impl WebTransportBidirectionalStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "WebTransportBidirectionalStream")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportError`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportError {
    _detected: (),
}

impl WebTransportError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "WebTransportError"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.region`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.region`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VttCueRegion {
    _detected: (),
}

impl VttCueRegion {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "VTTCue.region"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.lineAlign`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.lineAlign`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VttCueLineAlign {
    _detected: (),
}

impl VttCueLineAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "VTTCue.lineAlign"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.positionAlign`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.positionAlign`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VttCuePositionAlign {
    _detected: (),
}

impl VttCuePositionAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "VTTCue.positionAlign"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTRegion`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VttRegion {
    _detected: (),
}

impl VttRegion {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "VTTRegion"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTRegion.lines`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.lines`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VttRegionLines {
    _detected: (),
}

impl VttRegionLines {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "VTTRegion.lines"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSystem`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSystem {
    _detected: (),
}

impl XrSystem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRSystem"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrSession {
    _detected: (),
}

impl XrSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRSession"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
