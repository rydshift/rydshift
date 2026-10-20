//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Document, DocumentFragment, ShadowRoot, Window};

/// Proof that the scope has `Document.releaseEvents`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.releaseEvents`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentReleaseEvents {
    _detected: (),
}

impl DocumentReleaseEvents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.releaseEvents"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.all`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.all`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentAll {
    _detected: (),
}

impl DocumentAll {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.all"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.hasPrivateToken`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasPrivateToken`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentHasPrivateToken {
    _detected: (),
}

impl DocumentHasPrivateToken {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.hasPrivateToken"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.hasRedemptionRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasRedemptionRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentHasRedemptionRecord {
    _detected: (),
}

impl DocumentHasRedemptionRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.hasRedemptionRecord")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.caretPositionFromPoint`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.caretPositionFromPoint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentCaretPositionFromPoint {
    _detected: (),
}

impl DocumentCaretPositionFromPoint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.caretPositionFromPoint")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ariaNotify`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.ariaNotify`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentAriaNotify {
    _detected: (),
}

impl DocumentAriaNotify {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.ariaNotify"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fullscreenElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentFullscreenElement {
    _detected: (),
}

impl DocumentFullscreenElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.fullscreenElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.pictureInPictureElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentPictureInPictureElement {
    _detected: (),
}

impl DocumentPictureInPictureElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.pictureInPictureElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.pointerLockElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerLockElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentPointerLockElement {
    _detected: (),
}

impl DocumentPointerLockElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.pointerLockElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.customElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Document.customElementRegistry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentCustomElementRegistry {
    _detected: (),
}

impl DocumentCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.customElementRegistry")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.moveBefore`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentMoveBefore {
    _detected: (),
}

impl DocumentMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.moveBefore"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.createNSResolver`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.createNSResolver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentCreateNsResolver {
    _detected: (),
}

impl DocumentCreateNsResolver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.createNSResolver"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentFragment.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentFragment.moveBefore`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentFragmentMoveBefore {
    _detected: (),
}

impl DocumentFragmentMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "DocumentFragment.moveBefore")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.serializable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.serializable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootSerializable {
    _detected: (),
}

impl ShadowRootSerializable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ShadowRoot.serializable"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.clonable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.clonable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootClonable {
    _detected: (),
}

impl ShadowRootClonable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ShadowRoot.clonable"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.setHTML`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ShadowRoot.setHTML`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootSetHtml {
    _detected: (),
}

impl ShadowRootSetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ShadowRoot.setHTML"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.setHTMLUnsafe`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.setHTMLUnsafe`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ShadowRootSetHtmlUnsafe {
    _detected: (),
}

impl ShadowRootSetHtmlUnsafe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ShadowRoot.setHTMLUnsafe"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
