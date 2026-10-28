// What `webtransport` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebTransportDatagramsWritable`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransportDatagramsWritable).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramsWritable`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WebTransportDatagramsWritable")
)]
pub struct WebTransportDatagramsWritable {
    pub(in crate::web::sys) parent: WritableStream,
}

impl std::ops::Deref for WebTransportDatagramsWritable {
    type Target = WritableStream;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WritableStream {
        &self.parent
    }
}

impl Clone for WebTransportDatagramsWritable {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransportDatagramsWritable {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransportDatagramsWritable {}

impl Handle for WebTransportDatagramsWritable {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransportDatagramsWritable {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "WebTransportDatagramsWritable")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebTransportDatagramsWritable {
    /// `WebTransportDatagramsWritable.sendGroup`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramsWritable.sendGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sendGroup"))]
    pub fn send_group(&self) -> Option<WebTransportSendGroup> {
        match self.absent {}
    }

    /// `WebTransportDatagramsWritable.sendGroup`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramsWritable.sendGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "sendGroup", throws))]
    pub fn set_send_group(
        &self,
        value: Option<&WebTransportSendGroup>,
    ) -> Result<(), InvalidStateError> {
        let _ = value;
        match self.absent {}
    }

    /// `WebTransportDatagramsWritable.sendOrder`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramsWritable.sendOrder`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sendOrder"))]
    pub fn send_order(&self) -> i64 {
        match self.absent {}
    }

    /// `WebTransportDatagramsWritable.sendOrder`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramsWritable.sendOrder`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "sendOrder"))]
    pub fn set_send_order(&self, value: i64) {
        let _ = value;
        match self.absent {}
    }
}

/// `WebTransportDatagramDuplexStream`: [MDN](https://developer.mozilla.org/docs/Web/API/WebTransportDatagramDuplexStream).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebTransportDatagramDuplexStream`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WebTransportDatagramDuplexStream")
)]
pub struct WebTransportDatagramDuplexStream {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebTransportDatagramDuplexStream {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebTransportDatagramDuplexStream {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebTransportDatagramDuplexStream {}

impl Handle for WebTransportDatagramDuplexStream {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebTransportDatagramDuplexStream {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "WebTransportDatagramDuplexStream")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
