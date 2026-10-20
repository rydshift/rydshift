// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebTransport {
    /// `new WebTransport(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.WebTransport`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "WebTransport", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::WebTransport,
        url: &str,
    ) -> Result<WebTransport, JsError> {
        let _ = (feature, url);
        match scope.absent {}
    }

    /// `new WebTransport(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.WebTransport`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "WebTransport", throws))]
    pub fn new_with_options(
        scope: &Global,
        feature: crate::features::WebTransport,
        url: &str,
        options: &WebTransportOptions,
    ) -> Result<WebTransport, JsError> {
        let _ = (feature, url, options);
        match scope.absent {}
    }

    /// `WebTransport.getStats`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.getStats`).
    #[cfg_attr(rydshift, rydshift::host(method = "getStats", throws, promise))]
    pub fn get_stats(
        &self,
        feature: crate::features::WebTransportGetStats,
    ) -> Promised<Result<WebTransportConnectionStats, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.exportKeyingMaterial`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.WebTransport.exportKeyingMaterial`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "exportKeyingMaterial", throws, promise)
    )]
    pub fn export_keying_material(
        &self,
        feature: crate::features::WebTransportExportKeyingMaterial,
        label: &[u8],
        context: &[u8],
        output_length: u32,
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = (feature, label, context, output_length);
        match self.absent {}
    }

    /// `WebTransport.ready`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.ready`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ready", throws, promise))]
    pub fn ready(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `WebTransport.reliability`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.reliability`).
    #[cfg_attr(rydshift, rydshift::host(getter = "reliability"))]
    pub fn reliability(
        &self,
        feature: crate::features::WebTransportReliability,
    ) -> WebTransportReliabilityMode {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.congestionControl`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.congestionControl`).
    #[cfg_attr(rydshift, rydshift::host(getter = "congestionControl"))]
    pub fn congestion_control(
        &self,
        feature: crate::features::WebTransportCongestionControl,
    ) -> WebTransportCongestionControl {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`).
    #[cfg_attr(
        rydshift,
        rydshift::host(getter = "anticipatedConcurrentIncomingUnidirectionalStreams")
    )]
    pub fn anticipated_concurrent_incoming_unidirectional_streams(
        &self,
        feature: crate::features::WebTransportAnticipatedConcurrentIncomingUnidirectionalStreams,
    ) -> Option<u16> {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingUnidirectionalStreams`).
    #[cfg_attr(
        rydshift,
        rydshift::host(setter = "anticipatedConcurrentIncomingUnidirectionalStreams")
    )]
    pub fn set_anticipated_concurrent_incoming_unidirectional_streams(
        &self,
        feature: crate::features::WebTransportAnticipatedConcurrentIncomingUnidirectionalStreams,
        value: Option<u16>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`).
    #[cfg_attr(
        rydshift,
        rydshift::host(getter = "anticipatedConcurrentIncomingBidirectionalStreams")
    )]
    pub fn anticipated_concurrent_incoming_bidirectional_streams(
        &self,
        feature: crate::features::WebTransportAnticipatedConcurrentIncomingBidirectionalStreams,
    ) -> Option<u16> {
        let _ = feature;
        match self.absent {}
    }
}
