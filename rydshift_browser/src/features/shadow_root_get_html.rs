//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Element, ShadowRoot, Window};

/// Proof that the scope has `ShadowRoot.getHTML`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.getHTML`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootGetHtml {
    _detected: (),
}

impl ShadowRootGetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ShadowRoot.getHTML"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.fullscreenElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.fullscreenElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootFullscreenElement {
    _detected: (),
}

impl ShadowRootFullscreenElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ShadowRoot.fullscreenElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.pictureInPictureElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.pictureInPictureElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootPictureInPictureElement {
    _detected: (),
}

impl ShadowRootPictureInPictureElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ShadowRoot.pictureInPictureElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.pointerLockElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.pointerLockElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootPointerLockElement {
    _detected: (),
}

impl ShadowRootPointerLockElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ShadowRoot.pointerLockElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.customElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.customElementRegistry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootCustomElementRegistry {
    _detected: (),
}

impl ShadowRootCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ShadowRoot.customElementRegistry")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.customElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.customElementRegistry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementCustomElementRegistry {
    _detected: (),
}

impl ElementCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.customElementRegistry")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.requestFullscreen`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestFullscreen`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementRequestFullscreen {
    _detected: (),
}

impl ElementRequestFullscreen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.requestFullscreen"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.requestPointerLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestPointerLock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementRequestPointerLock {
    _detected: (),
}

impl ElementRequestPointerLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.requestPointerLock"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.elementTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.elementTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementElementTiming {
    _detected: (),
}

impl ElementElementTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.elementTiming"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.computedStyleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.computedStyleMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementComputedStyleMap {
    _detected: (),
}

impl ElementComputedStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.computedStyleMap"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.pseudo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.pseudo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementPseudo {
    _detected: (),
}

impl ElementPseudo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.pseudo"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.startViewTransition`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.startViewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementStartViewTransition {
    _detected: (),
}

impl ElementStartViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.startViewTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.activeViewTransition`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.activeViewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementActiveViewTransition {
    _detected: (),
}

impl ElementActiveViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.activeViewTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.setHTML`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.setHTML`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementSetHtml {
    _detected: (),
}

impl ElementSetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.setHTML"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.setHTMLUnsafe`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.setHTMLUnsafe`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementSetHtmlUnsafe {
    _detected: (),
}

impl ElementSetHtmlUnsafe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.setHTMLUnsafe"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.getHTML`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.getHTML`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementGetHtml {
    _detected: (),
}

impl ElementGetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.getHTML"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.currentCSSZoom`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.currentCSSZoom`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementCurrentCssZoom {
    _detected: (),
}

impl ElementCurrentCssZoom {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.currentCSSZoom"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
