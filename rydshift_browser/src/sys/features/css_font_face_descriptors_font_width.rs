// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// Proof that the scope has `FontFace.featureSettings`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFace.featureSettings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceFeatureSettings {
    _detected: (),
}

impl FontFaceFeatureSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.featureSettings"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.variationSettings`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.variationSettings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceVariationSettings {
    _detected: (),
}

impl FontFaceVariationSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.variationSettings"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.ascentOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.ascentOverride`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceAscentOverride {
    _detected: (),
}

impl FontFaceAscentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.ascentOverride"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.descentOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.descentOverride`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontFaceDescentOverride {
    _detected: (),
}

impl FontFaceDescentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.descentOverride"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
