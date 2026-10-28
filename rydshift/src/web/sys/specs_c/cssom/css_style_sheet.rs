// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSStyleSheet`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSStyleSheet).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSStyleSheet"))]
pub struct CssStyleSheet {
    pub(in crate::web::sys) parent: StyleSheet,
}

impl std::ops::Deref for CssStyleSheet {
    type Target = StyleSheet;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &StyleSheet {
        &self.parent
    }
}

impl Clone for CssStyleSheet {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssStyleSheet {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssStyleSheet {}

impl Handle for CssStyleSheet {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssStyleSheet {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSStyleSheet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssStyleSheet {
    /// `new CSSStyleSheet(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSStyleSheet", throws))]
    pub fn new(scope: &Window) -> Result<CssStyleSheet, JsError> {
        match scope.absent {}
    }

    /// `new CSSStyleSheet(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSStyleSheet", throws))]
    pub fn new_with_options(
        scope: &Window,
        options: &CssStyleSheetInit,
    ) -> Result<CssStyleSheet, JsError> {
        let _ = options;
        match scope.absent {}
    }

    /// `CSSStyleSheet.ownerRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ownerRule"))]
    pub fn owner_rule(&self) -> Option<CssRule> {
        match self.absent {}
    }

    /// `CSSStyleSheet.cssRules`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cssRules", throws))]
    pub fn css_rules(&self) -> Result<CssRuleList, SecurityError> {
        match self.absent {}
    }

    /// `CSSStyleSheet.insertRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRule", throws))]
    pub fn insert_rule(&self, rule: &str) -> Result<u32, CssStyleSheetInsertRuleError> {
        let _ = rule;
        match self.absent {}
    }

    /// `CSSStyleSheet.insertRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertRule", throws))]
    pub fn insert_rule_with_index(
        &self,
        rule: &str,
        index: u32,
    ) -> Result<u32, CssStyleSheetInsertRuleError> {
        let _ = (rule, index);
        match self.absent {}
    }

    /// `CSSStyleSheet.deleteRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteRule", throws))]
    pub fn delete_rule(&self, index: u32) -> Result<(), CssStyleSheetDeleteRuleError> {
        let _ = index;
        match self.absent {}
    }

    /// `CSSStyleSheet.replace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replace", throws, promise))]
    pub fn replace(
        &self,
        text: &str,
    ) -> Promised<Result<CssStyleSheet, CssStyleSheetReplaceError>> {
        let _ = text;
        match self.absent {}
    }

    /// `CSSStyleSheet.replaceSync`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "replaceSync", throws))]
    pub fn replace_sync(&self, text: &str) -> Result<(), JsError> {
        let _ = text;
        match self.absent {}
    }

    /// `CSSStyleSheet.rules`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.rules`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rules"))]
    pub fn rules(&self, feature: crate::web::sys::features::CssStyleSheetRules) -> CssRuleList {
        let _ = feature;
        match self.absent {}
    }
}
