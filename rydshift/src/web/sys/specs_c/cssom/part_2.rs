// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssStyleSheet {
    /// `CSSStyleSheet.addRule`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.addRule`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addRule", throws))]
    pub fn add_rule(
        &self,
        feature: crate::web::sys::features::CssStyleSheetAddRule,
    ) -> Result<i32, CssStyleSheetAddRuleError> {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSStyleSheet.addRule`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.addRule`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addRule", throws))]
    pub fn add_rule_with_selector(
        &self,
        feature: crate::web::sys::features::CssStyleSheetAddRule,
        selector: &str,
    ) -> Result<i32, CssStyleSheetAddRuleError> {
        let _ = (feature, selector);
        match self.absent {}
    }

    /// `CSSStyleSheet.addRule`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.addRule`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addRule", throws))]
    pub fn add_rule_with_selector_and_style(
        &self,
        feature: crate::web::sys::features::CssStyleSheetAddRule,
        selector: &str,
        style: &str,
    ) -> Result<i32, CssStyleSheetAddRuleError> {
        let _ = (feature, selector, style);
        match self.absent {}
    }

    /// `CSSStyleSheet.addRule`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.addRule`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addRule", throws))]
    pub fn add_rule_with_selector_and_style_and_index(
        &self,
        feature: crate::web::sys::features::CssStyleSheetAddRule,
        selector: &str,
        style: &str,
        index: u32,
    ) -> Result<i32, CssStyleSheetAddRuleError> {
        let _ = (feature, selector, style, index);
        match self.absent {}
    }

    /// `CSSStyleSheet.removeRule`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.removeRule`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeRule"))]
    pub fn remove_rule(&self, feature: crate::web::sys::features::CssStyleSheetRemoveRule) {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSStyleSheet.removeRule`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.removeRule`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeRule"))]
    pub fn remove_rule_with_index(
        &self,
        feature: crate::web::sys::features::CssStyleSheetRemoveRule,
        index: u32,
    ) {
        let _ = (feature, index);
        match self.absent {}
    }
}

/// `StyleSheetList`: [MDN](https://developer.mozilla.org/docs/Web/API/StyleSheetList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StyleSheetList"))]
pub struct StyleSheetList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for StyleSheetList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StyleSheetList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StyleSheetList {}

impl Handle for StyleSheetList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StyleSheetList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StyleSheetList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StyleSheetList {
    /// `StyleSheetList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<CssStyleSheet> {
        let _ = index;
        match self.absent {}
    }

    /// `StyleSheetList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }
}

/// `CSSRuleList`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSRuleList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSRuleList"))]
pub struct CssRuleList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssRuleList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssRuleList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssRuleList {}

impl Handle for CssRuleList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssRuleList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSRuleList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssRuleList {
    /// `CSSRuleList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<CssRule> {
        let _ = index;
        match self.absent {}
    }

    /// `CSSRuleList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }
}
