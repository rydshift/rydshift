// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `HeadersInit` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HeadersInit {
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
    ReadableStream(ReadableStream),
    Blob(Blob),
    BufferSource(Vec<u8>),
    FormData(FormData),
    UrlSearchParams(UrlSearchParams),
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

/// One of the platform's types the union `FileSystemWriteChunkType` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum FileSystemWriteChunkType {
    BufferSource(Vec<u8>),
    Blob(Blob),
    String(String),
    WriteParams(Box<WriteParams>),
}

impl From<Vec<u8>> for FileSystemWriteChunkType {
    fn from(value: Vec<u8>) -> Self {
        FileSystemWriteChunkType::BufferSource(value)
    }
}

impl From<Blob> for FileSystemWriteChunkType {
    fn from(value: Blob) -> Self {
        FileSystemWriteChunkType::Blob(value)
    }
}

impl From<String> for FileSystemWriteChunkType {
    fn from(value: String) -> Self {
        FileSystemWriteChunkType::String(value)
    }
}

impl From<&str> for FileSystemWriteChunkType {
    fn from(value: &str) -> Self {
        FileSystemWriteChunkType::String(value.to_string())
    }
}

impl From<WriteParams> for FileSystemWriteChunkType {
    fn from(value: WriteParams) -> Self {
        FileSystemWriteChunkType::WriteParams(Box::new(value))
    }
}

/// One of the platform's types the union `StringOrUnrestrictedDoubleSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrUnrestrictedDoubleSequence {
    String(String),
    UnrestrictedDoubleSequence(Vec<f64>),
}

impl From<String> for StringOrUnrestrictedDoubleSequence {
    fn from(value: String) -> Self {
        StringOrUnrestrictedDoubleSequence::String(value)
    }
}

impl From<&str> for StringOrUnrestrictedDoubleSequence {
    fn from(value: &str) -> Self {
        StringOrUnrestrictedDoubleSequence::String(value.to_string())
    }
}

impl From<Vec<f64>> for StringOrUnrestrictedDoubleSequence {
    fn from(value: Vec<f64>) -> Self {
        StringOrUnrestrictedDoubleSequence::UnrestrictedDoubleSequence(value)
    }
}

/// One of the platform's types the union `StringOrPerformanceMeasureOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrPerformanceMeasureOptions {
    String(String),
    PerformanceMeasureOptions(Box<PerformanceMeasureOptions>),
}

impl From<String> for StringOrPerformanceMeasureOptions {
    fn from(value: String) -> Self {
        StringOrPerformanceMeasureOptions::String(value)
    }
}

impl From<&str> for StringOrPerformanceMeasureOptions {
    fn from(value: &str) -> Self {
        StringOrPerformanceMeasureOptions::String(value.to_string())
    }
}

impl From<PerformanceMeasureOptions> for StringOrPerformanceMeasureOptions {
    fn from(value: PerformanceMeasureOptions) -> Self {
        StringOrPerformanceMeasureOptions::PerformanceMeasureOptions(Box::new(value))
    }
}

/// One of the platform's types the union `HtmlCollectionOrElement` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlCollectionOrElement {
    HtmlCollection(HtmlCollection),
    Element(Element),
}

impl From<HtmlCollection> for HtmlCollectionOrElement {
    fn from(value: HtmlCollection) -> Self {
        HtmlCollectionOrElement::HtmlCollection(value)
    }
}

impl From<Element> for HtmlCollectionOrElement {
    fn from(value: Element) -> Self {
        HtmlCollectionOrElement::Element(value)
    }
}

/// One of the platform's types the union `RadioNodeListOrElement` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RadioNodeListOrElement {
    RadioNodeList(RadioNodeList),
    Element(Element),
}

impl From<RadioNodeList> for RadioNodeListOrElement {
    fn from(value: RadioNodeList) -> Self {
        RadioNodeListOrElement::RadioNodeList(value)
    }
}

impl From<Element> for RadioNodeListOrElement {
    fn from(value: Element) -> Self {
        RadioNodeListOrElement::Element(value)
    }
}
