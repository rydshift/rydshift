// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `HtmlCanvasElementOrOffscreenCanvas` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum HtmlCanvasElementOrOffscreenCanvas {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
}

impl From<HtmlCanvasElement> for HtmlCanvasElementOrOffscreenCanvas {
    fn from(value: HtmlCanvasElement) -> Self {
        HtmlCanvasElementOrOffscreenCanvas::HtmlCanvasElement(value)
    }
}

impl From<OffscreenCanvas> for HtmlCanvasElementOrOffscreenCanvas {
    fn from(value: OffscreenCanvas) -> Self {
        HtmlCanvasElementOrOffscreenCanvas::OffscreenCanvas(value)
    }
}

/// One of the platform's types the union `ReadableStreamReader` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ReadableStreamReader {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ReadableStreamDefaultReader"))]
    ReadableStreamDefaultReader(ReadableStreamDefaultReader),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ReadableStreamBYOBReader"))]
    ReadableStreamByobReader(ReadableStreamByobReader),
}

impl From<ReadableStreamDefaultReader> for ReadableStreamReader {
    fn from(value: ReadableStreamDefaultReader) -> Self {
        ReadableStreamReader::ReadableStreamDefaultReader(value)
    }
}

impl From<ReadableStreamByobReader> for ReadableStreamReader {
    fn from(value: ReadableStreamByobReader) -> Self {
        ReadableStreamReader::ReadableStreamByobReader(value)
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrKeyframeEffectOptions` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrKeyframeEffectOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnrestrictedDouble(f64),
    KeyframeEffectOptions(Box<KeyframeEffectOptions>),
}

impl From<f64> for UnrestrictedDoubleOrKeyframeEffectOptions {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrKeyframeEffectOptions::UnrestrictedDouble(value)
    }
}

impl From<KeyframeEffectOptions> for UnrestrictedDoubleOrKeyframeEffectOptions {
    fn from(value: KeyframeEffectOptions) -> Self {
        UnrestrictedDoubleOrKeyframeEffectOptions::KeyframeEffectOptions(Box::new(value))
    }
}

/// One of the platform's types the union `ElementOrDocument` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ElementOrDocument {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Element"))]
    Element(Element),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Document"))]
    Document(Document),
}

impl From<Element> for ElementOrDocument {
    fn from(value: Element) -> Self {
        ElementOrDocument::Element(value)
    }
}

impl From<Document> for ElementOrDocument {
    fn from(value: Document) -> Self {
        ElementOrDocument::Document(value)
    }
}

/// One of the platform's types the union `StringOrPerformanceMeasureOptions` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrPerformanceMeasureOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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

/// One of the platform's types the union `BufferSourceOrBlobOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BufferSourceOrBlobOrString {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<Vec<u8>> for BufferSourceOrBlobOrString {
    fn from(value: Vec<u8>) -> Self {
        BufferSourceOrBlobOrString::BufferSource(value)
    }
}

impl From<Blob> for BufferSourceOrBlobOrString {
    fn from(value: Blob) -> Self {
        BufferSourceOrBlobOrString::Blob(value)
    }
}

impl From<String> for BufferSourceOrBlobOrString {
    fn from(value: String) -> Self {
        BufferSourceOrBlobOrString::String(value)
    }
}

impl From<&str> for BufferSourceOrBlobOrString {
    fn from(value: &str) -> Self {
        BufferSourceOrBlobOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `ElementOrProcessingInstruction` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ElementOrProcessingInstruction {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Element"))]
    Element(Element),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ProcessingInstruction"))]
    ProcessingInstruction(ProcessingInstruction),
}

impl From<Element> for ElementOrProcessingInstruction {
    fn from(value: Element) -> Self {
        ElementOrProcessingInstruction::Element(value)
    }
}

impl From<ProcessingInstruction> for ElementOrProcessingInstruction {
    fn from(value: ProcessingInstruction) -> Self {
        ElementOrProcessingInstruction::ProcessingInstruction(value)
    }
}

/// One of the platform's types the union `StringOrBufferSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrBufferSource {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    BufferSource(Vec<u8>),
}

impl From<String> for StringOrBufferSource {
    fn from(value: String) -> Self {
        StringOrBufferSource::String(value)
    }
}

impl From<&str> for StringOrBufferSource {
    fn from(value: &str) -> Self {
        StringOrBufferSource::String(value.to_string())
    }
}

impl From<Vec<u8>> for StringOrBufferSource {
    fn from(value: Vec<u8>) -> Self {
        StringOrBufferSource::BufferSource(value)
    }
}
