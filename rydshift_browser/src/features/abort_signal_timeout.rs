//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{AbortSignal, Document, Global, Window};

/// Proof that the scope has `AbortSignal.timeout`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AbortSignal.timeout_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct AbortSignalTimeout {
    _detected: (),
}

impl AbortSignalTimeout {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "AbortSignal.timeout"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fragmentDirective`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fragmentDirective`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentFragmentDirective {
    _detected: (),
}

impl DocumentFragmentDirective {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.fragmentDirective"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.prerendering`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.prerendering`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentPrerendering {
    _detected: (),
}

impl DocumentPrerendering {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.prerendering"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fullscreenEnabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentFullscreenEnabled {
    _detected: (),
}

impl DocumentFullscreenEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.fullscreenEnabled"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fullscreen`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreen`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentFullscreen {
    _detected: (),
}

impl DocumentFullscreen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.fullscreen"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.exitFullscreen`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.exitFullscreen`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentExitFullscreen {
    _detected: (),
}

impl DocumentExitFullscreen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.exitFullscreen"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.pictureInPictureEnabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentPictureInPictureEnabled {
    _detected: (),
}

impl DocumentPictureInPictureEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.pictureInPictureEnabled")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.exitPictureInPicture`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.exitPictureInPicture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentExitPictureInPicture {
    _detected: (),
}

impl DocumentExitPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.exitPictureInPicture")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.exitPointerLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.exitPointerLock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentExitPointerLock {
    _detected: (),
}

impl DocumentExitPointerLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.exitPointerLock"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.wasDiscarded`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.wasDiscarded`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentWasDiscarded {
    _detected: (),
}

impl DocumentWasDiscarded {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.wasDiscarded"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.rootElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.rootElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentRootElement {
    _detected: (),
}

impl DocumentRootElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.rootElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.startViewTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.startViewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentStartViewTransition {
    _detected: (),
}

impl DocumentStartViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.startViewTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.activeViewTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.activeViewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentActiveViewTransition {
    _detected: (),
}

impl DocumentActiveViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.activeViewTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.hasUnpartitionedCookieAccess`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasUnpartitionedCookieAccess`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentHasUnpartitionedCookieAccess {
    _detected: (),
}

impl DocumentHasUnpartitionedCookieAccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.hasUnpartitionedCookieAccess")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.parseHTMLUnsafe`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.parseHTMLUnsafe_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentParseHtmlUnsafe {
    _detected: (),
}

impl DocumentParseHtmlUnsafe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "Document.parseHTMLUnsafe"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.parseHTML`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.parseHTML_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentParseHtml {
    _detected: (),
}

impl DocumentParseHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "Document.parseHTML"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.domain`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.domain`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentDomain {
    _detected: (),
}

impl DocumentDomain {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.domain"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
