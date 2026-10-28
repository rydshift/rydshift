// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WritableStreamDefaultWriter {
    /// `new WritableStreamDefaultWriter(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "WritableStreamDefaultWriter", throws)
    )]
    pub fn new(
        scope: &Global,
        stream: &WritableStream,
    ) -> Result<WritableStreamDefaultWriter, TypeError> {
        let _ = stream;
        match scope.absent {}
    }

    /// `WritableStreamDefaultWriter.closed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "closed", promise))]
    pub fn closed(&self) -> Promised<()> {
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.desiredSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "desiredSize", throws))]
    pub fn desired_size(&self) -> Result<Option<f64>, TypeError> {
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.ready`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ready", promise))]
    pub fn ready(&self) -> Promised<()> {
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort", throws, promise))]
    pub fn abort(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort", throws, promise))]
    pub fn abort_with_reason(&self, reason: &JsValue) -> Promised<Result<(), JsError>> {
        let _ = reason;
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws, promise))]
    pub fn close(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.releaseLock`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "releaseLock"))]
    pub fn release_lock(&self) {
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.write`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "write", throws, promise))]
    pub fn write(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `WritableStreamDefaultWriter.write`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "write", throws, promise))]
    pub fn write_with_chunk(&self, chunk: &JsValue) -> Promised<Result<(), JsError>> {
        let _ = chunk;
        match self.absent {}
    }
}

/// `WritableStreamDefaultController`: [MDN](https://developer.mozilla.org/docs/Web/API/WritableStreamDefaultController).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WritableStreamDefaultController")
)]
pub struct WritableStreamDefaultController {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WritableStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WritableStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WritableStreamDefaultController {}

impl Handle for WritableStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WritableStreamDefaultController {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "WritableStreamDefaultController")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WritableStreamDefaultController {
    /// `WritableStreamDefaultController.signal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "signal"))]
    pub fn signal(&self) -> AbortSignal {
        match self.absent {}
    }

    /// `WritableStreamDefaultController.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error(&self) {
        match self.absent {}
    }

    /// `WritableStreamDefaultController.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error_with_e(&self, e: &JsValue) {
        let _ = e;
        match self.absent {}
    }
}

/// `TransformStream`: [MDN](https://developer.mozilla.org/docs/Web/API/TransformStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TransformStream"))]
pub struct TransformStream {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TransformStream {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TransformStream {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TransformStream {}

impl Handle for TransformStream {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TransformStream {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TransformStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
