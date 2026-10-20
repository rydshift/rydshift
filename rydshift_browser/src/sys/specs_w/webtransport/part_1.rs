// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebTransportDatagramDuplexStream {
    /// `WebTransportDatagramDuplexStream.createWritable`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.createWritable`).
    #[cfg_attr(rydshift, rydshift::host(method = "createWritable", throws))]
    pub fn create_writable(
        &self,
        feature: crate::features::WebTransportDatagramDuplexStreamCreateWritable,
    ) -> Result<WebTransportDatagramsWritable, JsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.createWritable`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.createWritable`).
    #[cfg_attr(rydshift, rydshift::host(method = "createWritable", throws))]
    pub fn create_writable_with_options(
        &self,
        feature: crate::features::WebTransportDatagramDuplexStreamCreateWritable,
        options: &WebTransportSendOptions,
    ) -> Result<WebTransportDatagramsWritable, JsError> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.readable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.readable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "readable"))]
    pub fn readable(&self) -> ReadableStream {
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.maxDatagramSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.maxDatagramSize`).
    #[cfg_attr(rydshift, rydshift::host(getter = "maxDatagramSize"))]
    pub fn max_datagram_size(&self) -> u32 {
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.incomingMaxAge`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.incomingMaxAge`).
    #[cfg_attr(rydshift, rydshift::host(getter = "incomingMaxAge"))]
    pub fn incoming_max_age(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.incomingMaxAge`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.incomingMaxAge`).
    #[cfg_attr(rydshift, rydshift::host(setter = "incomingMaxAge", throws))]
    pub fn set_incoming_max_age(&self, value: Option<f64>) -> Result<(), RangeError> {
        let _ = value;
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.outgoingMaxAge`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.outgoingMaxAge`).
    #[cfg_attr(rydshift, rydshift::host(getter = "outgoingMaxAge"))]
    pub fn outgoing_max_age(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.outgoingMaxAge`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.outgoingMaxAge`).
    #[cfg_attr(rydshift, rydshift::host(setter = "outgoingMaxAge"))]
    pub fn set_outgoing_max_age(&self, value: Option<f64>) {
        let _ = value;
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`).
    #[cfg_attr(rydshift, rydshift::host(getter = "incomingMaxBufferedDatagrams"))]
    pub fn incoming_max_buffered_datagrams(
        &self,
        feature: crate::features::WebTransportDatagramDuplexStreamIncomingMaxBufferedDatagrams,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.incomingMaxBufferedDatagrams`).
    #[cfg_attr(rydshift, rydshift::host(setter = "incomingMaxBufferedDatagrams"))]
    pub fn set_incoming_max_buffered_datagrams(
        &self,
        feature: crate::features::WebTransportDatagramDuplexStreamIncomingMaxBufferedDatagrams,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl WebTransportDatagramDuplexStream {
    /// `WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`).
    #[cfg_attr(rydshift, rydshift::host(getter = "outgoingMaxBufferedDatagrams"))]
    pub fn outgoing_max_buffered_datagrams(
        &self,
        feature: crate::features::WebTransportDatagramDuplexStreamOutgoingMaxBufferedDatagrams,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream.outgoingMaxBufferedDatagrams`).
    #[cfg_attr(rydshift, rydshift::host(setter = "outgoingMaxBufferedDatagrams"))]
    pub fn set_outgoing_max_buffered_datagrams(
        &self,
        feature: crate::features::WebTransportDatagramDuplexStreamOutgoingMaxBufferedDatagrams,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `WebTransport`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransport).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransport`).
#[cfg_attr(rydshift, rydshift::host(interface = "WebTransport"))]
pub struct WebTransport {
    pub(in crate::sys) absent: Absent,
}

impl Clone for WebTransport {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransport {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransport {}

impl Handle for WebTransport {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransport {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebTransport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
