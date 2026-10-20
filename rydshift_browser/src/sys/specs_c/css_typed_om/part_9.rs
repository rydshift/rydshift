// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssTranslate {
    /// `new CSSTranslate(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.CSSTranslate`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "CSSTranslate", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::CssTranslate,
        x: &CssNumericValue,
        y: &CssNumericValue,
    ) -> Result<CssTranslate, TypeError> {
        let _ = (feature, x, y);
        match scope.absent {}
    }

    /// `new CSSTranslate(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.CSSTranslate`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "CSSTranslate", throws))]
    pub fn new_with_z(
        scope: &Global,
        feature: crate::features::CssTranslate,
        x: &CssNumericValue,
        y: &CssNumericValue,
        z: &CssNumericValue,
    ) -> Result<CssTranslate, TypeError> {
        let _ = (feature, x, y, z);
        match scope.absent {}
    }

    /// `CSSTranslate.x`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.x`).
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSTranslate.x`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.x`).
    #[cfg_attr(rydshift, rydshift::host(setter = "x"))]
    pub fn set_x(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSTranslate.y`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.y`).
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSTranslate.y`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.y`).
    #[cfg_attr(rydshift, rydshift::host(setter = "y"))]
    pub fn set_y(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSTranslate.z`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.z`).
    #[cfg_attr(rydshift, rydshift::host(getter = "z"))]
    pub fn z(&self) -> CssNumericValue {
        match self.absent {}
    }

    /// `CSSTranslate.z`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate.z`).
    #[cfg_attr(rydshift, rydshift::host(setter = "z"))]
    pub fn set_z(&self, value: &CssNumericValue) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSRotate`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSRotate).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate`).
#[cfg_attr(rydshift, rydshift::host(interface = "CSSRotate"))]
pub struct CssRotate {
    pub(in crate::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssRotate {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssRotate {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssRotate {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssRotate {}

impl Handle for CssRotate {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssRotate {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSRotate"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
