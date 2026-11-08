// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `ViewTransitionUpdateCallbackOrStartViewTransitionOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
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
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TrustedHtmlOrString {
    TrustedHtml(TrustedHtml),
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
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlOrSvgScriptElement {
    HtmlScriptElement(HtmlScriptElement),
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

/// One of the platform's types the union `NodeOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum NodeOrString {
    Node(Node),
    String(String),
}

impl From<Node> for NodeOrString {
    fn from(value: Node) -> Self {
        NodeOrString::Node(value)
    }
}

impl From<String> for NodeOrString {
    fn from(value: String) -> Self {
        NodeOrString::String(value)
    }
}

impl From<&str> for NodeOrString {
    fn from(value: &str) -> Self {
        NodeOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    TrustedHtml(TrustedHtml),
    TrustedScript(TrustedScript),
    TrustedScriptUrl(TrustedScriptUrl),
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
