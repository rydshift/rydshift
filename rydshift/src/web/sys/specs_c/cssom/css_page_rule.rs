// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSPageRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPageRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSPageRule"))]
pub struct CssPageRule {
    pub(in crate::web::sys) parent: CssGroupingRule,
}

impl std::ops::Deref for CssPageRule {
    type Target = CssGroupingRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssGroupingRule {
        &self.parent
    }
}

impl Clone for CssPageRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPageRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPageRule {}

impl Handle for CssPageRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPageRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSPageRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssPageRule {
    /// `CSSPageRule.selectorText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectorText"))]
    pub fn selector_text(&self) -> String {
        match self.absent {}
    }

    /// `CSSPageRule.selectorText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selectorText"))]
    pub fn set_selector_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPageRule.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}

/// `CSSMarginRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMarginRule).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMarginRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMarginRule"))]
pub struct CssMarginRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssMarginRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssMarginRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMarginRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMarginRule {}

impl Handle for CssMarginRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMarginRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMarginRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMarginRule {
    /// `CSSMarginRule.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMarginRule.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `CSSMarginRule.style`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMarginRule.style`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}

/// `CSSNamespaceRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSNamespaceRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSNamespaceRule"))]
pub struct CssNamespaceRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssNamespaceRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssNamespaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssNamespaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssNamespaceRule {}

impl Handle for CssNamespaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssNamespaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNamespaceRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssNamespaceRule {
    /// `CSSNamespaceRule.namespaceURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "namespaceURI"))]
    pub fn namespace_uri(&self) -> String {
        match self.absent {}
    }

    /// `CSSNamespaceRule.prefix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "prefix"))]
    pub fn prefix(&self) -> String {
        match self.absent {}
    }
}
