// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `BufferSourceOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BufferSourceOrString {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<Vec<u8>> for BufferSourceOrString {
    fn from(value: Vec<u8>) -> Self {
        BufferSourceOrString::BufferSource(value)
    }
}

impl From<String> for BufferSourceOrString {
    fn from(value: String) -> Self {
        BufferSourceOrString::String(value)
    }
}

impl From<&str> for BufferSourceOrString {
    fn from(value: &str) -> Self {
        BufferSourceOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `PushMessageDataInit` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum PushMessageDataInit {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<Vec<u8>> for PushMessageDataInit {
    fn from(value: Vec<u8>) -> Self {
        PushMessageDataInit::BufferSource(value)
    }
}

impl From<String> for PushMessageDataInit {
    fn from(value: String) -> Self {
        PushMessageDataInit::String(value)
    }
}

impl From<&str> for PushMessageDataInit {
    fn from(value: &str) -> Self {
        PushMessageDataInit::String(value.to_string())
    }
}

/// One of the platform's types the union `TaskPriorityOrTaskSignal` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TaskPriorityOrTaskSignal {
    TaskPriority(TaskPriority),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TaskSignal"))]
    TaskSignal(TaskSignal),
}

impl From<TaskPriority> for TaskPriorityOrTaskSignal {
    fn from(value: TaskPriority) -> Self {
        TaskPriorityOrTaskSignal::TaskPriority(value)
    }
}

impl From<TaskSignal> for TaskPriorityOrTaskSignal {
    fn from(value: TaskSignal) -> Self {
        TaskPriorityOrTaskSignal::TaskSignal(value)
    }
}

/// One of the platform's types the union `CssNumericValueOrCssKeywordValue` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum CssNumericValueOrCssKeywordValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSKeywordValue"))]
    CssKeywordValue(CssKeywordValue),
}

impl From<CssNumericValue> for CssNumericValueOrCssKeywordValue {
    fn from(value: CssNumericValue) -> Self {
        CssNumericValueOrCssKeywordValue::CssNumericValue(value)
    }
}

impl From<CssKeywordValue> for CssNumericValueOrCssKeywordValue {
    fn from(value: CssKeywordValue) -> Self {
        CssNumericValueOrCssKeywordValue::CssKeywordValue(value)
    }
}

/// One of the platform's types the union `StringOrValueSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrValueSequence {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    ValueSequence(Vec<CssNumericValueOrCssKeywordValue>),
}

impl From<String> for StringOrValueSequence {
    fn from(value: String) -> Self {
        StringOrValueSequence::String(value)
    }
}

impl From<&str> for StringOrValueSequence {
    fn from(value: &str) -> Self {
        StringOrValueSequence::String(value.to_string())
    }
}

impl From<Vec<CssNumericValueOrCssKeywordValue>> for StringOrValueSequence {
    fn from(value: Vec<CssNumericValueOrCssKeywordValue>) -> Self {
        StringOrValueSequence::ValueSequence(value)
    }
}

/// One of the platform's types the union `RouterSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RouterSource {
    RouterSourceDict(Box<RouterSourceDict>),
    RouterSourceEnum(RouterSourceEnum),
}

impl From<RouterSourceDict> for RouterSource {
    fn from(value: RouterSourceDict) -> Self {
        RouterSource::RouterSourceDict(Box::new(value))
    }
}

impl From<RouterSourceEnum> for RouterSource {
    fn from(value: RouterSourceEnum) -> Self {
        RouterSource::RouterSourceEnum(value)
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnrestrictedDouble(f64),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<f64> for UnrestrictedDoubleOrString {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrString::UnrestrictedDouble(value)
    }
}

impl From<String> for UnrestrictedDoubleOrString {
    fn from(value: String) -> Self {
        UnrestrictedDoubleOrString::String(value)
    }
}

impl From<&str> for UnrestrictedDoubleOrString {
    fn from(value: &str) -> Self {
        UnrestrictedDoubleOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `AudioContextLatencyCategoryOrDouble` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum AudioContextLatencyCategoryOrDouble {
    AudioContextLatencyCategory(AudioContextLatencyCategory),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    Double(f64),
}

impl From<AudioContextLatencyCategory> for AudioContextLatencyCategoryOrDouble {
    fn from(value: AudioContextLatencyCategory) -> Self {
        AudioContextLatencyCategoryOrDouble::AudioContextLatencyCategory(value)
    }
}

impl From<f64> for AudioContextLatencyCategoryOrDouble {
    fn from(value: f64) -> Self {
        AudioContextLatencyCategoryOrDouble::Double(value)
    }
}
