// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssTransformValue {
    /// `new CSSTransformValue(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue.CSSTransformValue`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "CSSTransformValue", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssTransformValue,
        transforms: &[CssTransformComponent],
    ) -> Result<CssTransformValue, TypeError> {
        let _ = (feature, transforms);
        match scope.absent {}
    }

    /// `CSSTransformValue.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<CssTransformComponent> {
        match self.absent {}
    }

    /// `CSSTransformValue.length`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `CSSTransformValue.is2D`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue.is2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "is2D"))]
    pub fn is_2_d(&self) -> bool {
        match self.absent {}
    }

    /// `CSSTransformValue.toMatrix`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue.toMatrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toMatrix", throws))]
    pub fn to_matrix(&self) -> Result<DomMatrix, TypeError> {
        match self.absent {}
    }
}

/// `CSSTransformComponent`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSTransformComponent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformComponent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSTransformComponent"))]
pub struct CssTransformComponent {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssTransformComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssTransformComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssTransformComponent {}

impl Handle for CssTransformComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssTransformComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSTransformComponent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssTransformComponent {
    /// `CSSTransformComponent.is2D`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformComponent.is2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "is2D"))]
    pub fn is_2_d(&self) -> bool {
        match self.absent {}
    }

    /// `CSSTransformComponent.is2D`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformComponent.is2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "is2D"))]
    pub fn set_is_2_d(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSTransformComponent.toMatrix`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformComponent.toMatrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toMatrix", throws))]
    pub fn to_matrix(&self) -> Result<DomMatrix, TypeError> {
        match self.absent {}
    }
}

/// `CSSTranslate`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSTranslate).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSTranslate"))]
pub struct CssTranslate {
    pub(in crate::web::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssTranslate {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssTranslate {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssTranslate {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssTranslate {}

impl Handle for CssTranslate {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssTranslate {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSTranslate"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
