//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `HTMLAnchorElement.attributionSourceId`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.attributionSourceId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlAnchorElementAttributionSourceId {
    _detected: (),
}

impl HtmlAnchorElementAttributionSourceId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLAnchorElement.attributionSourceId")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.fetchPriority`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.fetchPriority`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementFetchPriority {
    _detected: (),
}

impl HtmlImageElementFetchPriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLImageElement.fetchPriority")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.name`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.name`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementName {
    _detected: (),
}

impl HtmlImageElementName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLImageElement.name"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.lowsrc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.lowsrc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementLowsrc {
    _detected: (),
}

impl HtmlImageElementLowsrc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLImageElement.lowsrc"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.align`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.align`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementAlign {
    _detected: (),
}

impl HtmlImageElementAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLImageElement.align"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.hspace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.hspace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementHspace {
    _detected: (),
}

impl HtmlImageElementHspace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLImageElement.hspace"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.vspace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.vspace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementVspace {
    _detected: (),
}

impl HtmlImageElementVspace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLImageElement.vspace"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.longDesc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.longDesc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementLongDesc {
    _detected: (),
}

impl HtmlImageElementLongDesc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLImageElement.longDesc"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.border`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.border`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlImageElementBorder {
    _detected: (),
}

impl HtmlImageElementBorder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLImageElement.border"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLIFrameElement.allowFullscreen`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.allowFullscreen`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmliFrameElementAllowFullscreen {
    _detected: (),
}

impl HtmliFrameElementAllowFullscreen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLIFrameElement.allowFullscreen")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLIFrameElement.csp`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.csp`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmliFrameElementCsp {
    _detected: (),
}

impl HtmliFrameElementCsp {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLIFrameElement.csp"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLIFrameElement.credentialless`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.credentialless`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmliFrameElementCredentialless {
    _detected: (),
}

impl HtmliFrameElementCredentialless {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLIFrameElement.credentialless")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLIFrameElement.privateToken`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLIFrameElement.privateToken`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmliFrameElementPrivateToken {
    _detected: (),
}

impl HtmliFrameElementPrivateToken {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLIFrameElement.privateToken")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLEmbedElement.align`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLEmbedElement.align`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlEmbedElementAlign {
    _detected: (),
}

impl HtmlEmbedElementAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLEmbedElement.align"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.playsInline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.playsInline`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlVideoElementPlaysInline {
    _detected: (),
}

impl HtmlVideoElementPlaysInline {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLVideoElement.playsInline")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.requestPictureInPicture`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.requestPictureInPicture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlVideoElementRequestPictureInPicture {
    _detected: (),
}

impl HtmlVideoElementRequestPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLVideoElement.requestPictureInPicture")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.disablePictureInPicture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.disablePictureInPicture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlVideoElementDisablePictureInPicture {
    _detected: (),
}

impl HtmlVideoElementDisablePictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLVideoElement.disablePictureInPicture")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
