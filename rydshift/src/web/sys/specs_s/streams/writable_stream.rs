// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WritableStream`: [MDN](https://developer.mozilla.org/docs/Web/API/WritableStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WritableStream"))]
pub struct WritableStream {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WritableStream {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WritableStream {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WritableStream {}

impl Handle for WritableStream {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WritableStream {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WritableStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WritableStream {
    /// `new WritableStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "WritableStream", throws))]
    pub fn new(scope: &Global) -> Result<WritableStream, JsError> {
        match scope.absent {}
    }

    /// `new WritableStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "WritableStream", throws))]
    pub fn new_with_underlying_sink(
        scope: &Global,
        underlying_sink: &JsValue,
    ) -> Result<WritableStream, JsError> {
        let _ = underlying_sink;
        match scope.absent {}
    }

    /// `new WritableStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "WritableStream", throws))]
    pub fn new_with_underlying_sink_and_strategy(
        scope: &Global,
        underlying_sink: &JsValue,
        strategy: &QueuingStrategy,
    ) -> Result<WritableStream, JsError> {
        let _ = (underlying_sink, strategy);
        match scope.absent {}
    }

    /// `WritableStream.locked`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "locked"))]
    pub fn locked(&self) -> bool {
        match self.absent {}
    }

    /// `WritableStream.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort", throws, promise))]
    pub fn abort(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `WritableStream.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort", throws, promise))]
    pub fn abort_with_reason(&self, reason: &JsValue) -> Promised<Result<(), JsError>> {
        let _ = reason;
        match self.absent {}
    }

    /// `WritableStream.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws, promise))]
    pub fn close(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `WritableStream.getWriter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getWriter", throws))]
    pub fn get_writer(&self) -> Result<WritableStreamDefaultWriter, WritableStreamGetWriterError> {
        match self.absent {}
    }
}

/// `WritableStreamDefaultWriter`: [MDN](https://developer.mozilla.org/docs/Web/API/WritableStreamDefaultWriter).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "WritableStreamDefaultWriter")
)]
pub struct WritableStreamDefaultWriter {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WritableStreamDefaultWriter {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WritableStreamDefaultWriter {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WritableStreamDefaultWriter {}

impl Handle for WritableStreamDefaultWriter {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WritableStreamDefaultWriter {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "WritableStreamDefaultWriter")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
