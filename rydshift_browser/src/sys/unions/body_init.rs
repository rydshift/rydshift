// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `BodyInit` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BodyInit {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ReadableStream"))]
    ReadableStream(ReadableStream),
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

/// One of the platform's types the union `HtmlCollectionOrElement` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum HtmlCollectionOrElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLCollection"))]
    HtmlCollection(HtmlCollection),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Element"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum RadioNodeListOrElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RadioNodeList"))]
    RadioNodeList(RadioNodeList),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Element"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum HtmlOptionElementOrHtmlOptGroupElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLOptionElement"))]
    HtmlOptionElement(HtmlOptionElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLOptGroupElement"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum HtmlElementOrLong {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLElement"))]
    HtmlElement(HtmlElement),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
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

/// One of the platform's types the union `BooleanOrUnrestrictedDoubleOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BooleanOrUnrestrictedDoubleOrString {
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
    Boolean(bool),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnrestrictedDouble(f64),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<bool> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: bool) -> Self {
        BooleanOrUnrestrictedDoubleOrString::Boolean(value)
    }
}

impl From<f64> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: f64) -> Self {
        BooleanOrUnrestrictedDoubleOrString::UnrestrictedDouble(value)
    }
}

impl From<String> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: String) -> Self {
        BooleanOrUnrestrictedDoubleOrString::String(value)
    }
}

impl From<&str> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: &str) -> Self {
        BooleanOrUnrestrictedDoubleOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `TogglePopoverOptionsOrBoolean` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TogglePopoverOptionsOrBoolean {
    TogglePopoverOptions(Box<TogglePopoverOptions>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
    Boolean(bool),
}

impl From<TogglePopoverOptions> for TogglePopoverOptionsOrBoolean {
    fn from(value: TogglePopoverOptions) -> Self {
        TogglePopoverOptionsOrBoolean::TogglePopoverOptions(Box::new(value))
    }
}

impl From<bool> for TogglePopoverOptionsOrBoolean {
    fn from(value: bool) -> Self {
        TogglePopoverOptionsOrBoolean::Boolean(value)
    }
}
