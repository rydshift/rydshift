//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{
    CanvasRenderingContext2D, Global, OffscreenCanvasRenderingContext2D, TextMetrics, Window,
};

/// Proof that the scope has `HTMLTemplateElement.shadowRootCustomElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootCustomElementRegistry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlTemplateElementShadowRootCustomElementRegistry {
    _detected: (),
}

impl HtmlTemplateElementShadowRootCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.shadowRootCustomElementRegistry")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.isContextLost`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.isContextLost`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DIsContextLost {
    _detected: (),
}

impl CanvasRenderingContext2DIsContextLost {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.isContextLost")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.imageSmoothingQuality`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.imageSmoothingQuality`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DImageSmoothingQuality {
    _detected: (),
}

impl CanvasRenderingContext2DImageSmoothingQuality {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.imageSmoothingQuality")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.filter`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.filter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DFilter {
    _detected: (),
}

impl CanvasRenderingContext2DFilter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.filter")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.lang`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.lang`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DLang {
    _detected: (),
}

impl CanvasRenderingContext2DLang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.lang")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.font`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.font`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DFont {
    _detected: (),
}

impl CanvasRenderingContext2DFont {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.font")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.letterSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.letterSpacing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DLetterSpacing {
    _detected: (),
}

impl CanvasRenderingContext2DLetterSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.letterSpacing")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.fontKerning`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontKerning`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DFontKerning {
    _detected: (),
}

impl CanvasRenderingContext2DFontKerning {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.fontKerning")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.fontStretch`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontStretch`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DFontStretch {
    _detected: (),
}

impl CanvasRenderingContext2DFontStretch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.fontStretch")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.fontVariantCaps`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontVariantCaps`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DFontVariantCaps {
    _detected: (),
}

impl CanvasRenderingContext2DFontVariantCaps {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.fontVariantCaps")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.textRendering`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.textRendering`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DTextRendering {
    _detected: (),
}

impl CanvasRenderingContext2DTextRendering {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.textRendering")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanvasRenderingContext2D.wordSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.wordSpacing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanvasRenderingContext2DWordSpacing {
    _detected: (),
}

impl CanvasRenderingContext2DWordSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CanvasRenderingContext2D.wordSpacing")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextMetrics.emHeightAscent`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextMetrics.emHeightAscent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TextMetricsEmHeightAscent {
    _detected: (),
}

impl TextMetricsEmHeightAscent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "TextMetrics.emHeightAscent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextMetrics.emHeightDescent`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextMetrics.emHeightDescent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TextMetricsEmHeightDescent {
    _detected: (),
}

impl TextMetricsEmHeightDescent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "TextMetrics.emHeightDescent")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.getContextAttributes`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.getContextAttributes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DGetContextAttributes {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DGetContextAttributes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.getContextAttributes")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.isContextLost`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.isContextLost`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DIsContextLost {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DIsContextLost {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.isContextLost")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.imageSmoothingQuality`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.imageSmoothingQuality`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DImageSmoothingQuality {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DImageSmoothingQuality {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.imageSmoothingQuality")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
