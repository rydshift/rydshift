// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssMathSum {
    /// `new CSSMathSum(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMathSum.CSSMathSum`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMathSum", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMathSum,
        args: &[CssNumberish],
    ) -> Result<CssMathSum, CssMathSumConstructorError> {
        let _ = (feature, args);
        match scope.absent {}
    }

    /// `CSSMathSum.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathSum.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "values"))]
    pub fn values(&self) -> CssNumericArray {
        match self.absent {}
    }
}

/// `CSSMathProduct`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathProduct).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathProduct`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathProduct"))]
pub struct CssMathProduct {
    pub(in crate::web::sys) parent: CssMathValue,
}

impl std::ops::Deref for CssMathProduct {
    type Target = CssMathValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssMathValue {
        &self.parent
    }
}

impl Clone for CssMathProduct {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathProduct {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathProduct {}

impl Handle for CssMathProduct {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathProduct {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathProduct"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMathProduct {
    /// `new CSSMathProduct(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMathProduct.CSSMathProduct`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMathProduct"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMathProduct,
        args: &[CssNumberish],
    ) -> CssMathProduct {
        let _ = (feature, args);
        match scope.absent {}
    }

    /// `CSSMathProduct.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathProduct.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "values"))]
    pub fn values(&self) -> CssNumericArray {
        match self.absent {}
    }
}

/// `CSSMathNegate`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathNegate).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathNegate`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathNegate"))]
pub struct CssMathNegate {
    pub(in crate::web::sys) parent: CssMathValue,
}

impl std::ops::Deref for CssMathNegate {
    type Target = CssMathValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssMathValue {
        &self.parent
    }
}

impl Clone for CssMathNegate {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathNegate {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathNegate {}

impl Handle for CssMathNegate {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathNegate {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathNegate"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMathNegate {
    /// `new CSSMathNegate(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathNegate.CSSMathNegate`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMathNegate"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMathNegate,
        arg: CssNumberish,
    ) -> CssMathNegate {
        let _ = (feature, arg);
        match scope.absent {}
    }

    /// `CSSMathNegate.value`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathNegate.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> CssNumericValue {
        match self.absent {}
    }
}
