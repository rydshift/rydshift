// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WebTransportDatagramsWritable`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramsWritable`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportDatagramsWritable {
    _detected: (),
}

impl WebTransportDatagramsWritable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "WebTransportDatagramsWritable")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportDatagramDuplexStream {
    _detected: (),
}

impl WebTransportDatagramDuplexStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "WebTransportDatagramDuplexStream")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream.createWritable`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.createWritable`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportDatagramDuplexStreamCreateWritable {
    _detected: (),
}

impl WebTransportDatagramDuplexStreamCreateWritable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransportDatagramDuplexStream.createWritable")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportDatagramDuplexStreamIncomingMaxBufferedDatagrams {
    _detected: (),
}

impl WebTransportDatagramDuplexStreamIncomingMaxBufferedDatagrams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportDatagramDuplexStreamOutgoingMaxBufferedDatagrams {
    _detected: (),
}

impl WebTransportDatagramDuplexStreamOutgoingMaxBufferedDatagrams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransport {
    _detected: (),
}

impl WebTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "WebTransport"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.getStats`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.getStats`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportGetStats {
    _detected: (),
}

impl WebTransportGetStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "WebTransport.getStats"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.exportKeyingMaterial`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.WebTransport.exportKeyingMaterial`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportExportKeyingMaterial {
    _detected: (),
}

impl WebTransportExportKeyingMaterial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransport.exportKeyingMaterial")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.reliability`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.reliability`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportReliability {
    _detected: (),
}

impl WebTransportReliability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransport.reliability")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.congestionControl`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.congestionControl`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebTransportCongestionControl {
    _detected: (),
}

impl WebTransportCongestionControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "WebTransport.congestionControl")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
