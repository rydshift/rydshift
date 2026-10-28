// What `mathml-core` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MathMLElement`: [MDN](https://developer.mozilla.org/docs/Web/API/MathMLElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MathMLElement"))]
pub struct MathMlElement {
    pub(in crate::web::sys) parent: Element,
}

impl std::ops::Deref for MathMlElement {
    type Target = Element;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Element {
        &self.parent
    }
}

impl Clone for MathMlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MathMlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MathMlElement {}

impl Handle for MathMlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MathMlElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MathMLElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
