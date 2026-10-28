// What `css-mixins` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSFunctionRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFunctionRule).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSFunctionRule"))]
pub struct CssFunctionRule {
    pub(in crate::web::sys) parent: CssGroupingRule,
}

impl std::ops::Deref for CssFunctionRule {
    type Target = CssGroupingRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssGroupingRule {
        &self.parent
    }
}

impl Clone for CssFunctionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFunctionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFunctionRule {}

impl Handle for CssFunctionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFunctionRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSFunctionRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFunctionRule {
    /// `CSSFunctionRule.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionRule.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `CSSFunctionRule.getParameters`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionRule.getParameters`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getParameters"))]
    pub fn get_parameters(&self) -> Vec<FunctionParameter> {
        match self.absent {}
    }

    /// `CSSFunctionRule.returnType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionRule.returnType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "returnType"))]
    pub fn return_type(&self) -> String {
        match self.absent {}
    }
}

/// `CSSFunctionDescriptors`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFunctionDescriptors).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDescriptors`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSFunctionDescriptors"))]
pub struct CssFunctionDescriptors {
    pub(in crate::web::sys) parent: CssStyleDeclaration,
}

impl std::ops::Deref for CssFunctionDescriptors {
    type Target = CssStyleDeclaration;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleDeclaration {
        &self.parent
    }
}

impl Clone for CssFunctionDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFunctionDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFunctionDescriptors {}

impl Handle for CssFunctionDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFunctionDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSFunctionDescriptors"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFunctionDescriptors {
    /// `CSSFunctionDescriptors.result`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDescriptors.result`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> String {
        match self.absent {}
    }

    /// `CSSFunctionDescriptors.result`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDescriptors.result`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "result"))]
    pub fn set_result(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSFunctionDeclarations`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFunctionDeclarations).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDeclarations`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSFunctionDeclarations"))]
pub struct CssFunctionDeclarations {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssFunctionDeclarations {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssFunctionDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFunctionDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFunctionDeclarations {}

impl Handle for CssFunctionDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFunctionDeclarations {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSFunctionDeclarations"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFunctionDeclarations {
    /// `CSSFunctionDeclarations.style`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDeclarations.style`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssFunctionDescriptors {
        match self.absent {}
    }
}
