// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MediaMetadata`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaMetadata {
    _detected: (),
}

impl MediaMetadata {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "MediaMetadata"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaMetadata.chapterInfo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaMetadata.chapterInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaMetadataChapterInfo {
    _detected: (),
}

impl MediaMetadataChapterInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaMetadata.chapterInfo")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ChapterInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ChapterInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ChapterInformation {
    _detected: (),
}

impl ChapterInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ChapterInformation"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaRecorder.onerror`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.MediaRecorder.error_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaRecorderOnerror {
    _detected: (),
}

impl MediaRecorderOnerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "MediaRecorder.onerror"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaRecorder.audioBitrateMode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaRecorder.audioBitrateMode`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaRecorderAudioBitrateMode {
    _detected: (),
}

impl MediaRecorderAudioBitrateMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaRecorder.audioBitrateMode")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BlobEvent.timecode`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.BlobEvent.timecode`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BlobEventTimecode {
    _detected: (),
}

impl BlobEventTimecode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "BlobEvent.timecode"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLModelElement`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlModelElement {
    _detected: (),
}

impl HtmlModelElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "HTMLModelElement"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.criticalCHRestart`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.criticalCHRestart`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingCriticalChRestart {
    _detected: (),
}

impl PerformanceNavigationTimingCriticalChRestart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceNavigationTiming.criticalCHRestart")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.notRestoredReasons`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.notRestoredReasons`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingNotRestoredReasons {
    _detected: (),
}

impl PerformanceNavigationTimingNotRestoredReasons {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceNavigationTiming.notRestoredReasons")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.confidence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.confidence`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingConfidence {
    _detected: (),
}

impl PerformanceNavigationTimingConfidence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceNavigationTiming.confidence")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceNavigationTiming.activationStart`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceNavigationTiming.activationStart`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceNavigationTimingActivationStart {
    _detected: (),
}

impl PerformanceNavigationTimingActivationStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceNavigationTiming.activationStart")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
