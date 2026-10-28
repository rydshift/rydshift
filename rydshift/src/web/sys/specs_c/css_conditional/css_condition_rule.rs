// What `css-conditional` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSConditionRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSConditionRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSConditionRule"))]
pub struct CssConditionRule {
    pub(in crate::web::sys) parent: CssGroupingRule,
}

impl std::ops::Deref for CssConditionRule {
    type Target = CssGroupingRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssGroupingRule {
        &self.parent
    }
}

impl Clone for CssConditionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssConditionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssConditionRule {}

impl Handle for CssConditionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssConditionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSConditionRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssConditionRule {
    /// `CSSConditionRule.conditionText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "conditionText"))]
    pub fn condition_text(&self) -> String {
        match self.absent {}
    }
}

/// `CSSMediaRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMediaRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMediaRule"))]
pub struct CssMediaRule {
    pub(in crate::web::sys) parent: CssConditionRule,
}

impl std::ops::Deref for CssMediaRule {
    type Target = CssConditionRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssConditionRule {
        &self.parent
    }
}

impl Clone for CssMediaRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMediaRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMediaRule {}

impl Handle for CssMediaRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMediaRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMediaRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMediaRule {
    /// `CSSMediaRule.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "media"))]
    pub fn media(&self) -> MediaList {
        match self.absent {}
    }
}

/// `CSSSupportsRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSSupportsRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSSupportsRule"))]
pub struct CssSupportsRule {
    pub(in crate::web::sys) parent: CssConditionRule,
}

impl std::ops::Deref for CssSupportsRule {
    type Target = CssConditionRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssConditionRule {
        &self.parent
    }
}

impl Clone for CssSupportsRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssSupportsRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssSupportsRule {}

impl Handle for CssSupportsRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssSupportsRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSSupportsRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssRule {
    /// `CSSRule.SUPPORTS_RULE`.
    pub const SUPPORTS_RULE: u16 = 12;
}
