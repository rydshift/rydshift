// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PresentationConnection.onclose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionOnclose {
    _detected: (),
}

impl PresentationConnectionOnclose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PresentationConnection.onclose")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.onterminate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionOnterminate {
    _detected: (),
}

impl PresentationConnectionOnterminate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PresentationConnection.onterminate")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionCloseEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionCloseEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionCloseEvent {
    _detected: (),
}

impl PresentationConnectionCloseEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PresentationConnectionCloseEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionList`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PresentationConnectionList {
    _detected: (),
}

impl PresentationConnectionList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationConnectionList"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LanguageModel`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LanguageModel {
    _detected: (),
}

impl LanguageModel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "LanguageModel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushManager.supportedContentEncodings`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushManager.supportedContentEncodings_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PushManagerSupportedContentEncodings {
    _detected: (),
}

impl PushManagerSupportedContentEncodings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PushManager.supportedContentEncodings")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushSubscriptionOptions.userVisibleOnly`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionOptions.userVisibleOnly`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PushSubscriptionOptionsUserVisibleOnly {
    _detected: (),
}

impl PushSubscriptionOptionsUserVisibleOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PushSubscriptionOptions.userVisibleOnly")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushMessageData.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushMessageData.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PushMessageDataBytes {
    _detected: (),
}

impl PushMessageDataBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PushMessageData.bytes"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushEvent.notification`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.PushEvent.notification`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PushEventNotification {
    _detected: (),
}

impl PushEventNotification {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PushEvent.notification"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushSubscriptionChangeEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PushSubscriptionChangeEvent {
    _detected: (),
}

impl PushSubscriptionChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PushSubscriptionChangeEvent")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCamera`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCamera`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrCamera {
    _detected: (),
}

impl XrCamera {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCamera"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
