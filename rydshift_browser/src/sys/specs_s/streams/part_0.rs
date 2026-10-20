// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TextDecoderStream {
    /// `TextDecoderStream.readable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "readable"))]
    pub fn readable(&self) -> ReadableStream {
        match self.absent {}
    }

    /// `TextDecoderStream.writable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "writable"))]
    pub fn writable(&self) -> WritableStream {
        match self.absent {}
    }
}

impl TextEncoderStream {
    /// `TextEncoderStream.readable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "readable"))]
    pub fn readable(&self) -> ReadableStream {
        match self.absent {}
    }

    /// `TextEncoderStream.writable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "writable"))]
    pub fn writable(&self) -> WritableStream {
        match self.absent {}
    }
}

/// `ReadableStream`: [MDN](https://developer.mozilla.org/docs/Web/API/ReadableStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "ReadableStream"))]
pub struct ReadableStream {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ReadableStream {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ReadableStream {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ReadableStream {}

impl Handle for ReadableStream {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ReadableStream {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ReadableStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ReadableStream {
    /// `new ReadableStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "ReadableStream", throws))]
    pub fn new(scope: &Global) -> Result<ReadableStream, JsError> {
        match scope.absent {}
    }

    /// `new ReadableStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "ReadableStream", throws))]
    pub fn new_with_underlying_source(
        scope: &Global,
        underlying_source: &JsValue,
    ) -> Result<ReadableStream, JsError> {
        let _ = underlying_source;
        match scope.absent {}
    }

    /// `new ReadableStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "ReadableStream", throws))]
    pub fn new_with_underlying_source_and_strategy(
        scope: &Global,
        underlying_source: &JsValue,
        strategy: &QueuingStrategy,
    ) -> Result<ReadableStream, JsError> {
        let _ = (underlying_source, strategy);
        match scope.absent {}
    }

    /// `ReadableStream.locked`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "locked"))]
    pub fn locked(&self) -> bool {
        match self.absent {}
    }

    /// `ReadableStream.cancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "cancel", throws, promise))]
    pub fn cancel(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `ReadableStream.cancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "cancel", throws, promise))]
    pub fn cancel_with_reason(&self, reason: &JsValue) -> Promised<Result<(), JsError>> {
        let _ = reason;
        match self.absent {}
    }

    /// `ReadableStream.getReader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getReader", throws))]
    pub fn get_reader(&self) -> Result<ReadableStreamReader, ReadableStreamGetReaderError> {
        match self.absent {}
    }

    /// `ReadableStream.getReader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getReader", throws))]
    pub fn get_reader_with_options(
        &self,
        options: &ReadableStreamGetReaderOptions,
    ) -> Result<ReadableStreamReader, ReadableStreamGetReaderError> {
        let _ = options;
        match self.absent {}
    }

    /// `ReadableStream.pipeThrough`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "pipeThrough", throws))]
    pub fn pipe_through(
        &self,
        transform: &ReadableWritablePair,
    ) -> Result<ReadableStream, ReadableStreamPipeThroughError> {
        let _ = transform;
        match self.absent {}
    }

    /// `ReadableStream.pipeThrough`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "pipeThrough", throws))]
    pub fn pipe_through_with_options(
        &self,
        transform: &ReadableWritablePair,
        options: &StreamPipeOptions,
    ) -> Result<ReadableStream, ReadableStreamPipeThroughError> {
        let _ = (transform, options);
        match self.absent {}
    }
}

impl ReadableStream {
    /// `ReadableStream.pipeTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "pipeTo", throws, promise))]
    pub fn pipe_to(&self, destination: &WritableStream) -> Promised<Result<(), JsError>> {
        let _ = destination;
        match self.absent {}
    }

    /// `ReadableStream.pipeTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "pipeTo", throws, promise))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "tee", throws))]
    pub fn tee(&self) -> Result<Vec<ReadableStream>, JsError> {
        match self.absent {}
    }
}
