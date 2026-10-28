// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSNumericValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSNumericValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSNumericValue"))]
pub struct CssNumericValue {
    pub(in crate::web::sys) parent: CssStyleValue,
}

impl std::ops::Deref for CssNumericValue {
    type Target = CssStyleValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleValue {
        &self.parent
    }
}

impl Clone for CssNumericValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssNumericValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssNumericValue {}

impl Handle for CssNumericValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssNumericValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSNumericValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssNumericValue {
    /// `CSSNumericValue.add`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.add`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws, variadic))]
    pub fn add(&self, values: &[CssNumberish]) -> Result<CssNumericValue, TypeError> {
        let _ = values;
        match self.absent {}
    }

    /// `CSSNumericValue.sub`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.sub`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "sub", throws, variadic))]
    pub fn sub(&self, values: &[CssNumberish]) -> Result<CssNumericValue, TypeError> {
        let _ = values;
        match self.absent {}
    }

    /// `CSSNumericValue.mul`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.mul`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "mul", throws, variadic))]
    pub fn mul(&self, values: &[CssNumberish]) -> Result<CssNumericValue, TypeError> {
        let _ = values;
        match self.absent {}
    }

    /// `CSSNumericValue.div`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.div`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "div", throws, variadic))]
    pub fn div(&self, values: &[CssNumberish]) -> Result<CssNumericValue, CssNumericValueDivError> {
        let _ = values;
        match self.absent {}
    }

    /// `CSSNumericValue.min`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.min`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "min", throws, variadic))]
    pub fn min(&self, values: &[CssNumberish]) -> Result<CssNumericValue, TypeError> {
        let _ = values;
        match self.absent {}
    }

    /// `CSSNumericValue.max`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.max`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "max", throws, variadic))]
    pub fn max(&self, values: &[CssNumberish]) -> Result<CssNumericValue, TypeError> {
        let _ = values;
        match self.absent {}
    }

    /// `CSSNumericValue.equals`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.equals`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "equals", variadic))]
    pub fn equals(&self, value: &[CssNumberish]) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `CSSNumericValue.to`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.to`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "to", throws))]
    pub fn to(&self, unit: &str) -> Result<CssUnitValue, CssNumericValueToError> {
        let _ = unit;
        match self.absent {}
    }

    /// `CSSNumericValue.toSum`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.toSum`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toSum", throws, variadic))]
    pub fn to_sum(&self, units: &[&str]) -> Result<CssMathSum, CssNumericValueToSumError> {
        let _ = units;
        match self.absent {}
    }

    /// `CSSNumericValue.type`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "type"))]
    pub fn type_(&self) -> CssNumericType {
        match self.absent {}
    }
}

impl CssNumericValue {
    /// `CSSNumericValue.parse`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue.parse_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "CSSNumericValue.parse", throws)
    )]
    pub fn parse(
        scope: &Global,
        feature: crate::web::sys::features::CssNumericValue,
        css_text: &str,
    ) -> Result<CssNumericValue, SyntaxError> {
        let _ = (feature, css_text);
        match scope.absent {}
    }
}
