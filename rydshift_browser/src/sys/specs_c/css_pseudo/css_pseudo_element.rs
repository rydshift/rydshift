// What `css-pseudo` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSPseudoElement`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPseudoElement).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement`).
#[cfg_attr(rydshift, rydshift::host(interface = "CSSPseudoElement"))]
pub struct CssPseudoElement {
    pub(in crate::sys) absent: Absent,
}

impl Clone for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPseudoElement {}

impl Handle for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPseudoElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSPseudoElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssPseudoElement {
    /// `CSSPseudoElement.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `CSSPseudoElement.element`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.element`).
    #[cfg_attr(rydshift, rydshift::host(getter = "element"))]
    pub fn element(&self) -> Element {
        match self.absent {}
    }

    /// `CSSPseudoElement.parent`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.parent`).
    #[cfg_attr(rydshift, rydshift::host(getter = "parent"))]
    pub fn parent(&self) -> ElementOrCssPseudoElement {
        match self.absent {}
    }

    /// `CSSPseudoElement.pseudo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSPseudoElement.pseudo`).
    #[cfg_attr(rydshift, rydshift::host(method = "pseudo"))]
    pub fn pseudo(&self, type_: &str) -> Option<CssPseudoElement> {
        let _ = type_;
        match self.absent {}
    }
}

impl Element {
    /// `Element.pseudo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Element.pseudo`).
    #[cfg_attr(rydshift, rydshift::host(method = "pseudo"))]
    pub fn pseudo(
        &self,
        feature: crate::features::ElementPseudo,
        type_: &str,
    ) -> Option<CssPseudoElement> {
        let _ = (feature, type_);
        match self.absent {}
    }
}
