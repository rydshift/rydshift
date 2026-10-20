// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `BluetoothDescriptorUuid` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BluetoothDescriptorUuid {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnsignedLong(u32),
}

impl From<String> for BluetoothDescriptorUuid {
    fn from(value: String) -> Self {
        BluetoothDescriptorUuid::String(value)
    }
}

impl From<&str> for BluetoothDescriptorUuid {
    fn from(value: &str) -> Self {
        BluetoothDescriptorUuid::String(value.to_string())
    }
}

impl From<u32> for BluetoothDescriptorUuid {
    fn from(value: u32) -> Self {
        BluetoothDescriptorUuid::UnsignedLong(value)
    }
}

/// One of the platform's types the union `StringOrUnsignedLong` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrUnsignedLong {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnsignedLong(u32),
}

impl From<String> for StringOrUnsignedLong {
    fn from(value: String) -> Self {
        StringOrUnsignedLong::String(value)
    }
}

impl From<&str> for StringOrUnsignedLong {
    fn from(value: &str) -> Self {
        StringOrUnsignedLong::String(value.to_string())
    }
}

impl From<u32> for StringOrUnsignedLong {
    fn from(value: u32) -> Self {
        StringOrUnsignedLong::UnsignedLong(value)
    }
}

/// One of the platform's types the union `CssStyleValueOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum CssStyleValueOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSStyleValue"))]
    CssStyleValue(CssStyleValue),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum CssUnparsedSegment {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSVariableReferenceValue"))]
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

/// One of the platform's types the union `CssPerspectiveValue` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum CssPerspectiveValue {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSKeywordValue"))]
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

/// One of the platform's types the union `DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Document"))]
    Document(Document),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Blob"))]
    Blob(Blob),
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FormData"))]
    FormData(FormData),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "URLSearchParams"))]
    UrlSearchParams(UrlSearchParams),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<Document> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: Document) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::Document(value)
    }
}

impl From<Blob> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: Blob) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::Blob(value)
    }
}

impl From<Vec<u8>> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: Vec<u8>) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::BufferSource(value)
    }
}

impl From<FormData> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: FormData) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::FormData(value)
    }
}

impl From<UrlSearchParams> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: UrlSearchParams) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::UrlSearchParams(value)
    }
}

impl From<String> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: String) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::String(value)
    }
}

impl From<&str> for DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    fn from(value: &str) -> Self {
        DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString::String(value.to_string())
    }
}
