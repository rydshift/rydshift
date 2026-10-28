// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ReadableStream {
    /// `ReadableStream.pipeTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pipeTo", throws, promise))]
    pub fn pipe_to(&self, destination: &WritableStream) -> Promised<Result<(), JsError>> {
        let _ = destination;
        match self.absent {}
    }

    /// `ReadableStream.pipeTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pipeTo", throws, promise))]
    pub fn pipe_to_with_options(
        &self,
        destination: &WritableStream,
        options: &StreamPipeOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (destination, options);
        match self.absent {}
    }

    /// `ReadableStream.tee`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "tee", throws))]
    pub fn tee(&self) -> Result<Vec<ReadableStream>, JsError> {
        match self.absent {}
    }
}

/// `ReadableStreamDefaultReader`: [MDN](https://developer.mozilla.org/docs/Web/API/ReadableStreamDefaultReader).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "ReadableStreamDefaultReader")
)]
pub struct ReadableStreamDefaultReader {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ReadableStreamDefaultReader {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ReadableStreamDefaultReader {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ReadableStreamDefaultReader {}

impl Handle for ReadableStreamDefaultReader {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ReadableStreamDefaultReader {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ReadableStreamDefaultReader")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ReadableStreamDefaultReader {
    /// `new ReadableStreamDefaultReader(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ReadableStreamDefaultReader", throws)
    )]
    pub fn new(
        scope: &Global,
        stream: &ReadableStream,
    ) -> Result<ReadableStreamDefaultReader, TypeError> {
        let _ = stream;
        match scope.absent {}
    }

    /// `ReadableStreamDefaultReader.read`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "read", throws, promise))]
    pub fn read(&self) -> Promised<Result<ReadableStreamReadResult, JsError>> {
        match self.absent {}
    }

    /// `ReadableStreamDefaultReader.releaseLock`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "releaseLock"))]
    pub fn release_lock(&self) {
        match self.absent {}
    }

    /// `ReadableStreamDefaultReader.closed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "closed", promise))]
    pub fn closed(&self) -> Promised<()> {
        match self.absent {}
    }

    /// `ReadableStreamDefaultReader.cancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancel", throws, promise))]
    pub fn cancel(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ReadableStreamDefaultReader.cancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancel", throws, promise))]
    pub fn cancel_with_reason(&self, reason: &JsValue) -> Promised<Result<(), JsError>> {
        let _ = reason;
        match self.absent {}
    }
}

/// `ReadableStreamBYOBReader`: [MDN](https://developer.mozilla.org/docs/Web/API/ReadableStreamBYOBReader).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReadableStreamBYOBReader`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ReadableStreamBYOBReader"))]
pub struct ReadableStreamByobReader {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ReadableStreamByobReader {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ReadableStreamByobReader {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ReadableStreamByobReader {}

impl Handle for ReadableStreamByobReader {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ReadableStreamByobReader {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ReadableStreamBYOBReader"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
