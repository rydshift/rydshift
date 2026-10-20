// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `WorkerNavigator.userAgentData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.userAgentData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WorkerNavigatorUserAgentData {
    _detected: (),
}

impl WorkerNavigatorUserAgentData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WorkerNavigator.userAgentData")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageEvent.initStorageEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.StorageEvent.initStorageEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StorageEventInitStorageEvent {
    _detected: (),
}

impl StorageEventInitStorageEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "StorageEvent.initStorageEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElement {
    _detected: (),
}

impl HtmlMarqueeElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLMarqueeElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.behavior`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.behavior`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementBehavior {
    _detected: (),
}

impl HtmlMarqueeElementBehavior {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLMarqueeElement.behavior")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.bgColor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.bgColor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementBgColor {
    _detected: (),
}

impl HtmlMarqueeElementBgColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLMarqueeElement.bgColor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.direction`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.direction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementDirection {
    _detected: (),
}

impl HtmlMarqueeElementDirection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLMarqueeElement.direction")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.height`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.height`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementHeight {
    _detected: (),
}

impl HtmlMarqueeElementHeight {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLMarqueeElement.height"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.hspace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.hspace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementHspace {
    _detected: (),
}

impl HtmlMarqueeElementHspace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLMarqueeElement.hspace"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.loop`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.loop`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementLoop {
    _detected: (),
}

impl HtmlMarqueeElementLoop {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLMarqueeElement.loop"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.scrollAmount`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.scrollAmount`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementScrollAmount {
    _detected: (),
}

impl HtmlMarqueeElementScrollAmount {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLMarqueeElement.scrollAmount")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
