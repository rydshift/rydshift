// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `VideoPlaybackQuality.corruptedVideoFrames`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.VideoPlaybackQuality.corruptedVideoFrames`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VideoPlaybackQualityCorruptedVideoFrames {
    _detected: (),
}

impl VideoPlaybackQualityCorruptedVideoFrames {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "VideoPlaybackQuality.corruptedVideoFrames")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSource {
    _detected: (),
}

impl MediaSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaSource"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSourceHandle`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSourceHandle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceHandle {
    _detected: (),
}

impl MediaSourceHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaSourceHandle"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.readyState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.readyState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceReadyState {
    _detected: (),
}

impl MediaSourceReadyState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaSource.readyState"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.onsourceopen`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceopen_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceOnsourceopen {
    _detected: (),
}

impl MediaSourceOnsourceopen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaSource.onsourceopen"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.onsourceended`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceended_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceOnsourceended {
    _detected: (),
}

impl MediaSourceOnsourceended {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaSource.onsourceended"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.onsourceclose`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceclose_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceOnsourceclose {
    _detected: (),
}

impl MediaSourceOnsourceclose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaSource.onsourceclose"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.canConstructInDedicatedWorker`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSource.canConstructInDedicatedWorker_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceCanConstructInDedicatedWorker {
    _detected: (),
}

impl MediaSourceCanConstructInDedicatedWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "MediaSource.canConstructInDedicatedWorker")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.setLiveSeekableRange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.setLiveSeekableRange`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceSetLiveSeekableRange {
    _detected: (),
}

impl MediaSourceSetLiveSeekableRange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSource.setLiveSeekableRange")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSource.clearLiveSeekableRange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.clearLiveSeekableRange`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSourceClearLiveSeekableRange {
    _detected: (),
}

impl MediaSourceClearLiveSeekableRange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSource.clearLiveSeekableRange")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
