// What `css-nesting` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSNestedDeclarations`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSNestedDeclarations).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSNestedDeclarations`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSNestedDeclarations"))]
pub struct CssNestedDeclarations {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssNestedDeclarations {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssNestedDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssNestedDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssNestedDeclarations {}

impl Handle for CssNestedDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssNestedDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNestedDeclarations"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssNestedDeclarations {
    /// `CSSNestedDeclarations.style`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSNestedDeclarations.style`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}
