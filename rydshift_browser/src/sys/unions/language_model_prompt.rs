// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `LanguageModelPrompt` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum LanguageModelPrompt {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    LanguageModelMessageSequence(Vec<LanguageModelMessage>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<Vec<LanguageModelMessage>> for LanguageModelPrompt {
    fn from(value: Vec<LanguageModelMessage>) -> Self {
        LanguageModelPrompt::LanguageModelMessageSequence(value)
    }
}

impl From<String> for LanguageModelPrompt {
    fn from(value: String) -> Self {
        LanguageModelPrompt::String(value)
    }
}

impl From<&str> for LanguageModelPrompt {
    fn from(value: &str) -> Self {
        LanguageModelPrompt::String(value.to_string())
    }
}

/// One of the platform's types the union `AddEventListenerOptionsOrBoolean` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum AddEventListenerOptionsOrBoolean {
    AddEventListenerOptions(Box<AddEventListenerOptions>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum EventListenerOptionsOrBoolean {
    EventListenerOptions(Box<EventListenerOptions>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrElementCreationOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BooleanOrImportNodeOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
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

/// One of the platform's types the union `ViewTransitionUpdateCallbackOrStartViewTransitionOptions` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ViewTransitionUpdateCallbackOrStartViewTransitionOptions {
    ViewTransitionUpdateCallback(JsFunction),
    StartViewTransitionOptions(Box<StartViewTransitionOptions>),
}

impl From<JsFunction> for ViewTransitionUpdateCallbackOrStartViewTransitionOptions {
    fn from(value: JsFunction) -> Self {
        ViewTransitionUpdateCallbackOrStartViewTransitionOptions::ViewTransitionUpdateCallback(
            value,
        )
    }
}

impl From<StartViewTransitionOptions> for ViewTransitionUpdateCallbackOrStartViewTransitionOptions {
    fn from(value: StartViewTransitionOptions) -> Self {
        ViewTransitionUpdateCallbackOrStartViewTransitionOptions::StartViewTransitionOptions(
            Box::new(value),
        )
    }
}

/// One of the platform's types the union `TrustedHtmlOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TrustedHtmlOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedHTML"))]
    TrustedHtml(TrustedHtml),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<TrustedHtml> for TrustedHtmlOrString {
    fn from(value: TrustedHtml) -> Self {
        TrustedHtmlOrString::TrustedHtml(value)
    }
}

impl From<String> for TrustedHtmlOrString {
    fn from(value: String) -> Self {
        TrustedHtmlOrString::String(value)
    }
}

impl From<&str> for TrustedHtmlOrString {
    fn from(value: &str) -> Self {
        TrustedHtmlOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `HtmlOrSvgScriptElement` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum HtmlOrSvgScriptElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLScriptElement"))]
    HtmlScriptElement(HtmlScriptElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGScriptElement"))]
    SvgScriptElement(SvgScriptElement),
}

impl From<HtmlScriptElement> for HtmlOrSvgScriptElement {
    fn from(value: HtmlScriptElement) -> Self {
        HtmlOrSvgScriptElement::HtmlScriptElement(value)
    }
}

impl From<SvgScriptElement> for HtmlOrSvgScriptElement {
    fn from(value: SvgScriptElement) -> Self {
        HtmlOrSvgScriptElement::SvgScriptElement(value)
    }
}
