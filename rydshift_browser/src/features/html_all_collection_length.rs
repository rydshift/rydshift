//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `HTMLAllCollection.length`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection.length`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlAllCollectionLength {
    _detected: (),
}

impl HtmlAllCollectionLength {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLAllCollection.length"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.accessKeyLabel`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.accessKeyLabel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementAccessKeyLabel {
    _detected: (),
}

impl HtmlElementAccessKeyLabel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.accessKeyLabel"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.writingSuggestions`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLElement.writingSuggestions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementWritingSuggestions {
    _detected: (),
}

impl HtmlElementWritingSuggestions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLElement.writingSuggestions")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.autocapitalize`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocapitalize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementAutocapitalize {
    _detected: (),
}

impl HtmlElementAutocapitalize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.autocapitalize"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.autocorrect`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.autocorrect`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementAutocorrect {
    _detected: (),
}

impl HtmlElementAutocorrect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.autocorrect"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.showPopover`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.showPopover`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementShowPopover {
    _detected: (),
}

impl HtmlElementShowPopover {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.showPopover"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.hidePopover`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.hidePopover`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementHidePopover {
    _detected: (),
}

impl HtmlElementHidePopover {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.hidePopover"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.togglePopover`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.togglePopover`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementTogglePopover {
    _detected: (),
}

impl HtmlElementTogglePopover {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.togglePopover"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.popover`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.popover`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementPopover {
    _detected: (),
}

impl HtmlElementPopover {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.popover"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.editContext`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLElement.editContext`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementEditContext {
    _detected: (),
}

impl HtmlElementEditContext {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLElement.editContext"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.attributeStyleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLElement.attributeStyleMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementAttributeStyleMap {
    _detected: (),
}

impl HtmlElementAttributeStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLElement.attributeStyleMap")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.virtualKeyboardPolicy`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLElement.virtualKeyboardPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlElementVirtualKeyboardPolicy {
    _detected: (),
}

impl HtmlElementVirtualKeyboardPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLElement.virtualKeyboardPolicy")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLLinkElement.blocking`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.blocking`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlLinkElementBlocking {
    _detected: (),
}

impl HtmlLinkElementBlocking {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLLinkElement.blocking"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLLinkElement.fetchPriority`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.fetchPriority`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlLinkElementFetchPriority {
    _detected: (),
}

impl HtmlLinkElementFetchPriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLLinkElement.fetchPriority")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLStyleElement.blocking`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLStyleElement.blocking`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlStyleElementBlocking {
    _detected: (),
}

impl HtmlStyleElementBlocking {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLStyleElement.blocking"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLHRElement.color`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.color`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlhrElementColor {
    _detected: (),
}

impl HtmlhrElementColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLHRElement.color"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAnchorElement.ping`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.ping`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlAnchorElementPing {
    _detected: (),
}

impl HtmlAnchorElementPing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLAnchorElement.ping"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
