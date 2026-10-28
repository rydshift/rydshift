// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `SanitizerOrSanitizerConfigOrSanitizerPresets` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum SanitizerOrSanitizerConfigOrSanitizerPresets {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Sanitizer"))]
    Sanitizer(Sanitizer),
    SanitizerConfig(Box<SanitizerConfig>),
    SanitizerPresets(SanitizerPresets),
}

impl From<Sanitizer> for SanitizerOrSanitizerConfigOrSanitizerPresets {
    fn from(value: Sanitizer) -> Self {
        SanitizerOrSanitizerConfigOrSanitizerPresets::Sanitizer(value)
    }
}

impl From<SanitizerConfig> for SanitizerOrSanitizerConfigOrSanitizerPresets {
    fn from(value: SanitizerConfig) -> Self {
        SanitizerOrSanitizerConfigOrSanitizerPresets::SanitizerConfig(Box::new(value))
    }
}

impl From<SanitizerPresets> for SanitizerOrSanitizerConfigOrSanitizerPresets {
    fn from(value: SanitizerPresets) -> Self {
        SanitizerOrSanitizerConfigOrSanitizerPresets::SanitizerPresets(value)
    }
}

/// One of the platform's types the union `TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString {
    TimelineRangeOffset(Box<TimelineRangeOffset>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSKeywordValue"))]
    CssKeywordValue(CssKeywordValue),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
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

/// One of the platform's types the union `StringOrDomHighResTimeStamp` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrDomHighResTimeStamp {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    DomHighResTimeStamp(f64),
}

impl From<String> for StringOrDomHighResTimeStamp {
    fn from(value: String) -> Self {
        StringOrDomHighResTimeStamp::String(value)
    }
}

impl From<&str> for StringOrDomHighResTimeStamp {
    fn from(value: &str) -> Self {
        StringOrDomHighResTimeStamp::String(value.to_string())
    }
}

impl From<f64> for StringOrDomHighResTimeStamp {
    fn from(value: f64) -> Self {
        StringOrDomHighResTimeStamp::DomHighResTimeStamp(value)
    }
}

/// One of the platform's types the union `StartInDirectory` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StartInDirectory {
    WellKnownDirectory(WellKnownDirectory),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FileSystemHandle"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    Double(f64),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "boolean"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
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
