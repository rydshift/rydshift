// What `websockets` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebSocket`: [MDN](https://developer.mozilla.org/docs/Web/API/WebSocket).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebSocket"))]
pub struct WebSocket {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for WebSocket {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for WebSocket {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebSocket {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebSocket {}

impl Handle for WebSocket {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebSocket {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebSocket"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebSocket {
    /// `new WebSocket(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "WebSocket", throws))]
    pub fn new(scope: &Global, url: &str) -> Result<WebSocket, JsError> {
        let _ = url;
        match scope.absent {}
    }

    /// `new WebSocket(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "WebSocket", throws))]
    pub fn new_with_protocols(
        scope: &Global,
        url: &str,
        protocols: StringOrStringSequence,
    ) -> Result<WebSocket, JsError> {
        let _ = (url, protocols);
        match scope.absent {}
    }

    /// `WebSocket.url`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `WebSocket.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readyState"))]
    pub fn ready_state(&self) -> u16 {
        match self.absent {}
    }

    /// `WebSocket.bufferedAmount`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bufferedAmount"))]
    pub fn buffered_amount(&self) -> u64 {
        match self.absent {}
    }

    /// `WebSocket.onopen`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onopen"))]
    pub fn onopen(&self) -> JsValue {
        match self.absent {}
    }

    /// `WebSocket.onopen`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onopen"))]
    pub fn set_onopen(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `WebSocket.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `WebSocket.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `WebSocket.onclose`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onclose"))]
    pub fn onclose(&self) -> JsValue {
        match self.absent {}
    }
}

impl WebSocket {
    /// `WebSocket.onclose`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onclose"))]
    pub fn set_onclose(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `WebSocket.extensions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "extensions"))]
    pub fn extensions(&self) -> String {
        match self.absent {}
    }

    /// `WebSocket.protocol`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "protocol"))]
    pub fn protocol(&self) -> String {
        match self.absent {}
    }

    /// `WebSocket.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), WebSocketCloseError> {
        match self.absent {}
    }

    /// `WebSocket.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close_with_code(&self, code: u16) -> Result<(), WebSocketCloseError> {
        let _ = code;
        match self.absent {}
    }

    /// `WebSocket.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close_with_code_and_reason(
        &self,
        code: u16,
        reason: &str,
    ) -> Result<(), WebSocketCloseError> {
        let _ = (code, reason);
        match self.absent {}
    }

    /// `WebSocket.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `WebSocket.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `WebSocket.binaryType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "binaryType"))]
    pub fn binary_type(&self) -> BinaryType {
        match self.absent {}
    }

    /// `WebSocket.binaryType`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "binaryType"))]
    pub fn set_binary_type(&self, value: BinaryType) {
        let _ = value;
        match self.absent {}
    }
}
