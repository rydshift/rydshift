// What `css-properties-values-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSPropertyRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPropertyRule).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPropertyRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSPropertyRule"))]
pub struct CssPropertyRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssPropertyRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssPropertyRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPropertyRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPropertyRule {}

impl Handle for CssPropertyRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPropertyRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSPropertyRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssPropertyRule {
    /// `CSSPropertyRule.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPropertyRule.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `CSSPropertyRule.syntax`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPropertyRule.syntax`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "syntax"))]
    pub fn syntax(&self) -> String {
        match self.absent {}
    }

    /// `CSSPropertyRule.inherits`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPropertyRule.inherits`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inherits"))]
    pub fn inherits(&self) -> bool {
        match self.absent {}
    }

    /// `CSSPropertyRule.initialValue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPropertyRule.initialValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "initialValue"))]
    pub fn initial_value(&self) -> Option<String> {
        match self.absent {}
    }
}

/// The dictionary `PropertyDefinition`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PropertyDefinition {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "syntax"))]
    pub syntax: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inherits"))]
    pub inherits: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "initialValue"))]
    pub initial_value: Option<String>,
}
