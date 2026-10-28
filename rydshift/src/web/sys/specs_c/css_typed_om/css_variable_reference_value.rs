// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSVariableReferenceValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSVariableReferenceValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSVariableReferenceValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSVariableReferenceValue"))]
pub struct CssVariableReferenceValue {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssVariableReferenceValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssVariableReferenceValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssVariableReferenceValue {}

impl Handle for CssVariableReferenceValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssVariableReferenceValue {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "CSSVariableReferenceValue")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssVariableReferenceValue {
    /// `new CSSVariableReferenceValue(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSVariableReferenceValue.CSSVariableReferenceValue`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "CSSVariableReferenceValue", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssVariableReferenceValue,
        variable: &str,
    ) -> Result<CssVariableReferenceValue, TypeError> {
        let _ = (feature, variable);
        match scope.absent {}
    }

    /// `new CSSVariableReferenceValue(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSVariableReferenceValue.CSSVariableReferenceValue`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "CSSVariableReferenceValue", throws)
    )]
    pub fn new_with_fallback(
        scope: &Global,
        feature: crate::web::sys::features::CssVariableReferenceValue,
        variable: &str,
        fallback: Option<&CssUnparsedValue>,
    ) -> Result<CssVariableReferenceValue, TypeError> {
        let _ = (feature, variable, fallback);
        match scope.absent {}
    }

    /// `CSSVariableReferenceValue.variable`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSVariableReferenceValue.variable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "variable"))]
    pub fn variable(&self) -> String {
        match self.absent {}
    }

    /// `CSSVariableReferenceValue.variable`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSVariableReferenceValue.variable`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "variable", throws))]
    pub fn set_variable(&self, value: &str) -> Result<(), TypeError> {
        let _ = value;
        match self.absent {}
    }

    /// `CSSVariableReferenceValue.fallback`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSVariableReferenceValue.fallback`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fallback"))]
    pub fn fallback(&self) -> Option<CssUnparsedValue> {
        match self.absent {}
    }
}

/// `CSSKeywordValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSKeywordValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSKeywordValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSKeywordValue"))]
pub struct CssKeywordValue {
    pub(in crate::web::sys) parent: CssStyleValue,
}

impl std::ops::Deref for CssKeywordValue {
    type Target = CssStyleValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleValue {
        &self.parent
    }
}

impl Clone for CssKeywordValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssKeywordValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssKeywordValue {}

impl Handle for CssKeywordValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssKeywordValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSKeywordValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssKeywordValue {
    /// `new CSSKeywordValue(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSKeywordValue.CSSKeywordValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSKeywordValue", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssKeywordValue,
        value: &str,
    ) -> Result<CssKeywordValue, TypeError> {
        let _ = (feature, value);
        match scope.absent {}
    }

    /// `CSSKeywordValue.value`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSKeywordValue.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `CSSKeywordValue.value`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSKeywordValue.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value", throws))]
    pub fn set_value(&self, value: &str) -> Result<(), TypeError> {
        let _ = value;
        match self.absent {}
    }
}
