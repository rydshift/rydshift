// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ReadableByteStreamController`: [MDN](https://developer.mozilla.org/docs/Web/API/ReadableByteStreamController).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "ReadableByteStreamController")
)]
pub struct ReadableByteStreamController {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ReadableByteStreamController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ReadableByteStreamController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ReadableByteStreamController {}

impl Handle for ReadableByteStreamController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ReadableByteStreamController {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ReadableByteStreamController")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ReadableByteStreamController {
    /// `ReadableByteStreamController.byobRequest`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController.byobRequest`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "byobRequest", throws))]
    pub fn byob_request(
        &self,
    ) -> Result<Option<ReadableStreamByobRequest>, ReadableByteStreamControllerByobRequestError>
    {
        match self.absent {}
    }

    /// `ReadableByteStreamController.desiredSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController.desiredSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "desiredSize"))]
    pub fn desired_size(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `ReadableByteStreamController.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), TypeError> {
        match self.absent {}
    }

    /// `ReadableByteStreamController.enqueue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController.enqueue`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enqueue", throws))]
    pub fn enqueue(&self, chunk: &[u8]) -> Result<(), TypeError> {
        let _ = chunk;
        match self.absent {}
    }

    /// `ReadableByteStreamController.error`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error(&self) {
        match self.absent {}
    }

    /// `ReadableByteStreamController.error`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableByteStreamController.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error_with_e(&self, e: &JsValue) {
        let _ = e;
        match self.absent {}
    }
}

/// `ReadableStreamBYOBRequest`: [MDN](https://developer.mozilla.org/docs/Web/API/ReadableStreamBYOBRequest).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBRequest`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ReadableStreamBYOBRequest"))]
pub struct ReadableStreamByobRequest {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ReadableStreamByobRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ReadableStreamByobRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ReadableStreamByobRequest {}

impl Handle for ReadableStreamByobRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ReadableStreamByobRequest {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ReadableStreamBYOBRequest")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ReadableStreamByobRequest {
    /// `ReadableStreamBYOBRequest.view`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBRequest.view`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "view"))]
    pub fn view(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `ReadableStreamBYOBRequest.respond`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBRequest.respond`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "respond", throws))]
    pub fn respond(&self, bytes_written: u64) -> Result<(), ReadableStreamByobRequestRespondError> {
        let _ = bytes_written;
        match self.absent {}
    }

    /// `ReadableStreamBYOBRequest.respondWithNewView`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBRequest.respondWithNewView`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "respondWithNewView", throws))]
    pub fn respond_with_new_view(
        &self,
        view: &[u8],
    ) -> Result<(), ReadableStreamByobRequestRespondWithNewViewError> {
        let _ = view;
        match self.absent {}
    }
}
