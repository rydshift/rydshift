// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `StringOrDomHighResTimeStamp` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrDomHighResTimeStamp {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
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

/// One of the platform's types the union `MediaListOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum MediaListOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaList"))]
    MediaList(MediaList),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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

/// One of the platform's types the union `BufferSourceOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BufferSourceOrString {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum PushMessageDataInit {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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

/// One of the platform's types the union `PasswordCredentialInit` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum PasswordCredentialInit {
    PasswordCredentialData(Box<PasswordCredentialData>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLFormElement"))]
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

/// One of the platform's types the union `StringOrLanguageModelMessageContentSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrLanguageModelMessageContentSequence {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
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

/// One of the platform's types the union `SanitizerOrSanitizerConfigOrSanitizerPresets` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum SanitizerOrSanitizerConfigOrSanitizerPresets {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Sanitizer"))]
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
