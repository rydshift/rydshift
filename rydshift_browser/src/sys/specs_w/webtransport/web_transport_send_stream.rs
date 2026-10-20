// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebTransportSendStream`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransportSendStream).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream`).
#[cfg_attr(rydshift, rydshift::host(interface = "WebTransportSendStream"))]
pub struct WebTransportSendStream {
    pub(in crate::sys) parent: WritableStream,
}

impl std::ops::Deref for WebTransportSendStream {
    type Target = WritableStream;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &WritableStream {
        &self.parent
    }
}

impl Clone for WebTransportSendStream {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransportSendStream {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransportSendStream {}

impl Handle for WebTransportSendStream {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransportSendStream {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebTransportSendStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebTransportSendStream {
    /// `WebTransportSendStream.sendGroup`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendGroup`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sendGroup"))]
    pub fn send_group(
        &self,
        feature: crate::features::WebTransportSendStreamSendGroup,
    ) -> Option<WebTransportSendGroup> {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransportSendStream.sendGroup`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendGroup`).
    #[cfg_attr(rydshift, rydshift::host(setter = "sendGroup", throws))]
    pub fn set_send_group(
        &self,
        feature: crate::features::WebTransportSendStreamSendGroup,
        value: Option<&WebTransportSendGroup>,
    ) -> Result<(), InvalidStateError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebTransportSendStream.sendOrder`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendOrder`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sendOrder"))]
    pub fn send_order(&self, feature: crate::features::WebTransportSendStreamSendOrder) -> i64 {
        let _ = feature;
        match self.absent {}
    }

    /// `WebTransportSendStream.sendOrder`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.sendOrder`).
    #[cfg_attr(rydshift, rydshift::host(setter = "sendOrder"))]
    pub fn set_send_order(
        &self,
        feature: crate::features::WebTransportSendStreamSendOrder,
        value: i64,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebTransportSendStream.getStats`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendStream.getStats`).
    #[cfg_attr(rydshift, rydshift::host(method = "getStats", throws, promise))]
    pub fn get_stats(&self) -> Promised<Result<WebTransportSendStreamStats, JsError>> {
        match self.absent {}
    }
}

/// `WebTransportSendGroup`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransportSendGroup).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendGroup`).
#[cfg_attr(rydshift, rydshift::host(interface = "WebTransportSendGroup"))]
pub struct WebTransportSendGroup {
    pub(in crate::sys) absent: Absent,
}

impl Clone for WebTransportSendGroup {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransportSendGroup {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransportSendGroup {}

impl Handle for WebTransportSendGroup {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransportSendGroup {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebTransportSendGroup"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebTransportSendGroup {
    /// `WebTransportSendGroup.getStats`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportSendGroup.getStats`).
    #[cfg_attr(rydshift, rydshift::host(method = "getStats", throws, promise))]
    pub fn get_stats(&self) -> Promised<Result<WebTransportSendStreamStats, JsError>> {
        match self.absent {}
    }
}
