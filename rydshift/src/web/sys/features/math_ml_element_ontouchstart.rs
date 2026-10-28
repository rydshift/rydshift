// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MathMLElement.ontouchstart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOntouchstart {
    _detected: (),
}

impl MathMlElementOntouchstart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.ontouchstart")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.ontouchend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOntouchend {
    _detected: (),
}

impl MathMlElementOntouchend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.ontouchend")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.ontouchmove`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOntouchmove {
    _detected: (),
}

impl MathMlElementOntouchmove {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.ontouchmove")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.ontouchcancel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOntouchcancel {
    _detected: (),
}

impl MathMlElementOntouchcancel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.ontouchcancel")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onbeforexrselect`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnbeforexrselect {
    _detected: (),
}

impl MathMlElementOnbeforexrselect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onbeforexrselect")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.nonce`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MathMLElement.nonce`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementNonce {
    _detected: (),
}

impl MathMlElementNonce {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "MathMLElement.nonce"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoPlaybackQuality.corruptedVideoFrames`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.VideoPlaybackQuality.corruptedVideoFrames`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoPlaybackQualityCorruptedVideoFrames {
    _detected: (),
}

impl VideoPlaybackQualityCorruptedVideoFrames {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "VideoPlaybackQuality.corruptedVideoFrames")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSource {
    _detected: (),
}

impl MediaSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "MediaSource"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSourceHandle`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSourceHandle`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceHandle {
    _detected: (),
}

impl MediaSourceHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "MediaSourceHandle"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.readyState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.readyState`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceReadyState {
    _detected: (),
}

impl MediaSourceReadyState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "MediaSource.readyState"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
