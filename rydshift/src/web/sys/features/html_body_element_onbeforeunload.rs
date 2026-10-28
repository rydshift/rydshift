// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLBodyElement.onbeforeunload`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlBodyElementOnbeforeunload {
    _detected: (),
}

impl HtmlBodyElementOnbeforeunload {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLBodyElement.onbeforeunload")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLBodyElement.onpagereveal`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlBodyElementOnpagereveal {
    _detected: (),
}

impl HtmlBodyElementOnpagereveal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLBodyElement.onpagereveal")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLBodyElement.onpageswap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlBodyElementOnpageswap {
    _detected: (),
}

impl HtmlBodyElementOnpageswap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLBodyElement.onpageswap")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLHRElement.color`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.color`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlhrElementColor {
    _detected: (),
}

impl HtmlhrElementColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HTMLHRElement.color"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAnchorElement.ping`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.ping`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlAnchorElementPing {
    _detected: (),
}

impl HtmlAnchorElementPing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HTMLAnchorElement.ping"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAnchorElement.attributionSourceId`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.attributionSourceId`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlAnchorElementAttributionSourceId {
    _detected: (),
}

impl HtmlAnchorElementAttributionSourceId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLAnchorElement.attributionSourceId")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.fetchPriority`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.fetchPriority`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlImageElementFetchPriority {
    _detected: (),
}

impl HtmlImageElementFetchPriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLImageElement.fetchPriority")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.name`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.name`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlImageElementName {
    _detected: (),
}

impl HtmlImageElementName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HTMLImageElement.name"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.lowsrc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.lowsrc`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlImageElementLowsrc {
    _detected: (),
}

impl HtmlImageElementLowsrc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLImageElement.lowsrc")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLImageElement.align`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.align`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlImageElementAlign {
    _detected: (),
}

impl HtmlImageElementAlign {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "HTMLImageElement.align"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
