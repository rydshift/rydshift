// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSUnitValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSUnitValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnitValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSUnitValue"))]
pub struct CssUnitValue {
    pub(in crate::web::sys) parent: CssNumericValue,
}

impl std::ops::Deref for CssUnitValue {
    type Target = CssNumericValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssNumericValue {
        &self.parent
    }
}

impl Clone for CssUnitValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssUnitValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssUnitValue {}

impl Handle for CssUnitValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssUnitValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSUnitValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssUnitValue {
    /// `new CSSUnitValue(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnitValue.CSSUnitValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSUnitValue", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssUnitValue,
        value: f64,
        unit: &str,
    ) -> Result<CssUnitValue, TypeError> {
        let _ = (feature, value, unit);
        match scope.absent {}
    }

    /// `CSSUnitValue.value`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnitValue.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// `CSSUnitValue.value`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnitValue.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSUnitValue.unit`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnitValue.unit`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "unit"))]
    pub fn unit(&self) -> String {
        match self.absent {}
    }
}

/// `CSSMathValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathValue"))]
pub struct CssMathValue {
    pub(in crate::web::sys) parent: CssNumericValue,
}

impl std::ops::Deref for CssMathValue {
    type Target = CssNumericValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssNumericValue {
        &self.parent
    }
}

impl Clone for CssMathValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathValue {}

impl Handle for CssMathValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMathValue {
    /// `CSSMathValue.operator`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathValue.operator`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "operator"))]
    pub fn operator(&self) -> CssMathOperator {
        match self.absent {}
    }
}

/// `CSSMathSum`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathSum).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathSum`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathSum"))]
pub struct CssMathSum {
    pub(in crate::web::sys) parent: CssMathValue,
}

impl std::ops::Deref for CssMathSum {
    type Target = CssMathValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssMathValue {
        &self.parent
    }
}

impl Clone for CssMathSum {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathSum {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathSum {}

impl Handle for CssMathSum {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathSum {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathSum"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
