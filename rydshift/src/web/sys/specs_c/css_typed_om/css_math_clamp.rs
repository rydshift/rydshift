// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSMathClamp`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathClamp).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathClamp`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathClamp"))]
pub struct CssMathClamp {
    pub(in crate::web::sys) parent: CssMathValue,
}

impl std::ops::Deref for CssMathClamp {
    type Target = CssMathValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssMathValue {
        &self.parent
    }
}

impl Clone for CssMathClamp {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathClamp {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathClamp {}

impl Handle for CssMathClamp {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathClamp {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathClamp"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMathClamp {
    /// `new CSSMathClamp(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathClamp.CSSMathClamp`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMathClamp", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMathClamp,
        lower: CssNumberish,
        value: CssNumberish,
        upper: CssNumberish,
    ) -> Result<CssMathClamp, TypeError> {
        let _ = (feature, lower, value, upper);
        match scope.absent {}
    }

    /// `CSSMathClamp.lower`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathClamp.lower`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lower"))]
    pub fn lower(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSMathClamp.value`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathClamp.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSMathClamp.upper`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathClamp.upper`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "upper"))]
    pub fn upper(&self) -> CssNumericValue {
        match self.absent {}
    }
}

/// `CSSNumericArray`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSNumericArray).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericArray`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSNumericArray"))]
pub struct CssNumericArray {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssNumericArray {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssNumericArray {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssNumericArray {}

impl Handle for CssNumericArray {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssNumericArray {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNumericArray"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssNumericArray {
    /// `CSSNumericArray.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericArray.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<CssNumericValue> {
        match self.absent {}
    }

    /// `CSSNumericArray.length`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericArray.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }
}

/// `CSSTransformValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSTransformValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSTransformValue"))]
pub struct CssTransformValue {
    pub(in crate::web::sys) parent: CssStyleValue,
}

impl std::ops::Deref for CssTransformValue {
    type Target = CssStyleValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleValue {
        &self.parent
    }
}

impl Clone for CssTransformValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssTransformValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssTransformValue {}

impl Handle for CssTransformValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssTransformValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSTransformValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
