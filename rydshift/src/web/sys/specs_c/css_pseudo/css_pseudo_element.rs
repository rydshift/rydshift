// What `css-pseudo` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSPseudoElement`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPseudoElement).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSPseudoElement"))]
pub struct CssPseudoElement {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPseudoElement {}

impl Handle for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSPseudoElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssPseudoElement {
    /// `CSSPseudoElement.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `CSSPseudoElement.element`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.element`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "element"))]
    pub fn element(&self) -> Element {
        match self.absent {}
    }

    /// `CSSPseudoElement.parent`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.parent`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "parent"))]
    pub fn parent(&self) -> ElementOrCssPseudoElement {
        match self.absent {}
    }

    /// `CSSPseudoElement.pseudo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.pseudo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pseudo"))]
    pub fn pseudo(&self, type_: &str) -> Option<CssPseudoElement> {
        let _ = type_;
        match self.absent {}
    }
}

impl Element {
    /// `Element.pseudo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.pseudo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pseudo"))]
    pub fn pseudo(
        &self,
        feature: crate::web::sys::features::ElementPseudo,
        type_: &str,
    ) -> Option<CssPseudoElement> {
        let _ = (feature, type_);
        match self.absent {}
    }
}
