// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `FontFaceSet.onloadingerror`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingerror_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceSetOnloadingerror {
    _detected: (),
}

impl FontFaceSetOnloadingerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFaceSet.onloadingerror"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRule {
    _detected: (),
}

impl CssFontFeatureValuesRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFontFeatureValuesRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.annotation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.annotation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleAnnotation {
    _detected: (),
}

impl CssFontFeatureValuesRuleAnnotation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.annotation")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.ornaments`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.ornaments`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleOrnaments {
    _detected: (),
}

impl CssFontFeatureValuesRuleOrnaments {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.ornaments")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.stylistic`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.stylistic`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleStylistic {
    _detected: (),
}

impl CssFontFeatureValuesRuleStylistic {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.stylistic")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.swash`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.swash`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleSwash {
    _detected: (),
}

impl CssFontFeatureValuesRuleSwash {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.swash")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.characterVariant`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.characterVariant`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleCharacterVariant {
    _detected: (),
}

impl CssFontFeatureValuesRuleCharacterVariant {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.characterVariant")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.styleset`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.styleset`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleStyleset {
    _detected: (),
}

impl CssFontFeatureValuesRuleStyleset {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.styleset")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesMap {
    _detected: (),
}

impl CssFontFeatureValuesMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFontFeatureValuesMap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFaceDescriptors {
    _detected: (),
}

impl CssFontFaceDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFontFaceDescriptors"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.font-width`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.font-width`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFaceDescriptorsFontWidth {
    _detected: (),
}

impl CssFontFaceDescriptorsFontWidth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.font-width")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
