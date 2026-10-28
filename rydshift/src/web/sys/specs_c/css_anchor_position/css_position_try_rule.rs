// What `css-anchor-position` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSPositionTryRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPositionTryRule).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSPositionTryRule"))]
pub struct CssPositionTryRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssPositionTryRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssPositionTryRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPositionTryRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPositionTryRule {}

impl Handle for CssPositionTryRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPositionTryRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSPositionTryRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssPositionTryRule {
    /// `CSSPositionTryRule.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryRule.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryRule.style`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryRule.style`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssPositionTryDescriptors {
        match self.absent {}
    }
}

/// `CSSPositionTryDescriptors`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPositionTryDescriptors).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSPositionTryDescriptors"))]
pub struct CssPositionTryDescriptors {
    pub(in crate::web::sys) parent: CssStyleDeclaration,
}

impl std::ops::Deref for CssPositionTryDescriptors {
    type Target = CssStyleDeclaration;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleDeclaration {
        &self.parent
    }
}

impl Clone for CssPositionTryDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPositionTryDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPositionTryDescriptors {}

impl Handle for CssPositionTryDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPositionTryDescriptors {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "CSSPositionTryDescriptors")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
