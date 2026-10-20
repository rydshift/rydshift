// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Document.captureEvents`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.captureEvents`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentCaptureEvents {
    _detected: (),
}

impl DocumentCaptureEvents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.captureEvents"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.releaseEvents`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.releaseEvents`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentReleaseEvents {
    _detected: (),
}

impl DocumentReleaseEvents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.releaseEvents"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.all`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.all`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentAll {
    _detected: (),
}

impl DocumentAll {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.all"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.hasPrivateToken`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasPrivateToken`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentHasPrivateToken {
    _detected: (),
}

impl DocumentHasPrivateToken {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.hasPrivateToken"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.hasRedemptionRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasRedemptionRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentHasRedemptionRecord {
    _detected: (),
}

impl DocumentHasRedemptionRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.hasRedemptionRecord")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.caretPositionFromPoint`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.caretPositionFromPoint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentCaretPositionFromPoint {
    _detected: (),
}

impl DocumentCaretPositionFromPoint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.caretPositionFromPoint")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ariaNotify`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.ariaNotify`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentAriaNotify {
    _detected: (),
}

impl DocumentAriaNotify {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.ariaNotify"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fullscreenElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentFullscreenElement {
    _detected: (),
}

impl DocumentFullscreenElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.fullscreenElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.pictureInPictureElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPictureInPictureElement {
    _detected: (),
}

impl DocumentPictureInPictureElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.pictureInPictureElement")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.pointerLockElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerLockElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPointerLockElement {
    _detected: (),
}

impl DocumentPointerLockElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.pointerLockElement")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
