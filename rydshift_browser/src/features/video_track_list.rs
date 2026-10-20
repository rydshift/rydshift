//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{TextTrack, Window};

/// Proof that the scope has `VideoTrackList`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoTrackList {
    _detected: (),
}

impl VideoTrackList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoTrackList"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoTrack`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoTrack {
    _detected: (),
}

impl VideoTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VideoTrack"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoTrack.sourceBuffer`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.sourceBuffer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoTrackSourceBuffer {
    _detected: (),
}

impl VideoTrackSourceBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "VideoTrack.sourceBuffer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextTrack.inBandMetadataTrackDispatchType`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextTrack.inBandMetadataTrackDispatchType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TextTrackInBandMetadataTrackDispatchType {
    _detected: (),
}

impl TextTrackInBandMetadataTrackDispatchType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "TextTrack.inBandMetadataTrackDispatchType")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextTrack.sourceBuffer`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.TextTrack.sourceBuffer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TextTrackSourceBuffer {
    _detected: (),
}

impl TextTrackSourceBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "TextTrack.sourceBuffer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAreaElement.ping`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAreaElement.ping`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlAreaElementPing {
    _detected: (),
}

impl HtmlAreaElementPing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLAreaElement.ping"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAreaElement.hreflang`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.hreflang`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlAreaElementHreflang {
    _detected: (),
}

impl HtmlAreaElementHreflang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLAreaElement.hreflang"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAreaElement.type`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.type`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlAreaElementType {
    _detected: (),
}

impl HtmlAreaElementType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLAreaElement.type"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.alpha`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.alpha`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementAlpha {
    _detected: (),
}

impl HtmlInputElementAlpha {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLInputElement.alpha"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.colorSpace`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.colorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementColorSpace {
    _detected: (),
}

impl HtmlInputElementColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLInputElement.colorSpace")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.stepUp`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.stepUp`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementStepUp {
    _detected: (),
}

impl HtmlInputElementStepUp {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLInputElement.stepUp"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.stepDown`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.stepDown`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementStepDown {
    _detected: (),
}

impl HtmlInputElementStepDown {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLInputElement.stepDown"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.capture`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.capture`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementCapture {
    _detected: (),
}

impl HtmlInputElementCapture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLInputElement.capture"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.webkitdirectory`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitdirectory`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementWebkitdirectory {
    _detected: (),
}

impl HtmlInputElementWebkitdirectory {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLInputElement.webkitdirectory")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.webkitEntries`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.webkitEntries`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementWebkitEntries {
    _detected: (),
}

impl HtmlInputElementWebkitEntries {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLInputElement.webkitEntries")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.popoverTargetElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.popoverTargetElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementPopoverTargetElement {
    _detected: (),
}

impl HtmlInputElementPopoverTargetElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLInputElement.popoverTargetElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.popoverTargetAction`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.popoverTargetAction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlInputElementPopoverTargetAction {
    _detected: (),
}

impl HtmlInputElementPopoverTargetAction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLInputElement.popoverTargetAction")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
