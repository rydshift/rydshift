// What `mathml-core` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MathMLElement`: [MDN](https://developer.mozilla.org/docs/Web/API/MathMLElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MathMLElement"))]
pub struct MathMlElement {
    pub(in crate::sys) parent: Element,
}

impl std::ops::Deref for MathMlElement {
    type Target = Element;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Element {
        &self.parent
    }
}

impl Clone for MathMlElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MathMlElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MathMlElement {}

impl Handle for MathMlElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MathMlElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MathMLElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
