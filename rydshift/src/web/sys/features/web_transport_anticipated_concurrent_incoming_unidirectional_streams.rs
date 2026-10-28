// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportAnticipatedConcurrentIncomingUnidirectionalStreams {
    _detected: (),
}

impl WebTransportAnticipatedConcurrentIncomingUnidirectionalStreams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportAnticipatedConcurrentIncomingBidirectionalStreams {
    _detected: (),
}

impl WebTransportAnticipatedConcurrentIncomingBidirectionalStreams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "WebTransport.anticipatedConcurrentIncomingBidirectionalStreams"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.protocol`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.protocol`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportProtocol {
    _detected: (),
}

impl WebTransportProtocol {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "WebTransport.protocol"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.draining`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.draining`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportDraining {
    _detected: (),
}

impl WebTransportDraining {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "WebTransport.draining"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.createUnidirectionalStream`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WebTransport.createUnidirectionalStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportCreateUnidirectionalStream {
    _detected: (),
}

impl WebTransportCreateUnidirectionalStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransport.createUnidirectionalStream")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.createSendGroup`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.createSendGroup`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportCreateSendGroup {
    _detected: (),
}

impl WebTransportCreateSendGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransport.createSendGroup")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.supportsReliableOnly`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.supportsReliableOnly_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportSupportsReliableOnly {
    _detected: (),
}

impl WebTransportSupportsReliableOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_static = "WebTransport.supportsReliableOnly")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportSendStream`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportSendStream {
    _detected: (),
}

impl WebTransportSendStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "WebTransportSendStream"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportSendStream.sendGroup`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendGroup`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportSendStreamSendGroup {
    _detected: (),
}

impl WebTransportSendStreamSendGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransportSendStream.sendGroup")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportSendStream.sendOrder`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendOrder`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportSendStreamSendOrder {
    _detected: (),
}

impl WebTransportSendStreamSendOrder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransportSendStream.sendOrder")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
