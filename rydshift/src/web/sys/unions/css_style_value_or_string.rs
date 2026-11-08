// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `CssStyleValueOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum CssStyleValueOrString {
    CssStyleValue(CssStyleValue),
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
    String(String),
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
    Double(f64),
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
    CssNumericValue(CssNumericValue),
    String(String),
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
    Element(Element),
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

/// One of the platform's types the union `EventListenerOptionsOrBoolean` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum EventListenerOptionsOrBoolean {
    EventListenerOptions(Box<EventListenerOptions>),
    Boolean(bool),
}

impl From<EventListenerOptions> for EventListenerOptionsOrBoolean {
    fn from(value: EventListenerOptions) -> Self {
        EventListenerOptionsOrBoolean::EventListenerOptions(Box::new(value))
    }
}

impl From<bool> for EventListenerOptionsOrBoolean {
    fn from(value: bool) -> Self {
        EventListenerOptionsOrBoolean::Boolean(value)
    }
}

/// One of the platform's types the union `StringOrElementCreationOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrElementCreationOptions {
    String(String),
    ElementCreationOptions(Box<ElementCreationOptions>),
}

impl From<String> for StringOrElementCreationOptions {
    fn from(value: String) -> Self {
        StringOrElementCreationOptions::String(value)
    }
}

impl From<&str> for StringOrElementCreationOptions {
    fn from(value: &str) -> Self {
        StringOrElementCreationOptions::String(value.to_string())
    }
}

impl From<ElementCreationOptions> for StringOrElementCreationOptions {
    fn from(value: ElementCreationOptions) -> Self {
        StringOrElementCreationOptions::ElementCreationOptions(Box::new(value))
    }
}

/// One of the platform's types the union `BooleanOrImportNodeOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BooleanOrImportNodeOptions {
    Boolean(bool),
    ImportNodeOptions(Box<ImportNodeOptions>),
}

impl From<bool> for BooleanOrImportNodeOptions {
    fn from(value: bool) -> Self {
        BooleanOrImportNodeOptions::Boolean(value)
    }
}

impl From<ImportNodeOptions> for BooleanOrImportNodeOptions {
    fn from(value: ImportNodeOptions) -> Self {
        BooleanOrImportNodeOptions::ImportNodeOptions(Box::new(value))
    }
}
