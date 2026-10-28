// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ReadableStreamByobReader {
    /// `new ReadableStreamBYOBReader(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader.ReadableStreamBYOBReader`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ReadableStreamBYOBReader", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::ReadableStreamByobReader,
        stream: &ReadableStream,
    ) -> Result<ReadableStreamByobReader, TypeError> {
        let _ = (feature, stream);
        match scope.absent {}
    }

    /// `ReadableStreamBYOBReader.read`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader.read`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "read", throws, promise))]
    pub fn read(&self, view: &[u8]) -> Promised<Result<ReadableStreamReadResult, JsError>> {
        let _ = view;
        match self.absent {}
    }

    /// `ReadableStreamBYOBReader.read`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader.read`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "read", throws, promise))]
    pub fn read_with_options(
        &self,
        view: &[u8],
        options: &ReadableStreamByobReaderReadOptions,
    ) -> Promised<Result<ReadableStreamReadResult, JsError>> {
        let _ = (view, options);
        match self.absent {}
    }

    /// `ReadableStreamBYOBReader.releaseLock`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader.releaseLock`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "releaseLock"))]
    pub fn release_lock(&self) {
        match self.absent {}
    }

    /// `ReadableStreamBYOBReader.closed`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader.closed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "closed", promise))]
    pub fn closed(&self) -> Promised<()> {
        match self.absent {}
    }

    /// `ReadableStreamBYOBReader.cancel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader.cancel`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancel", throws, promise))]
    pub fn cancel(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ReadableStreamBYOBReader.cancel`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader.cancel`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancel", throws, promise))]
    pub fn cancel_with_reason(&self, reason: &JsValue) -> Promised<Result<(), JsError>> {
        let _ = reason;
        match self.absent {}
    }
}

/// `ReadableStreamDefaultController`: [MDN](https://developer.mozilla.org/docs/Web/API/ReadableStreamDefaultController).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "ReadableStreamDefaultController")
)]
pub struct ReadableStreamDefaultController {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ReadableStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ReadableStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ReadableStreamDefaultController {}

impl Handle for ReadableStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ReadableStreamDefaultController {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ReadableStreamDefaultController")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ReadableStreamDefaultController {
    /// `ReadableStreamDefaultController.desiredSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "desiredSize"))]
    pub fn desired_size(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `ReadableStreamDefaultController.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), TypeError> {
        match self.absent {}
    }

    /// `ReadableStreamDefaultController.enqueue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enqueue", throws))]
    pub fn enqueue(&self) -> Result<(), ReadableStreamDefaultControllerEnqueueError> {
        match self.absent {}
    }

    /// `ReadableStreamDefaultController.enqueue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enqueue", throws))]
    pub fn enqueue_with_chunk(
        &self,
        chunk: &JsValue,
    ) -> Result<(), ReadableStreamDefaultControllerEnqueueError> {
        let _ = chunk;
        match self.absent {}
    }

    /// `ReadableStreamDefaultController.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error(&self) {
        match self.absent {}
    }

    /// `ReadableStreamDefaultController.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error_with_e(&self, e: &JsValue) {
        let _ = e;
        match self.absent {}
    }
}
