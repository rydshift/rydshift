// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PerformanceEntry.navigationId`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceEntry.navigationId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceEntryNavigationId {
    _detected: (),
}

impl PerformanceEntryNavigationId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceEntry.navigationId")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleValue {
    _detected: (),
}

impl CssStyleValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSStyleValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StylePropertyMapReadOnly`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StylePropertyMapReadOnly {
    _detected: (),
}

impl StylePropertyMapReadOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StylePropertyMapReadOnly"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StylePropertyMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StylePropertyMap {
    _detected: (),
}

impl StylePropertyMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StylePropertyMap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSUnparsedValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnparsedValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssUnparsedValue {
    _detected: (),
}

impl CssUnparsedValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSUnparsedValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSVariableReferenceValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSVariableReferenceValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssVariableReferenceValue {
    _detected: (),
}

impl CssVariableReferenceValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSVariableReferenceValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSKeywordValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSKeywordValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssKeywordValue {
    _detected: (),
}

impl CssKeywordValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSKeywordValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSNumericValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSNumericValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssNumericValue {
    _detected: (),
}

impl CssNumericValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSNumericValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSUnitValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnitValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssUnitValue {
    _detected: (),
}

impl CssUnitValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSUnitValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMathValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMathValue {
    _detected: (),
}

impl CssMathValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMathValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMathSum`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathSum`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMathSum {
    _detected: (),
}

impl CssMathSum {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMathSum"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMathProduct`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMathProduct`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMathProduct {
    _detected: (),
}

impl CssMathProduct {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMathProduct"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
