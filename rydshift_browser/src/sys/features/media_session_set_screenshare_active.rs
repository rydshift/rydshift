// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MediaSession.setScreenshareActive`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaSession.setScreenshareActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaSessionSetScreenshareActive {
    _detected: (),
}

impl MediaSessionSetScreenshareActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setScreenshareActive")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaMetadata`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaMetadata {
    _detected: (),
}

impl MediaMetadata {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaMetadata"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaMetadata.chapterInfo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaMetadata.chapterInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaMetadataChapterInfo {
    _detected: (),
}

impl MediaMetadataChapterInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaMetadata.chapterInfo"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ChapterInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ChapterInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ChapterInformation {
    _detected: (),
}

impl ChapterInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ChapterInformation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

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

/// Proof that the scope has `FontData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FontData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontData {
    _detected: (),
}

impl FontData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FontData"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LaunchParams`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchParams`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LaunchParams {
    _detected: (),
}

impl LaunchParams {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LaunchParams"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LaunchParams.targetURL`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchParams.targetURL`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LaunchParamsTargetUrl {
    _detected: (),
}

impl LaunchParamsTargetUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "LaunchParams.targetURL"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LaunchQueue`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LaunchQueue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LaunchQueue {
    _detected: (),
}

impl LaunchQueue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LaunchQueue"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_texture_norm16`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.EXT_texture_norm16`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtTextureNorm16 {
    _detected: (),
}

impl ExtTextureNorm16 {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EXT_texture_norm16"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRule {
    _detected: (),
}

impl CssFontFeatureValuesRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFontFeatureValuesRule"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
