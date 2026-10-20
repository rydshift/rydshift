// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebTransport {
    /// `WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.anticipatedConcurrentIncomingBidirectionalStreams`).
    #[cfg_attr(
        rydshift,
        rydshift::host(setter = "anticipatedConcurrentIncomingBidirectionalStreams")
    )]
    pub fn set_anticipated_concurrent_incoming_bidirectional_streams(
        &self,
        feature: crate::features::WebTransportAnticipatedConcurrentIncomingBidirectionalStreams,
        value: Option<u16>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebTransport.protocol`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.protocol`).
    #[cfg_attr(rydshift, rydshift::host(getter = "protocol"))]
    pub fn protocol(&self, feature: crate::features::WebTransportProtocol) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.closed`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.closed`).
    #[cfg_attr(rydshift, rydshift::host(getter = "closed", throws, promise))]
    pub fn closed(&self) -> Promised<Result<WebTransportCloseInfo, JsError>> {
        match self.absent {}
    }

    /// `WebTransport.draining`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.draining`).
    #[cfg_attr(rydshift, rydshift::host(getter = "draining", throws, promise))]
    pub fn draining(
        &self,
        feature: crate::features::WebTransportDraining,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.close`).
    #[cfg_attr(rydshift, rydshift::host(method = "close", throws))]
    pub fn close(&self) -> Result<(), WebTransportCloseError> {
        match self.absent {}
    }

    /// `WebTransport.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.close`).
    #[cfg_attr(rydshift, rydshift::host(method = "close", throws))]
    pub fn close_with_close_info(
        &self,
        close_info: &WebTransportCloseInfo,
    ) -> Result<(), WebTransportCloseError> {
        let _ = close_info;
        match self.absent {}
    }

    /// `WebTransport.datagrams`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.datagrams`).
    #[cfg_attr(rydshift, rydshift::host(getter = "datagrams"))]
    pub fn datagrams(&self) -> WebTransportDatagramDuplexStream {
        match self.absent {}
    }

    /// `WebTransport.createBidirectionalStream`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.createBidirectionalStream`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createBidirectionalStream", throws, promise)
    )]
    pub fn create_bidirectional_stream(
        &self,
    ) -> Promised<Result<WebTransportBidirectionalStream, JsError>> {
        match self.absent {}
    }

    /// `WebTransport.createBidirectionalStream`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.createBidirectionalStream`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createBidirectionalStream", throws, promise)
    )]
    pub fn create_bidirectional_stream_with_options(
        &self,
        options: &WebTransportSendStreamOptions,
    ) -> Promised<Result<WebTransportBidirectionalStream, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `WebTransport.incomingBidirectionalStreams`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.incomingBidirectionalStreams`).
    #[cfg_attr(rydshift, rydshift::host(getter = "incomingBidirectionalStreams"))]
    pub fn incoming_bidirectional_streams(&self) -> ReadableStream {
        match self.absent {}
    }
}

impl WebTransport {
    /// `WebTransport.createUnidirectionalStream`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WebTransport.createUnidirectionalStream`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createUnidirectionalStream", throws, promise)
    )]
    pub fn create_unidirectional_stream(
        &self,
        feature: crate::features::WebTransportCreateUnidirectionalStream,
    ) -> Promised<Result<WritableStream, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.createUnidirectionalStream`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WebTransport.createUnidirectionalStream`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "createUnidirectionalStream", throws, promise)
    )]
    pub fn create_unidirectional_stream_with_options(
        &self,
        feature: crate::features::WebTransportCreateUnidirectionalStream,
        options: &WebTransportSendStreamOptions,
    ) -> Promised<Result<WritableStream, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `WebTransport.incomingUnidirectionalStreams`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.incomingUnidirectionalStreams`).
    #[cfg_attr(rydshift, rydshift::host(getter = "incomingUnidirectionalStreams"))]
    pub fn incoming_unidirectional_streams(&self) -> ReadableStream {
        match self.absent {}
    }

    /// `WebTransport.createSendGroup`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport.createSendGroup`).
    #[cfg_attr(rydshift, rydshift::host(method = "createSendGroup"))]
    pub fn create_send_group(
        &self,
        feature: crate::features::WebTransportCreateSendGroup,
    ) -> WebTransportSendGroup {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransport.supportsReliableOnly`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.WebTransport.supportsReliableOnly_static`).
    #[cfg_attr(
        rydshift,
        rydshift::host(static_getter = "WebTransport.supportsReliableOnly")
    )]
    pub fn supports_reliable_only(
        scope: &Global,
        feature: crate::features::WebTransportSupportsReliableOnly,
    ) -> bool {
        let _ = feature;
        match scope.absent {}
    }
}
