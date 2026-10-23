// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `FencedFrameConfig`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FencedFrameConfig`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FencedFrameConfig {
    _detected: (),
}

impl FencedFrameConfig {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FencedFrameConfig"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Fence`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Fence`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Fence {
    _detected: (),
}

impl Fence {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Fence"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.keepalive`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Request.keepalive`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestKeepalive {
    _detected: (),
}

impl RequestKeepalive {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.keepalive"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.isReloadNavigation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.isReloadNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestIsReloadNavigation {
    _detected: (),
}

impl RequestIsReloadNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.isReloadNavigation"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.isHistoryNavigation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.isHistoryNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestIsHistoryNavigation {
    _detected: (),
}

impl RequestIsHistoryNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Request.isHistoryNavigation")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.duplex`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.duplex`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestDuplex {
    _detected: (),
}

impl RequestDuplex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.duplex"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.targetAddressSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.targetAddressSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestTargetAddressSpace {
    _detected: (),
}

impl RequestTargetAddressSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.targetAddressSpace"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.body`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Request.body`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestBody {
    _detected: (),
}

impl RequestBody {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.body"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Request.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestBytes {
    _detected: (),
}

impl RequestBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.bytes"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.formData`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Request.formData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestFormData {
    _detected: (),
}

impl RequestFormData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.formData"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.textStream`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.textStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestTextStream {
    _detected: (),
}

impl RequestTextStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.textStream"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
