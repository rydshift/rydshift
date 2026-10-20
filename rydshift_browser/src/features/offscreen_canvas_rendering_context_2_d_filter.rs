//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{
    CustomElementRegistry, ElementInternals, Global, OffscreenCanvasRenderingContext2D, Window,
};

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.filter`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.filter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DFilter {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFilter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.filter")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.lang`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.lang`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DLang {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DLang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.lang")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.font`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.font`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DFont {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFont {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.font")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.letterSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.letterSpacing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DLetterSpacing {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DLetterSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.letterSpacing")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.fontKerning`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontKerning`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DFontKerning {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFontKerning {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.fontKerning")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.fontStretch`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontStretch`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DFontStretch {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFontStretch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.fontStretch")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.fontVariantCaps`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontVariantCaps`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DFontVariantCaps {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFontVariantCaps {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.fontVariantCaps")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.textRendering`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.textRendering`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DTextRendering {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DTextRendering {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.textRendering")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.wordSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.wordSpacing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OffscreenCanvasRenderingContext2DWordSpacing {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DWordSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "OffscreenCanvasRenderingContext2D.wordSpacing")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomElementRegistry.get`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CustomElementRegistry.get`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CustomElementRegistryGet {
    _detected: (),
}

impl CustomElementRegistryGet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CustomElementRegistry.get"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomElementRegistry.getName`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CustomElementRegistry.getName`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CustomElementRegistryGetName {
    _detected: (),
}

impl CustomElementRegistryGetName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CustomElementRegistry.getName")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomElementRegistry.initialize`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CustomElementRegistry.initialize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CustomElementRegistryInitialize {
    _detected: (),
}

impl CustomElementRegistryInitialize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CustomElementRegistry.initialize")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.states`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.states`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementInternalsStates {
    _detected: (),
}

impl ElementInternalsStates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ElementInternals.states"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaActiveDescendantElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaActiveDescendantElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementInternalsAriaActiveDescendantElement {
    _detected: (),
}

impl ElementInternalsAriaActiveDescendantElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaActiveDescendantElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaBrailleLabel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleLabel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementInternalsAriaBrailleLabel {
    _detected: (),
}

impl ElementInternalsAriaBrailleLabel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaBrailleLabel")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaBrailleRoleDescription`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleRoleDescription`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementInternalsAriaBrailleRoleDescription {
    _detected: (),
}

impl ElementInternalsAriaBrailleRoleDescription {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaBrailleRoleDescription")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaColIndexText`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaColIndexText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementInternalsAriaColIndexText {
    _detected: (),
}

impl ElementInternalsAriaColIndexText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaColIndexText")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
