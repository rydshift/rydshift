// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ExtendableCookieChangeEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtendableCookieChangeEvent {
    _detected: (),
}

impl ExtendableCookieChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "ExtendableCookieChangeEvent")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleSheet.rules`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.rules`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleSheetRules {
    _detected: (),
}

impl CssStyleSheetRules {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleSheet.rules"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleSheet.addRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.addRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleSheetAddRule {
    _detected: (),
}

impl CssStyleSheetAddRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleSheet.addRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleSheet.removeRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.removeRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleSheetRemoveRule {
    _detected: (),
}

impl CssStyleSheetRemoveRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleSheet.removeRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleRule.styleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleRule.styleMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleRuleStyleMap {
    _detected: (),
}

impl CssStyleRuleStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleRule.styleMap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSImportRule.supportsText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSImportRule.supportsText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssImportRuleSupportsText {
    _detected: (),
}

impl CssImportRuleSupportsText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSImportRule.supportsText"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPageDescriptors`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPageDescriptors {
    _detected: (),
}

impl CssPageDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPageDescriptors"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPageDescriptors.page-orientation`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSPageDescriptors.page-orientation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPageDescriptorsPageOrientation {
    _detected: (),
}

impl CssPageDescriptorsPageOrientation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSPageDescriptors.page-orientation")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMarginRule`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMarginRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMarginRule {
    _detected: (),
}

impl CssMarginRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMarginRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleProperties`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleProperties`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleProperties {
    _detected: (),
}

impl CssStyleProperties {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSStyleProperties"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
