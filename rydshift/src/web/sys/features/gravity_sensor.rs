// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `GravitySensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GravitySensor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GravitySensor {
    _detected: (),
}

impl GravitySensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GravitySensor"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRAnchor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrAnchor {
    _detected: (),
}

impl XrAnchor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRAnchor"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRAnchorSet`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchorSet`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrAnchorSet {
    _detected: (),
}

impl XrAnchorSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XRAnchorSet"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AnimationTrigger`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.AnimationTrigger`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AnimationTrigger {
    _detected: (),
}

impl AnimationTrigger {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "AnimationTrigger"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioSession`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.AudioSession`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioSession {
    _detected: (),
}

impl AudioSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "AudioSession"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BackgroundFetchManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BackgroundFetchManager {
    _detected: (),
}

impl BackgroundFetchManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "BackgroundFetchManager"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BackgroundFetchRegistration`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRegistration`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BackgroundFetchRegistration {
    _detected: (),
}

impl BackgroundFetchRegistration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BackgroundFetchRegistration")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BackgroundFetchRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRecord`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BackgroundFetchRecord {
    _detected: (),
}

impl BackgroundFetchRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "BackgroundFetchRecord"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BackgroundFetchEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BackgroundFetchEvent {
    _detected: (),
}

impl BackgroundFetchEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "BackgroundFetchEvent"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BackgroundFetchUpdateUIEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchUpdateUIEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BackgroundFetchUpdateUiEvent {
    _detected: (),
}

impl BackgroundFetchUpdateUiEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BackgroundFetchUpdateUIEvent")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SyncManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SyncManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SyncManager {
    _detected: (),
}

impl SyncManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "SyncManager"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SyncEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SyncEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SyncEvent {
    _detected: (),
}

impl SyncEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "SyncEvent"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
