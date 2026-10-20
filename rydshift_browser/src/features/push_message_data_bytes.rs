//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Blob, File, Global, PushEvent, PushMessageData, Window, WorkerGlobalScope};

/// Proof that the scope has `PushMessageData.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushMessageData.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PushMessageDataBytes {
    _detected: (),
}

impl PushMessageDataBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PushMessageData.bytes"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushEvent.notification`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.PushEvent.notification`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PushEventNotification {
    _detected: (),
}

impl PushEventNotification {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PushEvent.notification"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushSubscriptionChangeEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PushSubscriptionChangeEvent {
    _detected: (),
}

impl PushSubscriptionChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PushSubscriptionChangeEvent")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Blob.textStream`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Blob.textStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BlobTextStream {
    _detected: (),
}

impl BlobTextStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Blob.textStream"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Blob.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Blob.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BlobBytes {
    _detected: (),
}

impl BlobBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Blob.bytes"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `File.webkitRelativePath`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.File.webkitRelativePath`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FileWebkitRelativePath {
    _detected: (),
}

impl FileWebkitRelativePath {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "File.webkitRelativePath"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSystem`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSystem {
    _detected: (),
}

impl XrSystem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRSystem"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSession {
    _detected: (),
}

impl XrSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRSession"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.enabledFeatures`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.enabledFeatures`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionEnabledFeatures {
    _detected: (),
}

impl XrSessionEnabledFeatures {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.enabledFeatures"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.requestHitTestSource`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestHitTestSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionRequestHitTestSource {
    _detected: (),
}

impl XrSessionRequestHitTestSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.requestHitTestSource")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.requestHitTestSourceForTransientInput`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestHitTestSourceForTransientInput`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionRequestHitTestSourceForTransientInput {
    _detected: (),
}

impl XrSessionRequestHitTestSourceForTransientInput {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.requestHitTestSourceForTransientInput")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.domOverlayState`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.domOverlayState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionDomOverlayState {
    _detected: (),
}

impl XrSessionDomOverlayState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.domOverlayState"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthUsage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthUsage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionDepthUsage {
    _detected: (),
}

impl XrSessionDepthUsage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.depthUsage"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthDataFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthDataFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionDepthDataFormat {
    _detected: (),
}

impl XrSessionDepthDataFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.depthDataFormat"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthType`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionDepthType {
    _detected: (),
}

impl XrSessionDepthType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.depthType"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.depthActive`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.depthActive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionDepthActive {
    _detected: (),
}

impl XrSessionDepthActive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "XRSession.depthActive"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRSession.pauseDepthSensing`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.pauseDepthSensing`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrSessionPauseDepthSensing {
    _detected: (),
}

impl XrSessionPauseDepthSensing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XRSession.pauseDepthSensing")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
