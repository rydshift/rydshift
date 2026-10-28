// What `css-cascade-6` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSScopeRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSScopeRule).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSScopeRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSScopeRule"))]
pub struct CssScopeRule {
    pub(in crate::web::sys) parent: CssGroupingRule,
}

impl std::ops::Deref for CssScopeRule {
    type Target = CssGroupingRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssGroupingRule {
        &self.parent
    }
}

impl Clone for CssScopeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssScopeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssScopeRule {}

impl Handle for CssScopeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssScopeRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSScopeRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssScopeRule {
    /// `CSSScopeRule.start`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSScopeRule.start`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "start"))]
    pub fn start(&self) -> Option<String> {
        match self.absent {}
    }

    /// `CSSScopeRule.end`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSScopeRule.end`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "end"))]
    pub fn end(&self) -> Option<String> {
        match self.absent {}
    }
}
