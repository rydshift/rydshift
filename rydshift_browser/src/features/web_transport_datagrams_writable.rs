//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Global;

/// Proof that the scope has `WebTransportDatagramsWritable`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramsWritable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportDatagramsWritable {
    _detected: (),
}

impl WebTransportDatagramsWritable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WebTransportDatagramsWritable")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportDatagramDuplexStream {
    _detected: (),
}

impl WebTransportDatagramDuplexStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WebTransportDatagramDuplexStream")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream.createWritable`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.createWritable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportDatagramDuplexStreamCreateWritable {
    _detected: (),
}

impl WebTransportDatagramDuplexStreamCreateWritable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebTransportDatagramDuplexStream.createWritable")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportDatagramDuplexStreamIncomingMaxBufferedDatagrams {
    _detected: (),
}

impl WebTransportDatagramDuplexStreamIncomingMaxBufferedDatagrams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_member = "WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams"
        )
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportDatagramDuplexStreamOutgoingMaxBufferedDatagrams {
    _detected: (),
}

impl WebTransportDatagramDuplexStreamOutgoingMaxBufferedDatagrams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_member = "WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams"
        )
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransport {
    _detected: (),
}

impl WebTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WebTransport"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.getStats`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.getStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportGetStats {
    _detected: (),
}

impl WebTransportGetStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WebTransport.getStats"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.exportKeyingMaterial`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.WebTransport.exportKeyingMaterial`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportExportKeyingMaterial {
    _detected: (),
}

impl WebTransportExportKeyingMaterial {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebTransport.exportKeyingMaterial")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.reliability`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.reliability`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportReliability {
    _detected: (),
}

impl WebTransportReliability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WebTransport.reliability"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.congestionControl`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.congestionControl`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportCongestionControl {
    _detected: (),
}

impl WebTransportCongestionControl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebTransport.congestionControl")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportAnticipatedConcurrentIncomingUnidirectionalStreams {
    _detected: (),
}

impl WebTransportAnticipatedConcurrentIncomingUnidirectionalStreams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_member = "WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams"
        )
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportAnticipatedConcurrentIncomingBidirectionalStreams {
    _detected: (),
}

impl WebTransportAnticipatedConcurrentIncomingBidirectionalStreams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_member = "WebTransport.anticipatedConcurrentIncomingBidirectionalStreams"
        )
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.protocol`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.protocol`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportProtocol {
    _detected: (),
}

impl WebTransportProtocol {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WebTransport.protocol"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.draining`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.draining`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportDraining {
    _detected: (),
}

impl WebTransportDraining {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WebTransport.draining"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.createUnidirectionalStream`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WebTransport.createUnidirectionalStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportCreateUnidirectionalStream {
    _detected: (),
}

impl WebTransportCreateUnidirectionalStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebTransport.createUnidirectionalStream")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.createSendGroup`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.createSendGroup`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportCreateSendGroup {
    _detected: (),
}

impl WebTransportCreateSendGroup {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebTransport.createSendGroup")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebTransport.supportsReliableOnly`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.supportsReliableOnly_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebTransportSupportsReliableOnly {
    _detected: (),
}

impl WebTransportSupportsReliableOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "WebTransport.supportsReliableOnly")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
