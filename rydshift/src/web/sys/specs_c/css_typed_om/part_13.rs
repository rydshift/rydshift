// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssPerspective {
    /// `new CSSPerspective(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSPerspective.CSSPerspective`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSPerspective", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssPerspective,
        length: CssPerspectiveValue,
    ) -> Result<CssPerspective, TypeError> {
        let _ = (feature, length);
        match scope.absent {}
    }

    /// `CSSPerspective.length`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSPerspective.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> CssPerspectiveValue {
        match self.absent {}
    }

    /// `CSSPerspective.length`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSPerspective.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "length"))]
    pub fn set_length(&self, value: CssPerspectiveValue) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSMatrixComponent`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSMatrixComponent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSMatrixComponent"))]
pub struct CssMatrixComponent {
    pub(in crate::web::sys) parent: CssTransformComponent,
}

impl std::ops::Deref for CssMatrixComponent {
    type Target = CssTransformComponent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssTransformComponent {
        &self.parent
    }
}

impl Clone for CssMatrixComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssMatrixComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssMatrixComponent {}

impl Handle for CssMatrixComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssMatrixComponent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSMatrixComponent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssMatrixComponent {
    /// `new CSSMatrixComponent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent.CSSMatrixComponent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMatrixComponent"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssMatrixComponent,
        matrix: &DomMatrixReadOnly,
    ) -> CssMatrixComponent {
        let _ = (feature, matrix);
        match scope.absent {}
    }

    /// `new CSSMatrixComponent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent.CSSMatrixComponent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSMatrixComponent"))]
    pub fn new_with_options(
        scope: &Global,
        feature: crate::web::sys::features::CssMatrixComponent,
        matrix: &DomMatrixReadOnly,
        options: &CssMatrixComponentOptions,
    ) -> CssMatrixComponent {
        let _ = (feature, matrix, options);
        match scope.absent {}
    }

    /// `CSSMatrixComponent.matrix`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent.matrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "matrix"))]
    pub fn matrix(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `CSSMatrixComponent.matrix`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent.matrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "matrix"))]
    pub fn set_matrix(&self, value: &DomMatrix) {
        let _ = value;
        match self.absent {}
    }
}

/// `CSSImageValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSImageValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSImageValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSImageValue"))]
pub struct CssImageValue {
    pub(in crate::web::sys) parent: CssStyleValue,
}

impl std::ops::Deref for CssImageValue {
    type Target = CssStyleValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleValue {
        &self.parent
    }
}

impl Clone for CssImageValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssImageValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssImageValue {}

impl Handle for CssImageValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssImageValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSImageValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssStyleRule {
    /// `CSSStyleRule.styleMap`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleRule.styleMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "styleMap"))]
    pub fn style_map(
        &self,
        feature: crate::web::sys::features::CssStyleRuleStyleMap,
    ) -> StylePropertyMap {
        let _ = feature;
        match self.absent {}
    }
}
