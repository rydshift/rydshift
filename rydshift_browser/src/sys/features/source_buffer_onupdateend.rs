// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `SourceBuffer.onupdateend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updateend_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferOnupdateend {
    _detected: (),
}

impl SourceBufferOnupdateend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "SourceBuffer.onupdateend"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.onerror`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.error_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferOnerror {
    _detected: (),
}

impl SourceBufferOnerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "SourceBuffer.onerror"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.onabort`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.abort_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferOnabort {
    _detected: (),
}

impl SourceBufferOnabort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "SourceBuffer.onabort"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.appendBuffer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.appendBuffer`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferAppendBuffer {
    _detected: (),
}

impl SourceBufferAppendBuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "SourceBuffer.appendBuffer"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.changeType`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.changeType`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferChangeType {
    _detected: (),
}

impl SourceBufferChangeType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "SourceBuffer.changeType"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBuffer.remove`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.remove`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferRemove {
    _detected: (),
}

impl SourceBufferRemove {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "SourceBuffer.remove"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBufferList`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferList {
    _detected: (),
}

impl SourceBufferList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "SourceBufferList"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBufferList.length`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.length`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferListLength {
    _detected: (),
}

impl SourceBufferListLength {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "SourceBufferList.length"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBufferList.onaddsourcebuffer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.addsourcebuffer_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferListOnaddsourcebuffer {
    _detected: (),
}

impl SourceBufferListOnaddsourcebuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "SourceBufferList.onaddsourcebuffer")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SourceBufferList.onremovesourcebuffer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.removesourcebuffer_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SourceBufferListOnremovesourcebuffer {
    _detected: (),
}

impl SourceBufferListOnremovesourcebuffer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "SourceBufferList.onremovesourcebuffer")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
