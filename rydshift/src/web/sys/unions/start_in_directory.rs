// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `StartInDirectory` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StartInDirectory {
    WellKnownDirectory(WellKnownDirectory),
    FileSystemHandle(FileSystemHandle),
}

impl From<WellKnownDirectory> for StartInDirectory {
    fn from(value: WellKnownDirectory) -> Self {
        StartInDirectory::WellKnownDirectory(value)
    }
}

impl From<FileSystemHandle> for StartInDirectory {
    fn from(value: FileSystemHandle) -> Self {
        StartInDirectory::FileSystemHandle(value)
    }
}

/// One of the platform's types the union `DoubleOrDoubleSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum DoubleOrDoubleSequence {
    Double(f64),
    DoubleSequence(Vec<f64>),
}

impl From<f64> for DoubleOrDoubleSequence {
    fn from(value: f64) -> Self {
        DoubleOrDoubleSequence::Double(value)
    }
}

impl From<Vec<f64>> for DoubleOrDoubleSequence {
    fn from(value: Vec<f64>) -> Self {
        DoubleOrDoubleSequence::DoubleSequence(value)
    }
}

/// One of the platform's types the union `BooleanOrMediaTrackConstraints` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BooleanOrMediaTrackConstraints {
    Boolean(bool),
    MediaTrackConstraints(Box<MediaTrackConstraints>),
}

impl From<bool> for BooleanOrMediaTrackConstraints {
    fn from(value: bool) -> Self {
        BooleanOrMediaTrackConstraints::Boolean(value)
    }
}

impl From<MediaTrackConstraints> for BooleanOrMediaTrackConstraints {
    fn from(value: MediaTrackConstraints) -> Self {
        BooleanOrMediaTrackConstraints::MediaTrackConstraints(Box::new(value))
    }
}

/// One of the platform's types the union `StringOrLanguageModelMessageContentSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrLanguageModelMessageContentSequence {
    String(String),
    LanguageModelMessageContentSequence(Vec<LanguageModelMessageContent>),
}

impl From<String> for StringOrLanguageModelMessageContentSequence {
    fn from(value: String) -> Self {
        StringOrLanguageModelMessageContentSequence::String(value)
    }
}

impl From<&str> for StringOrLanguageModelMessageContentSequence {
    fn from(value: &str) -> Self {
        StringOrLanguageModelMessageContentSequence::String(value.to_string())
    }
}

impl From<Vec<LanguageModelMessageContent>> for StringOrLanguageModelMessageContentSequence {
    fn from(value: Vec<LanguageModelMessageContent>) -> Self {
        StringOrLanguageModelMessageContentSequence::LanguageModelMessageContentSequence(value)
    }
}

/// One of the platform's types the union `BufferSourceOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BufferSourceOrString {
    BufferSource(Vec<u8>),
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
    CssNumericValue(CssNumericValue),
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
    String(String),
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
