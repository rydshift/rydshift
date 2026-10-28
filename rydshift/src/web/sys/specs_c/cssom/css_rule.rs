// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSRule"))]
pub struct CssRule {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssRule {}

impl Handle for CssRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssRule {
    /// `CSSRule.cssText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cssText"))]
    pub fn css_text(&self) -> String {
        match self.absent {}
    }

    /// `CSSRule.cssText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "cssText"))]
    pub fn set_css_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSRule.parentRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "parentRule"))]
    pub fn parent_rule(&self) -> Option<CssRule> {
        match self.absent {}
    }

    /// `CSSRule.parentStyleSheet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "parentStyleSheet"))]
    pub fn parent_style_sheet(&self) -> Option<CssStyleSheet> {
        match self.absent {}
    }

    /// `CSSRule.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSRule.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> u16 {
        match self.absent {}
    }
}

impl CssRule {
    /// `CSSRule.STYLE_RULE`.
    pub const STYLE_RULE: u16 = 1;

    /// `CSSRule.CHARSET_RULE`.
    pub const CHARSET_RULE: u16 = 2;

    /// `CSSRule.IMPORT_RULE`.
    pub const IMPORT_RULE: u16 = 3;

    /// `CSSRule.MEDIA_RULE`.
    pub const MEDIA_RULE: u16 = 4;

    /// `CSSRule.FONT_FACE_RULE`.
    pub const FONT_FACE_RULE: u16 = 5;

    /// `CSSRule.PAGE_RULE`.
    pub const PAGE_RULE: u16 = 6;

    /// `CSSRule.MARGIN_RULE`.
    pub const MARGIN_RULE: u16 = 9;

    /// `CSSRule.NAMESPACE_RULE`.
    pub const NAMESPACE_RULE: u16 = 10;
}

/// `CSSStyleRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSStyleRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSStyleRule"))]
pub struct CssStyleRule {
    pub(in crate::web::sys) parent: CssGroupingRule,
}

impl std::ops::Deref for CssStyleRule {
    type Target = CssGroupingRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssGroupingRule {
        &self.parent
    }
}

impl Clone for CssStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssStyleRule {}

impl Handle for CssStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSStyleRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssStyleRule {
    /// `CSSStyleRule.selectorText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectorText"))]
    pub fn selector_text(&self) -> String {
        match self.absent {}
    }

    /// `CSSStyleRule.selectorText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selectorText"))]
    pub fn set_selector_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSStyleRule.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}
