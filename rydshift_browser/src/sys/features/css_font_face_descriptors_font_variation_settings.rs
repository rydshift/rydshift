// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSSFontFaceDescriptors.font-variation-settings`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.font-variation-settings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFaceDescriptorsFontVariationSettings {
    _detected: (),
}

impl CssFontFaceDescriptorsFontVariationSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.font-variation-settings")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.font-language-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.font-language-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFaceDescriptorsFontLanguageOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsFontLanguageOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.font-language-override")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.ascent-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.ascent-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFaceDescriptorsAscentOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsAscentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.ascent-override")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.descent-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.descent-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFaceDescriptorsDescentOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsDescentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.descent-override")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.line-gap-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.line-gap-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFaceDescriptorsLineGapOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsLineGapOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.line-gap-override")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Highlight`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Highlight`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Highlight {
    _detected: (),
}

impl Highlight {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Highlight"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HighlightRegistry`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HighlightRegistry {
    _detected: (),
}

impl HighlightRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HighlightRegistry"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HighlightRegistry.highlightsFromPoint`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HighlightRegistry.highlightsFromPoint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HighlightRegistryHighlightsFromPoint {
    _detected: (),
}

impl HighlightRegistryHighlightsFromPoint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HighlightRegistry.highlightsFromPoint")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFunctionRule`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFunctionRule {
    _detected: (),
}

impl CssFunctionRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFunctionRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFunctionDescriptors`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFunctionDescriptors {
    _detected: (),
}

impl CssFunctionDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFunctionDescriptors"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFunctionDeclarations`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFunctionDeclarations`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFunctionDeclarations {
    _detected: (),
}

impl CssFunctionDeclarations {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFunctionDeclarations"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
