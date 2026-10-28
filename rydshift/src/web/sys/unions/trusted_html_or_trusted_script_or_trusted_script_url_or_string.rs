// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrustedHTML"))]
    TrustedHtml(TrustedHtml),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrustedScript"))]
    TrustedScript(TrustedScript),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrustedScriptURL"))]
    TrustedScriptUrl(TrustedScriptUrl),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<TrustedHtml> for TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    fn from(value: TrustedHtml) -> Self {
        TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString::TrustedHtml(value)
    }
}

impl From<TrustedScript> for TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    fn from(value: TrustedScript) -> Self {
        TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString::TrustedScript(value)
    }
}

impl From<TrustedScriptUrl> for TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    fn from(value: TrustedScriptUrl) -> Self {
        TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString::TrustedScriptUrl(value)
    }
}

impl From<String> for TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    fn from(value: String) -> Self {
        TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString::String(value)
    }
}

impl From<&str> for TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    fn from(value: &str) -> Self {
        TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `BooleanOrScrollIntoViewOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BooleanOrScrollIntoViewOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "boolean"))]
    Boolean(bool),
    ScrollIntoViewOptions(Box<ScrollIntoViewOptions>),
}

impl From<bool> for BooleanOrScrollIntoViewOptions {
    fn from(value: bool) -> Self {
        BooleanOrScrollIntoViewOptions::Boolean(value)
    }
}

impl From<ScrollIntoViewOptions> for BooleanOrScrollIntoViewOptions {
    fn from(value: ScrollIntoViewOptions) -> Self {
        BooleanOrScrollIntoViewOptions::ScrollIntoViewOptions(Box::new(value))
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrKeyframeAnimationOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrKeyframeAnimationOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnrestrictedDouble(f64),
    KeyframeAnimationOptions(Box<KeyframeAnimationOptions>),
}

impl From<f64> for UnrestrictedDoubleOrKeyframeAnimationOptions {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrKeyframeAnimationOptions::UnrestrictedDouble(value)
    }
}

impl From<KeyframeAnimationOptions> for UnrestrictedDoubleOrKeyframeAnimationOptions {
    fn from(value: KeyframeAnimationOptions) -> Self {
        UnrestrictedDoubleOrKeyframeAnimationOptions::KeyframeAnimationOptions(Box::new(value))
    }
}

/// One of the platform's types the union `ReportEventType` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ReportEventType {
    FenceEvent(Box<FenceEvent>),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<FenceEvent> for ReportEventType {
    fn from(value: FenceEvent) -> Self {
        ReportEventType::FenceEvent(Box::new(value))
    }
}

impl From<String> for ReportEventType {
    fn from(value: String) -> Self {
        ReportEventType::String(value)
    }
}

impl From<&str> for ReportEventType {
    fn from(value: &str) -> Self {
        ReportEventType::String(value.to_string())
    }
}

/// One of the platform's types the union `HeadersInit` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HeadersInit {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    StringSequenceSequence(Vec<Vec<String>>),
    StringRecord(Vec<(String, String)>),
}

impl From<Vec<Vec<String>>> for HeadersInit {
    fn from(value: Vec<Vec<String>>) -> Self {
        HeadersInit::StringSequenceSequence(value)
    }
}

impl From<Vec<(String, String)>> for HeadersInit {
    fn from(value: Vec<(String, String)>) -> Self {
        HeadersInit::StringRecord(value)
    }
}

/// One of the platform's types the union `BodyInit` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BodyInit {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ReadableStream"))]
    ReadableStream(ReadableStream),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Blob"))]
    Blob(Blob),
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FormData"))]
    FormData(FormData),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "URLSearchParams"))]
    UrlSearchParams(UrlSearchParams),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<ReadableStream> for BodyInit {
    fn from(value: ReadableStream) -> Self {
        BodyInit::ReadableStream(value)
    }
}

impl From<Blob> for BodyInit {
    fn from(value: Blob) -> Self {
        BodyInit::Blob(value)
    }
}

impl From<Vec<u8>> for BodyInit {
    fn from(value: Vec<u8>) -> Self {
        BodyInit::BufferSource(value)
    }
}

impl From<FormData> for BodyInit {
    fn from(value: FormData) -> Self {
        BodyInit::FormData(value)
    }
}

impl From<UrlSearchParams> for BodyInit {
    fn from(value: UrlSearchParams) -> Self {
        BodyInit::UrlSearchParams(value)
    }
}

impl From<String> for BodyInit {
    fn from(value: String) -> Self {
        BodyInit::String(value)
    }
}

impl From<&str> for BodyInit {
    fn from(value: &str) -> Self {
        BodyInit::String(value.to_string())
    }
}
