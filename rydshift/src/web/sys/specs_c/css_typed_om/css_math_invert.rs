// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSMathInvert`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathInvert).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathInvert`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathInvert"))]
pub struct CssMathInvert {
    pub(in crate::web::sys) parent: CssMathValue,
}

impl std::ops::Deref for CssMathInvert {
    type Target = CssMathValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssMathValue {
        &self.parent
    }
}

impl Clone for CssMathInvert {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathInvert {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathInvert {}

impl Handle for CssMathInvert {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathInvert {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathInvert"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMathInvert {
    /// `new CSSMathInvert(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathInvert.CSSMathInvert`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMathInvert"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMathInvert,
        arg: CssNumberish,
    ) -> CssMathInvert {
        let _ = (feature, arg);
        match scope.absent {}
    }

    /// `CSSMathInvert.value`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathInvert.value`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> CssNumericValue {
        match self.absent {}
    }
}

/// `CSSMathMin`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathMin).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathMin`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathMin"))]
pub struct CssMathMin {
    pub(in crate::web::sys) parent: CssMathValue,
}

impl std::ops::Deref for CssMathMin {
    type Target = CssMathValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssMathValue {
        &self.parent
    }
}

impl Clone for CssMathMin {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathMin {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathMin {}

impl Handle for CssMathMin {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathMin {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathMin"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMathMin {
    /// `new CSSMathMin(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMathMin.CSSMathMin`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMathMin"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMathMin,
        args: &[CssNumberish],
    ) -> CssMathMin {
        let _ = (feature, args);
        match scope.absent {}
    }

    /// `CSSMathMin.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathMin.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "values"))]
    pub fn values(&self) -> CssNumericArray {
        match self.absent {}
    }
}

/// `CSSMathMax`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMathMax).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathMax`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMathMax"))]
pub struct CssMathMax {
    pub(in crate::web::sys) parent: CssMathValue,
}

impl std::ops::Deref for CssMathMax {
    type Target = CssMathValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssMathValue {
        &self.parent
    }
}

impl Clone for CssMathMax {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMathMax {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMathMax {}

impl Handle for CssMathMax {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMathMax {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMathMax"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMathMax {
    /// `new CSSMathMax(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMathMax.CSSMathMax`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMathMax"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMathMax,
        args: &[CssNumberish],
    ) -> CssMathMax {
        let _ = (feature, args);
        match scope.absent {}
    }

    /// `CSSMathMax.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathMax.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "values"))]
    pub fn values(&self) -> CssNumericArray {
        match self.absent {}
    }
}
