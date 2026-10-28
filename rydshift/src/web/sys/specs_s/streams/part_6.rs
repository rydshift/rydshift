// What `streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl TransformStream {
    /// `new TransformStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TransformStream", throws))]
    pub fn new(scope: &Global) -> Result<TransformStream, JsError> {
        match scope.absent {}
    }

    /// `new TransformStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TransformStream", throws))]
    pub fn new_with_transformer(
        scope: &Global,
        transformer: &JsValue,
    ) -> Result<TransformStream, JsError> {
        let _ = transformer;
        match scope.absent {}
    }

    /// `new TransformStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TransformStream", throws))]
    pub fn new_with_transformer_and_writable_strategy(
        scope: &Global,
        transformer: &JsValue,
        writable_strategy: &QueuingStrategy,
    ) -> Result<TransformStream, JsError> {
        let _ = (transformer, writable_strategy);
        match scope.absent {}
    }

    /// `new TransformStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TransformStream", throws))]
    pub fn new_with_transformer_and_writable_strategy_and_readable_strategy(
        scope: &Global,
        transformer: &JsValue,
        writable_strategy: &QueuingStrategy,
        readable_strategy: &QueuingStrategy,
    ) -> Result<TransformStream, JsError> {
        let _ = (transformer, writable_strategy, readable_strategy);
        match scope.absent {}
    }

    /// `TransformStream.readable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readable"))]
    pub fn readable(&self) -> ReadableStream {
        match self.absent {}
    }

    /// `TransformStream.writable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "writable"))]
    pub fn writable(&self) -> WritableStream {
        match self.absent {}
    }
}

/// `TransformStreamDefaultController`: [MDN](https://developer.mozilla.org/docs/Web/API/TransformStreamDefaultController).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "TransformStreamDefaultController")
)]
pub struct TransformStreamDefaultController {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TransformStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TransformStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TransformStreamDefaultController {}

impl Handle for TransformStreamDefaultController {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TransformStreamDefaultController {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "TransformStreamDefaultController")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TransformStreamDefaultController {
    /// `TransformStreamDefaultController.desiredSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "desiredSize"))]
    pub fn desired_size(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `TransformStreamDefaultController.enqueue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enqueue", throws))]
    pub fn enqueue(&self) -> Result<(), TransformStreamDefaultControllerEnqueueError> {
        match self.absent {}
    }

    /// `TransformStreamDefaultController.enqueue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enqueue", throws))]
    pub fn enqueue_with_chunk(
        &self,
        chunk: &JsValue,
    ) -> Result<(), TransformStreamDefaultControllerEnqueueError> {
        let _ = chunk;
        match self.absent {}
    }

    /// `TransformStreamDefaultController.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error(&self) {
        match self.absent {}
    }

    /// `TransformStreamDefaultController.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "error"))]
    pub fn error_with_reason(&self, reason: &JsValue) {
        let _ = reason;
        match self.absent {}
    }

    /// `TransformStreamDefaultController.terminate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "terminate"))]
    pub fn terminate(&self) {
        match self.absent {}
    }
}

/// `ByteLengthQueuingStrategy`: [MDN](https://developer.mozilla.org/docs/Web/API/ByteLengthQueuingStrategy).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ByteLengthQueuingStrategy"))]
pub struct ByteLengthQueuingStrategy {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for ByteLengthQueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ByteLengthQueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ByteLengthQueuingStrategy {}

impl Handle for ByteLengthQueuingStrategy {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ByteLengthQueuingStrategy {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ByteLengthQueuingStrategy")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ByteLengthQueuingStrategy {
    /// `new ByteLengthQueuingStrategy(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ByteLengthQueuingStrategy")
    )]
    pub fn new(scope: &Global, init: &QueuingStrategyInit) -> ByteLengthQueuingStrategy {
        let _ = init;
        match scope.absent {}
    }

    /// `ByteLengthQueuingStrategy.highWaterMark`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "highWaterMark"))]
    pub fn high_water_mark(&self) -> f64 {
        match self.absent {}
    }

    /// `ByteLengthQueuingStrategy.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> JsFunction {
        match self.absent {}
    }
}
