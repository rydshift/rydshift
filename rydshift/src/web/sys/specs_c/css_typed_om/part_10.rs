// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssRotate {
    /// `new CSSRotate(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.CSSRotate`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSRotate", throws))]
    pub fn new_with_css_numeric_value(
        scope: &Global,
        feature: crate::web::sys::features::CssRotate,
        angle: &CssNumericValue,
    ) -> Result<CssRotate, TypeError> {
        let _ = (feature, angle);
        match scope.absent {}
    }

    /// `new CSSRotate(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.CSSRotate`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSRotate", throws))]
    pub fn new_with_css_numberish_and_css_numberish_and_css_numberish_and_css_numeric_value(
        scope: &Global,
        feature: crate::web::sys::features::CssRotate,
        x: CssNumberish,
        y: CssNumberish,
        z: CssNumberish,
        angle: &CssNumericValue,
    ) -> Result<CssRotate, TypeError> {
        let _ = (feature, x, y, z, angle);
        match scope.absent {}
    }

    /// `CSSRotate.x`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.x`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> CssNumberish {
        match self.absent {}
    }

    /// `CSSRotate.x`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.x`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "x"))]
    pub fn set_x(&self, value: CssNumberish) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSRotate.y`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.y`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> CssNumberish {
        match self.absent {}
    }

    /// `CSSRotate.y`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.y`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "y"))]
    pub fn set_y(&self, value: CssNumberish) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSRotate.z`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.z`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "z"))]
    pub fn z(&self) -> CssNumberish {
        match self.absent {}
    }

    /// `CSSRotate.z`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.z`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "z"))]
    pub fn set_z(&self, value: CssNumberish) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSRotate.angle`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.angle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "angle"))]
    pub fn angle(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSRotate.angle`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate.angle`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "angle"))]
    pub fn set_angle(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSScale`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSScale).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSScale"))]
pub struct CssScale {
    pub(in crate::web::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssScale {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssScale {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssScale {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssScale {}

impl Handle for CssScale {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssScale {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSScale"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
