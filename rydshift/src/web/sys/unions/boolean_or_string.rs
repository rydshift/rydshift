// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `BooleanOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BooleanOrString {
    Boolean(bool),
    String(String),
}

impl From<bool> for BooleanOrString {
    fn from(value: bool) -> Self {
        BooleanOrString::Boolean(value)
    }
}

impl From<String> for BooleanOrString {
    fn from(value: String) -> Self {
        BooleanOrString::String(value)
    }
}

impl From<&str> for BooleanOrString {
    fn from(value: &str) -> Self {
        BooleanOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrCssNumericValueOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrCssNumericValueOrString {
    UnrestrictedDouble(f64),
    CssNumericValue(CssNumericValue),
    String(String),
}

impl From<f64> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::UnrestrictedDouble(value)
    }
}

impl From<CssNumericValue> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: CssNumericValue) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::CssNumericValue(value)
    }
}

impl From<String> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: String) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::String(value)
    }
}

impl From<&str> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: &str) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `PasswordCredentialInit` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum PasswordCredentialInit {
    PasswordCredentialData(Box<PasswordCredentialData>),
    HtmlFormElement(HtmlFormElement),
}

impl From<PasswordCredentialData> for PasswordCredentialInit {
    fn from(value: PasswordCredentialData) -> Self {
        PasswordCredentialInit::PasswordCredentialData(Box::new(value))
    }
}

impl From<HtmlFormElement> for PasswordCredentialInit {
    fn from(value: HtmlFormElement) -> Self {
        PasswordCredentialInit::HtmlFormElement(value)
    }
}

/// One of the platform's types the union `MediaListOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum MediaListOrString {
    MediaList(MediaList),
    String(String),
}

impl From<MediaList> for MediaListOrString {
    fn from(value: MediaList) -> Self {
        MediaListOrString::MediaList(value)
    }
}

impl From<String> for MediaListOrString {
    fn from(value: String) -> Self {
        MediaListOrString::String(value)
    }
}

impl From<&str> for MediaListOrString {
    fn from(value: &str) -> Self {
        MediaListOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `SanitizerOrSanitizerConfigOrSanitizerPresets` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum SanitizerOrSanitizerConfigOrSanitizerPresets {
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
    CssNumericValue(CssNumericValue),
    CssKeywordValue(CssKeywordValue),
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
    String(String),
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
