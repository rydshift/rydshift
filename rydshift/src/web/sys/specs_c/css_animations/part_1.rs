// What `css-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssKeyframeRule {
    /// `CSSKeyframeRule.keyText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keyText"))]
    pub fn key_text(&self) -> String {
        match self.absent {}
    }

    /// `CSSKeyframeRule.keyText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "keyText"))]
    pub fn set_key_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSKeyframeRule.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}

/// `CSSKeyframesRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSKeyframesRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSKeyframesRule"))]
pub struct CssKeyframesRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssKeyframesRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssKeyframesRule {}

impl Handle for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssKeyframesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSKeyframesRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssKeyframesRule {
    /// `CSSKeyframesRule.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `CSSKeyframesRule.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSKeyframesRule.cssRules`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cssRules"))]
    pub fn css_rules(&self) -> CssRuleList {
        match self.absent {}
    }

    /// `CSSKeyframesRule.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `CSSKeyframesRule.appendRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "appendRule"))]
    pub fn append_rule(&self, rule: &str) {
        let _ = rule;
        match self.absent {}
    }

    /// `CSSKeyframesRule.deleteRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteRule"))]
    pub fn delete_rule(&self, select: &str) {
        let _ = select;
        match self.absent {}
    }

    /// `CSSKeyframesRule.findRule`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "findRule"))]
    pub fn find_rule(&self, select: &str) -> Option<CssKeyframeRule> {
        let _ = select;
        match self.absent {}
    }
}

impl CssRule {
    /// `CSSRule.KEYFRAMES_RULE`.
    pub const KEYFRAMES_RULE: u16 = 7;

    /// `CSSRule.KEYFRAME_RULE`.
    pub const KEYFRAME_RULE: u16 = 8;
}

impl Document {
    /// `Document.onanimationstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationstart"))]
    pub fn onanimationstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onanimationstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationstart"))]
    pub fn set_onanimationstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onanimationiteration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationiteration"))]
    pub fn onanimationiteration(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onanimationiteration`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationiteration"))]
    pub fn set_onanimationiteration(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onanimationend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationend"))]
    pub fn onanimationend(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onanimationend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationend"))]
    pub fn set_onanimationend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onanimationcancel`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onanimationcancel"))]
    pub fn onanimationcancel(
        &self,
        feature: crate::web::sys::features::DocumentOnanimationcancel,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onanimationcancel`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onanimationcancel"))]
    pub fn set_onanimationcancel(
        &self,
        feature: crate::web::sys::features::DocumentOnanimationcancel,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
