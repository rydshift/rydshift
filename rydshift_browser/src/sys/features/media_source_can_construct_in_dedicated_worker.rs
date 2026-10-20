// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// Proof that the scope has `SourceBuffer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBuffer {
    _detected: (),
}

impl SourceBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SourceBuffer"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.mode`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.mode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferMode {
    _detected: (),
}

impl SourceBufferMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SourceBuffer.mode"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.updating`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updating`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferUpdating {
    _detected: (),
}

impl SourceBufferUpdating {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SourceBuffer.updating"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.buffered`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.buffered`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferBuffered {
    _detected: (),
}

impl SourceBufferBuffered {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SourceBuffer.buffered"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.timestampOffset`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.timestampOffset`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferTimestampOffset {
    _detected: (),
}

impl SourceBufferTimestampOffset {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SourceBuffer.timestampOffset")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.audioTracks`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.audioTracks`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferAudioTracks {
    _detected: (),
}

impl SourceBufferAudioTracks {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SourceBuffer.audioTracks"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.videoTracks`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.videoTracks`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferVideoTracks {
    _detected: (),
}

impl SourceBufferVideoTracks {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SourceBuffer.videoTracks"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.textTracks`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.SourceBuffer.textTracks`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferTextTracks {
    _detected: (),
}

impl SourceBufferTextTracks {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SourceBuffer.textTracks"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
