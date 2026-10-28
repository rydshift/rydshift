// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CountQueuingStrategy`: [MDN](https://developer.mozilla.org/docs/Web/API/CountQueuingStrategy).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CountQueuingStrategy"))]
pub struct CountQueuingStrategy {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CountQueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CountQueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CountQueuingStrategy {}

impl Handle for CountQueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CountQueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CountQueuingStrategy"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CountQueuingStrategy {
    /// `new CountQueuingStrategy(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CountQueuingStrategy"))]
    pub fn new(scope: &Global, init: &QueuingStrategyInit) -> CountQueuingStrategy {
        let _ = init;
        match scope.absent {}
    }

    /// `CountQueuingStrategy.highWaterMark`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "highWaterMark"))]
    pub fn high_water_mark(&self) -> f64 {
        match self.absent {}
    }

    /// `CountQueuingStrategy.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> JsFunction {
        match self.absent {}
    }
}

/// The dictionary `QueuingStrategy`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct QueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "highWaterMark"))]
    pub high_water_mark: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "size"))]
    pub size: Option<JsFunction>,
}

/// The dictionary `ReadableStreamGetReaderOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ReadableStreamGetReaderOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mode"))]
    pub mode: Option<ReadableStreamReaderMode>,
}

/// The dictionary `ReadableWritablePair`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct ReadableWritablePair {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "readable"))]
    pub readable: ReadableStream,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "writable"))]
    pub writable: WritableStream,
}

/// The dictionary `StreamPipeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct StreamPipeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preventClose"))]
    pub prevent_close: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preventAbort"))]
    pub prevent_abort: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preventCancel"))]
    pub prevent_cancel: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `ReadableStreamReadResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ReadableStreamReadResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "value"))]
    pub value: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "done"))]
    pub done: Option<bool>,
}

/// The dictionary `ReadableStreamBYOBReaderReadOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ReadableStreamByobReaderReadOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "min"))]
    pub min: Option<u64>,
}

/// The dictionary `QueuingStrategyInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct QueuingStrategyInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "highWaterMark"))]
    pub high_water_mark: f64,
}

/// The enumeration `ReadableStreamReaderMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReadableStreamReaderMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "byob"))]
    Byob,
}

/// The enumeration `ReadableStreamType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ReadableStreamType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bytes"))]
    Bytes,
}
