// What `css-cascade` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSLayerBlockRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSLayerBlockRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSLayerBlockRule"))]
pub struct CssLayerBlockRule {
    pub(in crate::web::sys) parent: CssGroupingRule,
}

impl std::ops::Deref for CssLayerBlockRule {
    type Target = CssGroupingRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssGroupingRule {
        &self.parent
    }
}

impl Clone for CssLayerBlockRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssLayerBlockRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssLayerBlockRule {}

impl Handle for CssLayerBlockRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssLayerBlockRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSLayerBlockRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssLayerBlockRule {
    /// `CSSLayerBlockRule.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }
}

/// `CSSLayerStatementRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSLayerStatementRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSLayerStatementRule"))]
pub struct CssLayerStatementRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssLayerStatementRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssLayerStatementRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssLayerStatementRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssLayerStatementRule {}

impl Handle for CssLayerStatementRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssLayerStatementRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSLayerStatementRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssLayerStatementRule {
    /// `CSSLayerStatementRule.nameList`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nameList"))]
    pub fn name_list(&self) -> Vec<String> {
        match self.absent {}
    }
}
