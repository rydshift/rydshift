//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window};

/// Proof that the scope has `CSSMathInvert`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathInvert`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMathInvert {
    _detected: (),
}

impl CssMathInvert {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMathInvert"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMathMin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathMin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMathMin {
    _detected: (),
}

impl CssMathMin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMathMin"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMathMax`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathMax`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMathMax {
    _detected: (),
}

impl CssMathMax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMathMax"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMathClamp`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathClamp`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMathClamp {
    _detected: (),
}

impl CssMathClamp {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMathClamp"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSNumericArray`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericArray`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssNumericArray {
    _detected: (),
}

impl CssNumericArray {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSNumericArray"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSTransformValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssTransformValue {
    _detected: (),
}

impl CssTransformValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSTransformValue"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSTransformComponent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTransformComponent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssTransformComponent {
    _detected: (),
}

impl CssTransformComponent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSTransformComponent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSTranslate`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSTranslate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssTranslate {
    _detected: (),
}

impl CssTranslate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSTranslate"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSRotate`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSRotate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRotate {
    _detected: (),
}

impl CssRotate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSRotate"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSScale`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSScale`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssScale {
    _detected: (),
}

impl CssScale {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSScale"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSSkew`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkew`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSkew {
    _detected: (),
}

impl CssSkew {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSSkew"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSSkewX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSkewX {
    _detected: (),
}

impl CssSkewX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSSkewX"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSSkewY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSkewY {
    _detected: (),
}

impl CssSkewY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSSkewY"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPerspective`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSPerspective`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPerspective {
    _detected: (),
}

impl CssPerspective {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPerspective"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMatrixComponent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMatrixComponent {
    _detected: (),
}

impl CssMatrixComponent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMatrixComponent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSImageValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSImageValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssImageValue {
    _detected: (),
}

impl CssImageValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSImageValue"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InteractionContentfulPaint`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct InteractionContentfulPaint {
    _detected: (),
}

impl InteractionContentfulPaint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "InteractionContentfulPaint"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
