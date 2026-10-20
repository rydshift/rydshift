// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString {
    TimelineRangeOffset(Box<TimelineRangeOffset>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSKeywordValue"))]
    CssKeywordValue(CssKeywordValue),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<TimelineRangeOffset> for TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString {
    fn from(value: TimelineRangeOffset) -> Self {
        TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString::TimelineRangeOffset(
            Box::new(value),
        )
    }
}

impl From<CssNumericValue> for TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString {
    fn from(value: CssNumericValue) -> Self {
        TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString::CssNumericValue(value)
    }
}

impl From<CssKeywordValue> for TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString {
    fn from(value: CssKeywordValue) -> Self {
        TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString::CssKeywordValue(value)
    }
}

impl From<String> for TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString {
    fn from(value: String) -> Self {
        TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString::String(value)
    }
}

impl From<&str> for TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString {
    fn from(value: &str) -> Self {
        TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `RouterSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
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

/// One of the platform's types the union `ImageBufferSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ImageBufferSource {
    AllowSharedBufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ReadableStream"))]
    ReadableStream(ReadableStream),
}

impl From<Vec<u8>> for ImageBufferSource {
    fn from(value: Vec<u8>) -> Self {
        ImageBufferSource::AllowSharedBufferSource(value)
    }
}

impl From<ReadableStream> for ImageBufferSource {
    fn from(value: ReadableStream) -> Self {
        ImageBufferSource::ReadableStream(value)
    }
}

/// One of the platform's types the union `TaskPriorityOrTaskSignal` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TaskPriorityOrTaskSignal {
    TaskPriority(TaskPriority),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TaskSignal"))]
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

/// One of the platform's types the union `StartInDirectory` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StartInDirectory {
    WellKnownDirectory(WellKnownDirectory),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FileSystemHandle"))]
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

/// One of the platform's types the union `AudioContextLatencyCategoryOrDouble` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum AudioContextLatencyCategoryOrDouble {
    AudioContextLatencyCategory(AudioContextLatencyCategory),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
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

/// One of the platform's types the union `AudioContextRenderSizeCategoryOrUnsignedLong` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum AudioContextRenderSizeCategoryOrUnsignedLong {
    AudioContextRenderSizeCategory(AudioContextRenderSizeCategory),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnsignedLong(u32),
}

impl From<AudioContextRenderSizeCategory> for AudioContextRenderSizeCategoryOrUnsignedLong {
    fn from(value: AudioContextRenderSizeCategory) -> Self {
        AudioContextRenderSizeCategoryOrUnsignedLong::AudioContextRenderSizeCategory(value)
    }
}

impl From<u32> for AudioContextRenderSizeCategoryOrUnsignedLong {
    fn from(value: u32) -> Self {
        AudioContextRenderSizeCategoryOrUnsignedLong::UnsignedLong(value)
    }
}

/// One of the platform's types the union `BooleanOrMediaTrackConstraints` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BooleanOrMediaTrackConstraints {
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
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
