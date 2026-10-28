// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Document.hasUnpartitionedCookieAccess`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasUnpartitionedCookieAccess`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentHasUnpartitionedCookieAccess {
    _detected: (),
}

impl DocumentHasUnpartitionedCookieAccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.hasUnpartitionedCookieAccess")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fragmentDirective`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fragmentDirective`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentFragmentDirective {
    _detected: (),
}

impl DocumentFragmentDirective {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.fragmentDirective")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.hasPrivateToken`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasPrivateToken`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentHasPrivateToken {
    _detected: (),
}

impl DocumentHasPrivateToken {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.hasPrivateToken")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.hasRedemptionRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasRedemptionRecord`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentHasRedemptionRecord {
    _detected: (),
}

impl DocumentHasRedemptionRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.hasRedemptionRecord")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.customElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Document.customElementRegistry`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentCustomElementRegistry {
    _detected: (),
}

impl DocumentCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.customElementRegistry")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fullscreenElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fullscreenElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentFullscreenElement {
    _detected: (),
}

impl DocumentFullscreenElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.fullscreenElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.pictureInPictureElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPictureInPictureElement {
    _detected: (),
}

impl DocumentPictureInPictureElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.pictureInPictureElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.pointerLockElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerLockElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentPointerLockElement {
    _detected: (),
}

impl DocumentPointerLockElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.pointerLockElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.moveBefore`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentMoveBefore {
    _detected: (),
}

impl DocumentMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.moveBefore"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.createNSResolver`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.createNSResolver`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentCreateNsResolver {
    _detected: (),
}

impl DocumentCreateNsResolver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.createNSResolver")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
