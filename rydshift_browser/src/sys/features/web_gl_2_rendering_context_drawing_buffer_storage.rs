// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferStorage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferStorage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextDrawingBufferStorage {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferStorage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.drawingBufferStorage")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.texImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextTexImage2D {
    _detected: (),
}

impl WebGl2RenderingContextTexImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.texImage2D")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.texSubImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextTexSubImage2D {
    _detected: (),
}

impl WebGl2RenderingContextTexSubImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.texSubImage2D")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_multi_draw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglMultiDraw {
    _detected: (),
}

impl WebglMultiDraw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WEBGL_multi_draw"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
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

/// Proof that the scope has `Blob.textStream`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Blob.textStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BlobTextStream {
    _detected: (),
}

impl BlobTextStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Blob.textStream"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Blob.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Blob.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BlobBytes {
    _detected: (),
}

impl BlobBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Blob.bytes"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
