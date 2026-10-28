// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSSStyleRule.styleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleRule.styleMap`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleRuleStyleMap {
    _detected: (),
}

impl CssStyleRuleStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "CSSStyleRule.styleMap"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSImportRule.supportsText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSImportRule.supportsText`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssImportRuleSupportsText {
    _detected: (),
}

impl CssImportRuleSupportsText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CSSImportRule.supportsText")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPageDescriptors`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPageDescriptors {
    _detected: (),
}

impl CssPageDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSPageDescriptors"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPageDescriptors.page-orientation`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSPageDescriptors.page-orientation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPageDescriptorsPageOrientation {
    _detected: (),
}

impl CssPageDescriptorsPageOrientation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CSSPageDescriptors.page-orientation")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMarginRule`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMarginRule`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMarginRule {
    _detected: (),
}

impl CssMarginRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSMarginRule"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleProperties`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleProperties`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleProperties {
    _detected: (),
}

impl CssStyleProperties {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CSSStyleProperties"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Screen.isExtended`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.isExtended`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenIsExtended {
    _detected: (),
}

impl ScreenIsExtended {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Screen.isExtended"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Screen.onchange`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.change_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOnchange {
    _detected: (),
}

impl ScreenOnchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Screen.onchange"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaretPosition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaretPosition {
    _detected: (),
}

impl CaretPosition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "CaretPosition"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaretPosition.getClientRect`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition.getClientRect`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CaretPositionGetClientRect {
    _detected: (),
}

impl CaretPositionGetClientRect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CaretPosition.getClientRect")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VisualViewport.onscrollend`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.VisualViewport.scrollend_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VisualViewportOnscrollend {
    _detected: (),
}

impl VisualViewportOnscrollend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "VisualViewport.onscrollend")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
