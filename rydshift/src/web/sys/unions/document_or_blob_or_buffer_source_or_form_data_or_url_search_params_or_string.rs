// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Document"))]
    Document(Document),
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

/// One of the platform's types the union `FormDataEntryValue` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum FormDataEntryValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "File"))]
    File(File),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<File> for FormDataEntryValue {
    fn from(value: File) -> Self {
        FormDataEntryValue::File(value)
    }
}

impl From<String> for FormDataEntryValue {
    fn from(value: String) -> Self {
        FormDataEntryValue::String(value)
    }
}

impl From<&str> for FormDataEntryValue {
    fn from(value: &str) -> Self {
        FormDataEntryValue::String(value.to_string())
    }
}

/// One of the platform's types the union `BooleanOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BooleanOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "boolean"))]
    Boolean(bool),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnrestrictedDouble(f64),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLFormElement"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaList"))]
    MediaList(MediaList),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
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
