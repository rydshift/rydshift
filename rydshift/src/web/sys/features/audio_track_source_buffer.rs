// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `AudioTrack.sourceBuffer`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack.sourceBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioTrackSourceBuffer {
    _detected: (),
}

impl AudioTrackSourceBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "AudioTrack.sourceBuffer")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoTrackList`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrackList`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoTrackList {
    _detected: (),
}

impl VideoTrackList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "VideoTrackList"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoTrack`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoTrack {
    _detected: (),
}

impl VideoTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "VideoTrack"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoTrack.sourceBuffer`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.VideoTrack.sourceBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoTrackSourceBuffer {
    _detected: (),
}

impl VideoTrackSourceBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "VideoTrack.sourceBuffer")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextTrack.inBandMetadataTrackDispatchType`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextTrack.inBandMetadataTrackDispatchType`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextTrackInBandMetadataTrackDispatchType {
    _detected: (),
}

impl TextTrackInBandMetadataTrackDispatchType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "TextTrack.inBandMetadataTrackDispatchType")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextTrack.sourceBuffer`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.TextTrack.sourceBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextTrackSourceBuffer {
    _detected: (),
}

impl TextTrackSourceBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "TextTrack.sourceBuffer"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAreaElement.ping`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAreaElement.ping`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlAreaElementPing {
    _detected: (),
}

impl HtmlAreaElementPing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HTMLAreaElement.ping"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAreaElement.hreflang`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.hreflang`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlAreaElementHreflang {
    _detected: (),
}

impl HtmlAreaElementHreflang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLAreaElement.hreflang")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAreaElement.type`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.HTMLAreaElement.type`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlAreaElementType {
    _detected: (),
}

impl HtmlAreaElementType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HTMLAreaElement.type"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.alpha`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.alpha`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlInputElementAlpha {
    _detected: (),
}

impl HtmlInputElementAlpha {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HTMLInputElement.alpha"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.colorSpace`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.colorSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlInputElementColorSpace {
    _detected: (),
}

impl HtmlInputElementColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLInputElement.colorSpace")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLInputElement.stepUp`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.stepUp`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlInputElementStepUp {
    _detected: (),
}

impl HtmlInputElementStepUp {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLInputElement.stepUp")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
