// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `NodeOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum NodeOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Node"))]
    Node(Node),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TrustedHtmlOrTrustedScriptOrTrustedScriptUrlOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedHTML"))]
    TrustedHtml(TrustedHtml),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedScript"))]
    TrustedScript(TrustedScript),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedScriptURL"))]
    TrustedScriptUrl(TrustedScriptUrl),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BooleanOrScrollIntoViewOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrKeyframeAnimationOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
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

/// One of the platform's types the union `ElementOrCssPseudoElement` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ElementOrCssPseudoElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Element"))]
    Element(Element),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSPseudoElement"))]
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

/// One of the platform's types the union `StringOrUnrestrictedDoubleSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrUnrestrictedDoubleSequence {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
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

/// One of the platform's types the union `TrustedScriptUrlOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum TrustedScriptUrlOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedScriptURL"))]
    TrustedScriptUrl(TrustedScriptUrl),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<TrustedScriptUrl> for TrustedScriptUrlOrString {
    fn from(value: TrustedScriptUrl) -> Self {
        TrustedScriptUrlOrString::TrustedScriptUrl(value)
    }
}

impl From<String> for TrustedScriptUrlOrString {
    fn from(value: String) -> Self {
        TrustedScriptUrlOrString::String(value)
    }
}

impl From<&str> for TrustedScriptUrlOrString {
    fn from(value: &str) -> Self {
        TrustedScriptUrlOrString::String(value.to_string())
    }
}
