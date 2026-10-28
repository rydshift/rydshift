// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSImportRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSImportRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSImportRule"))]
pub struct CssImportRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssImportRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssImportRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssImportRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssImportRule {}

impl Handle for CssImportRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssImportRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSImportRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssImportRule {
    /// `CSSImportRule.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> String {
        match self.absent {}
    }

    /// `CSSImportRule.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "media"))]
    pub fn media(&self) -> MediaList {
        match self.absent {}
    }

    /// `CSSImportRule.styleSheet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "styleSheet"))]
    pub fn style_sheet(&self) -> Option<CssStyleSheet> {
        match self.absent {}
    }

    /// `CSSImportRule.layerName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "layerName"))]
    pub fn layer_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `CSSImportRule.supportsText`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSImportRule.supportsText`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "supportsText"))]
    pub fn supports_text(
        &self,
        feature: crate::web::sys::features::CssImportRuleSupportsText,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }
}

/// `CSSGroupingRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSGroupingRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSGroupingRule"))]
pub struct CssGroupingRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssGroupingRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssGroupingRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssGroupingRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssGroupingRule {}

impl Handle for CssGroupingRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssGroupingRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSGroupingRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssGroupingRule {
    /// `CSSGroupingRule.cssRules`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cssRules"))]
    pub fn css_rules(&self) -> CssRuleList {
        match self.absent {}
    }

    /// `CSSGroupingRule.insertRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRule", throws))]
    pub fn insert_rule(&self, rule: &str) -> Result<u32, JsError> {
        let _ = rule;
        match self.absent {}
    }

    /// `CSSGroupingRule.insertRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRule", throws))]
    pub fn insert_rule_with_index(&self, rule: &str, index: u32) -> Result<u32, JsError> {
        let _ = (rule, index);
        match self.absent {}
    }

    /// `CSSGroupingRule.deleteRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteRule", throws))]
    pub fn delete_rule(&self, index: u32) -> Result<(), JsError> {
        let _ = index;
        match self.absent {}
    }
}
