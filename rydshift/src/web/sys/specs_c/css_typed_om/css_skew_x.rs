// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSSkewX`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSSkewX).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewX`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSSkewX"))]
pub struct CssSkewX {
    pub(in crate::web::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssSkewX {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssSkewX {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssSkewX {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssSkewX {}

impl Handle for CssSkewX {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssSkewX {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSSkewX"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssSkewX {
    /// `new CSSSkewX(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewX.CSSSkewX`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSSkewX", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssSkewX,
        ax: &CssNumericValue,
    ) -> Result<CssSkewX, TypeError> {
        let _ = (feature, ax);
        match scope.absent {}
    }

    /// `CSSSkewX.ax`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewX.ax`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ax"))]
    pub fn ax(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSSkewX.ax`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewX.ax`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ax"))]
    pub fn set_ax(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSSkewY`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSSkewY).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewY`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSSkewY"))]
pub struct CssSkewY {
    pub(in crate::web::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssSkewY {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssSkewY {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssSkewY {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssSkewY {}

impl Handle for CssSkewY {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssSkewY {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSSkewY"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssSkewY {
    /// `new CSSSkewY(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewY.CSSSkewY`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSSkewY", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssSkewY,
        ay: &CssNumericValue,
    ) -> Result<CssSkewY, TypeError> {
        let _ = (feature, ay);
        match scope.absent {}
    }

    /// `CSSSkewY.ay`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewY.ay`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ay"))]
    pub fn ay(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSSkewY.ay`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewY.ay`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ay"))]
    pub fn set_ay(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSPerspective`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSPerspective).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSPerspective`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSPerspective"))]
pub struct CssPerspective {
    pub(in crate::web::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssPerspective {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssPerspective {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssPerspective {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssPerspective {}

impl Handle for CssPerspective {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssPerspective {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSPerspective"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
