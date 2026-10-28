// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `FileSystemWriteChunkType` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum FileSystemWriteChunkType {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLCollection"))]
    HtmlCollection(HtmlCollection),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Element"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RadioNodeList"))]
    RadioNodeList(RadioNodeList),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Element"))]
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

/// One of the platform's types the union `HtmlOptionElementOrHtmlOptGroupElement` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlOptionElementOrHtmlOptGroupElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLOptionElement"))]
    HtmlOptionElement(HtmlOptionElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLOptGroupElement"))]
    HtmlOptGroupElement(HtmlOptGroupElement),
}

impl From<HtmlOptionElement> for HtmlOptionElementOrHtmlOptGroupElement {
    fn from(value: HtmlOptionElement) -> Self {
        HtmlOptionElementOrHtmlOptGroupElement::HtmlOptionElement(value)
    }
}

impl From<HtmlOptGroupElement> for HtmlOptionElementOrHtmlOptGroupElement {
    fn from(value: HtmlOptGroupElement) -> Self {
        HtmlOptionElementOrHtmlOptGroupElement::HtmlOptGroupElement(value)
    }
}

/// One of the platform's types the union `HtmlElementOrLong` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlElementOrLong {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLElement"))]
    HtmlElement(HtmlElement),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    Long(i32),
}

impl From<HtmlElement> for HtmlElementOrLong {
    fn from(value: HtmlElement) -> Self {
        HtmlElementOrLong::HtmlElement(value)
    }
}

impl From<i32> for HtmlElementOrLong {
    fn from(value: i32) -> Self {
        HtmlElementOrLong::Long(value)
    }
}
