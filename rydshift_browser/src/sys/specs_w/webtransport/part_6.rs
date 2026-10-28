// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebTransportError {
    /// `new WebTransportError(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError.WebTransportError`).
    #[cfg_attr(rydshift, rydshift::web(constructor = "WebTransportError"))]
    pub fn new(scope: &Global, feature: crate::features::WebTransportError) -> WebTransportError {
        let _ = feature;
        match scope.absent {}
    }

    /// `new WebTransportError(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError.WebTransportError`).
    #[cfg_attr(rydshift, rydshift::web(constructor = "WebTransportError"))]
    pub fn new_with_message(
        scope: &Global,
        feature: crate::features::WebTransportError,
        message: &str,
    ) -> WebTransportError {
        let _ = (feature, message);
        match scope.absent {}
    }

    /// `new WebTransportError(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError.WebTransportError`).
    #[cfg_attr(rydshift, rydshift::web(constructor = "WebTransportError"))]
    pub fn new_with_message_and_options(
        scope: &Global,
        feature: crate::features::WebTransportError,
        message: &str,
        options: &WebTransportErrorOptions,
    ) -> WebTransportError {
        let _ = (feature, message, options);
        match scope.absent {}
    }

    /// `WebTransportError.source`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError.source`).
    #[cfg_attr(rydshift, rydshift::web(getter = "source"))]
    pub fn source(&self) -> WebTransportErrorSource {
        match self.absent {}
    }

    /// `WebTransportError.streamErrorCode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError.streamErrorCode`).
    #[cfg_attr(rydshift, rydshift::web(getter = "streamErrorCode"))]
    pub fn stream_error_code(&self) -> Option<u32> {
        match self.absent {}
    }
}

/// The dictionary `WebTransportSendOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportSendOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "sendGroup"))]
    pub send_group: Option<Option<WebTransportSendGroup>>,
    #[cfg_attr(rydshift, rydshift::web(member = "sendOrder"))]
    pub send_order: Option<crate::Detected<crate::features::WebTransportSendOptionsSendOrder, i64>>,
}

/// The dictionary `WebTransportOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "allowPooling"))]
    pub allow_pooling:
        Option<crate::Detected<crate::features::WebTransportOptionsAllowPooling, bool>>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "requireUnreliable"))]
    pub require_unreliable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "headers"))]
    pub headers: Option<HeadersInit>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "serverCertificateHashes"))]
    pub server_certificate_hashes: Option<Vec<WebTransportHash>>,
    #[cfg_attr(rydshift, rydshift::web(member = "congestionControl"))]
    pub congestion_control: Option<
        crate::Detected<
            crate::features::WebTransportOptionsCongestionControl,
            WebTransportCongestionControl,
        >,
    >,
    #[cfg_attr(
        rydshift,
        rydshift::web(member = "anticipatedConcurrentIncomingUnidirectionalStreams")
    )]
    pub anticipated_concurrent_incoming_unidirectional_streams: Option<Option<u16>>,
    #[cfg_attr(
        rydshift,
        rydshift::web(member = "anticipatedConcurrentIncomingBidirectionalStreams")
    )]
    pub anticipated_concurrent_incoming_bidirectional_streams: Option<Option<u16>>,
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::web(member = "protocols"))]
    pub protocols: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::web(member = "datagramsReadableType"))]
    pub datagrams_readable_type: Option<ReadableStreamType>,
}

/// The dictionary `WebTransportConnectionStats`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct WebTransportConnectionStats {
    #[cfg_attr(rydshift, rydshift::web(member = "bytesSent"))]
    pub bytes_sent: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "bytesSentOverhead"))]
    pub bytes_sent_overhead: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "bytesAcknowledged"))]
    pub bytes_acknowledged: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "packetsSent"))]
    pub packets_sent: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "bytesLost"))]
    pub bytes_lost: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "packetsLost"))]
    pub packets_lost: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "bytesReceived"))]
    pub bytes_received: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "packetsReceived"))]
    pub packets_received: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "smoothedRtt"))]
    pub smoothed_rtt: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "rttVariation"))]
    pub rtt_variation: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "minRtt"))]
    pub min_rtt: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "datagrams"))]
    pub datagrams: WebTransportDatagramStats,
    #[cfg_attr(rydshift, rydshift::web(member = "estimatedSendRate"))]
    pub estimated_send_rate: Option<Option<u64>>,
    #[cfg_attr(rydshift, rydshift::web(member = "atSendCapacity"))]
    pub at_send_capacity: Option<bool>,
}

/// The enumeration `WebTransportReliabilityMode`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebTransportReliabilityMode {
    #[cfg_attr(rydshift, rydshift::web(value = "pending"))]
    Pending,
    #[cfg_attr(rydshift, rydshift::web(value = "reliable-only"))]
    ReliableOnly,
    #[cfg_attr(rydshift, rydshift::web(value = "supports-unreliable"))]
    SupportsUnreliable,
}

/// The enumeration `WebTransportCongestionControl`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebTransportCongestionControl {
    #[cfg_attr(rydshift, rydshift::web(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::web(value = "throughput"))]
    Throughput,
    #[cfg_attr(rydshift, rydshift::web(value = "low-latency"))]
    LowLatency,
}

/// The dictionary `WebTransportCloseInfo`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportCloseInfo {
    #[cfg_attr(rydshift, rydshift::web(member = "closeCode"))]
    pub close_code: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "reason"))]
    pub reason: Option<String>,
}

/// The dictionary `WebTransportSendStreamOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct WebTransportSendStreamOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "sendGroup"))]
    pub send_group: Option<Option<WebTransportSendGroup>>,
    #[cfg_attr(rydshift, rydshift::web(member = "sendOrder"))]
    pub send_order: Option<crate::Detected<crate::features::WebTransportSendOptionsSendOrder, i64>>,
    #[cfg_attr(rydshift, rydshift::web(member = "waitUntilAvailable"))]
    pub wait_until_available: Option<bool>,
}
