// What `css-conditional-5` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSContainerRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSContainerRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSContainerRule"))]
pub struct CssContainerRule {
    pub(in crate::web::sys) parent: CssConditionRule,
}

impl std::ops::Deref for CssContainerRule {
    type Target = CssConditionRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssConditionRule {
        &self.parent
    }
}

impl Clone for CssContainerRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssContainerRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssContainerRule {}

impl Handle for CssContainerRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssContainerRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSContainerRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssContainerRule {
    /// `CSSContainerRule.containerName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "containerName"))]
    pub fn container_name(&self) -> String {
        match self.absent {}
    }

    /// `CSSContainerRule.containerQuery`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "containerQuery"))]
    pub fn container_query(&self) -> String {
        match self.absent {}
    }

    /// `CSSContainerRule.conditions`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CSSContainerRule.conditions`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "conditions"))]
    pub fn conditions(
        &self,
        feature: crate::web::sys::features::CssContainerRuleConditions,
    ) -> Vec<CssContainerCondition> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `CSSContainerCondition`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct CssContainerCondition {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "query"))]
    pub query: String,
}
