//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{FontFace, Global, Window};

/// Proof that the scope has `CSSFontFaceDescriptors.descent-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.descent-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFontFaceDescriptorsDescentOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsDescentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.descent-override")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.line-gap-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.line-gap-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFontFaceDescriptorsLineGapOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsLineGapOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.line-gap-override")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.featureSettings`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFace.featureSettings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FontFaceFeatureSettings {
    _detected: (),
}

impl FontFaceFeatureSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.featureSettings"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.variationSettings`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.variationSettings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FontFaceVariationSettings {
    _detected: (),
}

impl FontFaceVariationSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.variationSettings"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.ascentOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.ascentOverride`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FontFaceAscentOverride {
    _detected: (),
}

impl FontFaceAscentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.ascentOverride"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.descentOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.descentOverride`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FontFaceDescentOverride {
    _detected: (),
}

impl FontFaceDescentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.descentOverride"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFace.lineGapOverride`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.lineGapOverride`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FontFaceLineGapOverride {
    _detected: (),
}

impl FontFaceLineGapOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "FontFace.lineGapOverride"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontFaceSetLoadEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSetLoadEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FontFaceSetLoadEvent {
    _detected: (),
}

impl FontFaceSetLoadEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FontFaceSetLoadEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LayoutShift {
    _detected: (),
}

impl LayoutShift {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LayoutShift"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift.sources`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.sources`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LayoutShiftSources {
    _detected: (),
}

impl LayoutShiftSources {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "LayoutShift.sources"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShiftAttribution`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct LayoutShiftAttribution {
    _detected: (),
}

impl LayoutShiftAttribution {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LayoutShiftAttribution"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.region`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.region`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VttCueRegion {
    _detected: (),
}

impl VttCueRegion {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VTTCue.region"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.lineAlign`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.lineAlign`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VttCueLineAlign {
    _detected: (),
}

impl VttCueLineAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VTTCue.lineAlign"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTCue.positionAlign`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.positionAlign`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VttCuePositionAlign {
    _detected: (),
}

impl VttCuePositionAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VTTCue.positionAlign"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTRegion`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VttRegion {
    _detected: (),
}

impl VttRegion {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VTTRegion"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VTTRegion.lines`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion.lines`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VttRegionLines {
    _detected: (),
}

impl VttRegionLines {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VTTRegion.lines"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRDepthInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrDepthInformation {
    _detected: (),
}

impl XrDepthInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRDepthInformation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
