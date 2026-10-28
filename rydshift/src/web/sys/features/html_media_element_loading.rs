// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLMediaElement.loading`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMediaElement.loading`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementLoading {
    _detected: (),
}

impl HtmlMediaElementLoading {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.loading")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.audioTracks`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.audioTracks`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementAudioTracks {
    _detected: (),
}

impl HtmlMediaElementAudioTracks {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.audioTracks")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.videoTracks`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.videoTracks`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementVideoTracks {
    _detected: (),
}

impl HtmlMediaElementVideoTracks {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.videoTracks")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.sinkId`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.sinkId`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementSinkId {
    _detected: (),
}

impl HtmlMediaElementSinkId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.sinkId")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.setSinkId`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.setSinkId`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementSetSinkId {
    _detected: (),
}

impl HtmlMediaElementSetSinkId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.setSinkId")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.onwaitingforkey`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.waitingforkey_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementOnwaitingforkey {
    _detected: (),
}

impl HtmlMediaElementOnwaitingforkey {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.onwaitingforkey")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.captureStream`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLMediaElement.captureStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementCaptureStream {
    _detected: (),
}

impl HtmlMediaElementCaptureStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.captureStream")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.remote`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.remote`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementRemote {
    _detected: (),
}

impl HtmlMediaElementRemote {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.remote")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.disableRemotePlayback`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.disableRemotePlayback`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementDisableRemotePlayback {
    _detected: (),
}

impl HtmlMediaElementDisableRemotePlayback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.disableRemotePlayback")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioTrackList`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrackList`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioTrackList {
    _detected: (),
}

impl AudioTrackList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "AudioTrackList"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioTrack`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioTrack`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioTrack {
    _detected: (),
}

impl AudioTrack {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "AudioTrack"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
