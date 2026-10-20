//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window};

/// Proof that the scope has `CSSMarginRule`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSMarginRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMarginRule {
    _detected: (),
}

impl CssMarginRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMarginRule"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleProperties`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleProperties`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssStyleProperties {
    _detected: (),
}

impl CssStyleProperties {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSStyleProperties"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGPathElement.getPathSegmentAtLength`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGPathElement.getPathSegmentAtLength`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgPathElementGetPathSegmentAtLength {
    _detected: (),
}

impl SvgPathElementGetPathSegmentAtLength {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGPathElement.getPathSegmentAtLength")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGPathElement.getPathData`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGPathElement.getPathData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgPathElementGetPathData {
    _detected: (),
}

impl SvgPathElementGetPathData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGPathElement.getPathData"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGPathElement.setPathData`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGPathElement.setPathData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgPathElementSetPathData {
    _detected: (),
}

impl SvgPathElementSetPathData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGPathElement.setPathData"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContactAddress`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContactAddress`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ContactAddress {
    _detected: (),
}

impl ContactAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ContactAddress"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ContactsManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ContactsManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ContactsManager {
    _detected: (),
}

impl ContactsManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ContactsManager"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackAudioStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackAudioStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackAudioStats {
    _detected: (),
}

impl MediaStreamTrackAudioStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaStreamTrackAudioStats"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaStreamTrackVideoStats`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrackVideoStats`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaStreamTrackVideoStats {
    _detected: (),
}

impl MediaStreamTrackVideoStats {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaStreamTrackVideoStats"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLCameraElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlCameraElement {
    _detected: (),
}

impl HtmlCameraElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLCameraElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMicrophoneElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlMicrophoneElement {
    _detected: (),
}

impl HtmlMicrophoneElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLMicrophoneElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLUserMediaElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlUserMediaElement {
    _detected: (),
}

impl HtmlUserMediaElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLUserMediaElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFontFaceDescriptors {
    _detected: (),
}

impl CssFontFaceDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFontFaceDescriptors"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.font-width`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.font-width`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFontFaceDescriptorsFontWidth {
    _detected: (),
}

impl CssFontFaceDescriptorsFontWidth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.font-width")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.font-variation-settings`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.font-variation-settings`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFontFaceDescriptorsFontVariationSettings {
    _detected: (),
}

impl CssFontFaceDescriptorsFontVariationSettings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.font-variation-settings")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.font-language-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.font-language-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFontFaceDescriptorsFontLanguageOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsFontLanguageOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.font-language-override")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFaceDescriptors.ascent-override`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.ascent-override`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFontFaceDescriptorsAscentOverride {
    _detected: (),
}

impl CssFontFaceDescriptorsAscentOverride {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFaceDescriptors.ascent-override")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
