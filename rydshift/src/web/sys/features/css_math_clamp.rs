// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSSMathClamp`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathClamp`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMathClamp {
    _detected: (),
}

impl CssMathClamp {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSMathClamp"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSNumericArray`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericArray`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssNumericArray {
    _detected: (),
}

impl CssNumericArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSNumericArray"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSTransformValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssTransformValue {
    _detected: (),
}

impl CssTransformValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSTransformValue"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSTransformComponent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformComponent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssTransformComponent {
    _detected: (),
}

impl CssTransformComponent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSTransformComponent"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSTranslate`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssTranslate {
    _detected: (),
}

impl CssTranslate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSTranslate"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSRotate`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssRotate {
    _detected: (),
}

impl CssRotate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSRotate"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSScale`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssScale {
    _detected: (),
}

impl CssScale {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSScale"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSSkew`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssSkew {
    _detected: (),
}

impl CssSkew {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSSkew"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSSkewX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewX`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssSkewX {
    _detected: (),
}

impl CssSkewX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSSkewX"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSSkewY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewY`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssSkewY {
    _detected: (),
}

impl CssSkewY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSSkewY"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPerspective`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSPerspective`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPerspective {
    _detected: (),
}

impl CssPerspective {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSPerspective"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMatrixComponent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMatrixComponent {
    _detected: (),
}

impl CssMatrixComponent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSMatrixComponent"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
