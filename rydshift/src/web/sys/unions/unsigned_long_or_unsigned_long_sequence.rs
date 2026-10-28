// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `UnsignedLongOrUnsignedLongSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnsignedLongOrUnsignedLongSequence {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnsignedLong(u32),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    UnsignedLongSequence(Vec<u32>),
}

impl From<u32> for UnsignedLongOrUnsignedLongSequence {
    fn from(value: u32) -> Self {
        UnsignedLongOrUnsignedLongSequence::UnsignedLong(value)
    }
}

impl From<Vec<u32>> for UnsignedLongOrUnsignedLongSequence {
    fn from(value: Vec<u32>) -> Self {
        UnsignedLongOrUnsignedLongSequence::UnsignedLongSequence(value)
    }
}

/// One of the platform's types the union `ElementOrCssPseudoElement` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ElementOrCssPseudoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Element"))]
    Element(Element),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSPseudoElement"))]
    CssPseudoElement(CssPseudoElement),
}

impl From<Element> for ElementOrCssPseudoElement {
    fn from(value: Element) -> Self {
        ElementOrCssPseudoElement::Element(value)
    }
}

impl From<CssPseudoElement> for ElementOrCssPseudoElement {
    fn from(value: CssPseudoElement) -> Self {
        ElementOrCssPseudoElement::CssPseudoElement(value)
    }
}

/// One of the platform's types the union `CssStyleValueOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum CssStyleValueOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSStyleValue"))]
    CssStyleValue(CssStyleValue),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<CssStyleValue> for CssStyleValueOrString {
    fn from(value: CssStyleValue) -> Self {
        CssStyleValueOrString::CssStyleValue(value)
    }
}

impl From<String> for CssStyleValueOrString {
    fn from(value: String) -> Self {
        CssStyleValueOrString::String(value)
    }
}

impl From<&str> for CssStyleValueOrString {
    fn from(value: &str) -> Self {
        CssStyleValueOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `CssUnparsedSegment` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum CssUnparsedSegment {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "CSSVariableReferenceValue")
    )]
    CssVariableReferenceValue(CssVariableReferenceValue),
}

impl From<String> for CssUnparsedSegment {
    fn from(value: String) -> Self {
        CssUnparsedSegment::String(value)
    }
}

impl From<&str> for CssUnparsedSegment {
    fn from(value: &str) -> Self {
        CssUnparsedSegment::String(value.to_string())
    }
}

impl From<CssVariableReferenceValue> for CssUnparsedSegment {
    fn from(value: CssVariableReferenceValue) -> Self {
        CssUnparsedSegment::CssVariableReferenceValue(value)
    }
}

/// One of the platform's types the union `CssNumberish` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum CssNumberish {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    Double(f64),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
}

impl From<f64> for CssNumberish {
    fn from(value: f64) -> Self {
        CssNumberish::Double(value)
    }
}

impl From<CssNumericValue> for CssNumberish {
    fn from(value: CssNumericValue) -> Self {
        CssNumberish::CssNumericValue(value)
    }
}

/// One of the platform's types the union `CssPerspectiveValue` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum CssPerspectiveValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSKeywordValue"))]
    CssKeywordValue(CssKeywordValue),
}

impl From<CssNumericValue> for CssPerspectiveValue {
    fn from(value: CssNumericValue) -> Self {
        CssPerspectiveValue::CssNumericValue(value)
    }
}

impl From<String> for CssPerspectiveValue {
    fn from(value: String) -> Self {
        CssPerspectiveValue::String(value)
    }
}

impl From<&str> for CssPerspectiveValue {
    fn from(value: &str) -> Self {
        CssPerspectiveValue::String(value.to_string())
    }
}

impl From<CssKeywordValue> for CssPerspectiveValue {
    fn from(value: CssKeywordValue) -> Self {
        CssPerspectiveValue::CssKeywordValue(value)
    }
}

/// One of the platform's types the union `ElementOrProcessingInstruction` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ElementOrProcessingInstruction {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Element"))]
    Element(Element),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ProcessingInstruction"))]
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

/// One of the platform's types the union `AddEventListenerOptionsOrBoolean` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum AddEventListenerOptionsOrBoolean {
    AddEventListenerOptions(Box<AddEventListenerOptions>),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "boolean"))]
    Boolean(bool),
}

impl From<AddEventListenerOptions> for AddEventListenerOptionsOrBoolean {
    fn from(value: AddEventListenerOptions) -> Self {
        AddEventListenerOptionsOrBoolean::AddEventListenerOptions(Box::new(value))
    }
}

impl From<bool> for AddEventListenerOptionsOrBoolean {
    fn from(value: bool) -> Self {
        AddEventListenerOptionsOrBoolean::Boolean(value)
    }
}
