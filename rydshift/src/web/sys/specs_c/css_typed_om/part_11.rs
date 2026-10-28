// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssScale {
    /// `new CSSScale(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.CSSScale`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSScale", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssScale,
        x: CssNumberish,
        y: CssNumberish,
    ) -> Result<CssScale, TypeError> {
        let _ = (feature, x, y);
        match scope.absent {}
    }

    /// `new CSSScale(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.CSSScale`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSScale", throws))]
    pub fn new_with_z(
        scope: &Global,
        feature: crate::web::sys::features::CssScale,
        x: CssNumberish,
        y: CssNumberish,
        z: CssNumberish,
    ) -> Result<CssScale, TypeError> {
        let _ = (feature, x, y, z);
        match scope.absent {}
    }

    /// `CSSScale.x`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.x`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> CssNumberish {
        match self.absent {}
    }

    /// `CSSScale.x`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.x`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "x"))]
    pub fn set_x(&self, value: CssNumberish) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSScale.y`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.y`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> CssNumberish {
        match self.absent {}
    }

    /// `CSSScale.y`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.y`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "y"))]
    pub fn set_y(&self, value: CssNumberish) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSScale.z`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.z`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "z"))]
    pub fn z(&self) -> CssNumberish {
        match self.absent {}
    }

    /// `CSSScale.z`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale.z`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "z"))]
    pub fn set_z(&self, value: CssNumberish) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSSkew`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSSkew).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSSkew"))]
pub struct CssSkew {
    pub(in crate::web::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssSkew {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssSkew {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssSkew {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssSkew {}

impl Handle for CssSkew {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssSkew {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSSkew"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssSkew {
    /// `new CSSSkew(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew.CSSSkew`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSSkew", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssSkew,
        ax: &CssNumericValue,
        ay: &CssNumericValue,
    ) -> Result<CssSkew, TypeError> {
        let _ = (feature, ax, ay);
        match scope.absent {}
    }

    /// `CSSSkew.ax`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew.ax`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ax"))]
    pub fn ax(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSSkew.ax`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew.ax`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ax"))]
    pub fn set_ax(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSSkew.ay`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew.ay`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ay"))]
    pub fn ay(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSSkew.ay`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew.ay`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ay"))]
    pub fn set_ay(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }
}
