//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{
    GeolocationCoordinates, GeolocationPosition, Screen, VideoPlaybackQuality, Window,
};

/// Proof that the scope has `SnapEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SnapEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SnapEvent {
    _detected: (),
}

impl SnapEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SnapEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GeolocationPosition.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationPosition.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GeolocationPositionToJson {
    _detected: (),
}

impl GeolocationPositionToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "GeolocationPosition.toJSON"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GeolocationCoordinates.toJSON`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GeolocationCoordinates.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct GeolocationCoordinatesToJson {
    _detected: (),
}

impl GeolocationCoordinatesToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GeolocationCoordinates.toJSON")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Screen.isExtended`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Screen.isExtended`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ScreenIsExtended {
    _detected: (),
}

impl ScreenIsExtended {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Screen.isExtended"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaretPosition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaretPosition {
    _detected: (),
}

impl CaretPosition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CaretPosition"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CaretPosition.getClientRect`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition.getClientRect`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CaretPositionGetClientRect {
    _detected: (),
}

impl CaretPositionGetClientRect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CaretPosition.getClientRect")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PermissionsPolicy`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PermissionsPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PermissionsPolicy {
    _detected: (),
}

impl PermissionsPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PermissionsPolicy"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaSession {
    _detected: (),
}

impl MediaSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaSession"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setPositionState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.setPositionState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaSessionSetPositionState {
    _detected: (),
}

impl MediaSessionSetPositionState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setPositionState")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setMicrophoneActive`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setMicrophoneActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaSessionSetMicrophoneActive {
    _detected: (),
}

impl MediaSessionSetMicrophoneActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setMicrophoneActive")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setCameraActive`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setCameraActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaSessionSetCameraActive {
    _detected: (),
}

impl MediaSessionSetCameraActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setCameraActive")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaSession.setScreenshareActive`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaSession.setScreenshareActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaSessionSetScreenshareActive {
    _detected: (),
}

impl MediaSessionSetScreenshareActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaSession.setScreenshareActive")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaMetadata`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaMetadata {
    _detected: (),
}

impl MediaMetadata {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "MediaMetadata"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaMetadata.chapterInfo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.MediaMetadata.chapterInfo`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MediaMetadataChapterInfo {
    _detected: (),
}

impl MediaMetadataChapterInfo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MediaMetadata.chapterInfo"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ChapterInformation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ChapterInformation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ChapterInformation {
    _detected: (),
}

impl ChapterInformation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ChapterInformation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VideoPlaybackQuality.corruptedVideoFrames`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.VideoPlaybackQuality.corruptedVideoFrames`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VideoPlaybackQualityCorruptedVideoFrames {
    _detected: (),
}

impl VideoPlaybackQualityCorruptedVideoFrames {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "VideoPlaybackQuality.corruptedVideoFrames")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FontData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FontData {
    _detected: (),
}

impl FontData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FontData"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
