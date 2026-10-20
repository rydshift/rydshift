// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebTransportReceiveStream`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransportReceiveStream).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportReceiveStream`).
#[cfg_attr(rydshift, rydshift::host(interface = "WebTransportReceiveStream"))]
pub struct WebTransportReceiveStream {
    pub(in crate::sys) parent: ReadableStream,
}

impl std::ops::Deref for WebTransportReceiveStream {
    type Target = ReadableStream;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &ReadableStream {
        &self.parent
    }
}

impl Clone for WebTransportReceiveStream {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransportReceiveStream {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransportReceiveStream {}

impl Handle for WebTransportReceiveStream {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransportReceiveStream {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebTransportReceiveStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebTransportReceiveStream {
    /// `WebTransportReceiveStream.getStats`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportReceiveStream.getStats`).
    #[cfg_attr(rydshift, rydshift::host(method = "getStats", throws, promise))]
    pub fn get_stats(&self) -> Promised<Result<WebTransportReceiveStreamStats, JsError>> {
        match self.absent {}
    }
}

/// `WebTransportBidirectionalStream`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransportBidirectionalStream).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportBidirectionalStream`).
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "WebTransportBidirectionalStream")
)]
pub struct WebTransportBidirectionalStream {
    pub(in crate::sys) absent: Absent,
}

impl Clone for WebTransportBidirectionalStream {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransportBidirectionalStream {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransportBidirectionalStream {}

impl Handle for WebTransportBidirectionalStream {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransportBidirectionalStream {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "WebTransportBidirectionalStream")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebTransportBidirectionalStream {
    /// `WebTransportBidirectionalStream.readable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportBidirectionalStream.readable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "readable"))]
    pub fn readable(&self) -> ReadableStream {
        match self.absent {}
    }

    /// `WebTransportBidirectionalStream.writable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportBidirectionalStream.writable`).
    #[cfg_attr(rydshift, rydshift::host(getter = "writable"))]
    pub fn writable(&self) -> WritableStream {
        match self.absent {}
    }
}

/// `WebTransportError`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransportError).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportError`).
#[cfg_attr(rydshift, rydshift::host(interface = "WebTransportError"))]
pub struct WebTransportError {
    pub(in crate::sys) parent: DomException,
}

impl std::ops::Deref for WebTransportError {
    type Target = DomException;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &DomException {
        &self.parent
    }
}

impl Clone for WebTransportError {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransportError {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransportError {}

impl Handle for WebTransportError {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransportError {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebTransportError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
