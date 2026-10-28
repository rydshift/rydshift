// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLMarqueeElement.trueSpeed`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.trueSpeed`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementTrueSpeed {
    _detected: (),
}

impl HtmlMarqueeElementTrueSpeed {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "HTMLMarqueeElement.trueSpeed")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.vspace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.vspace`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementVspace {
    _detected: (),
}

impl HtmlMarqueeElementVspace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "HTMLMarqueeElement.vspace"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.width`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.width`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementWidth {
    _detected: (),
}

impl HtmlMarqueeElementWidth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "HTMLMarqueeElement.width"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameSetElement`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElement {
    _detected: (),
}

impl HtmlFrameSetElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "HTMLFrameSetElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement.ongamepadconnected`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElementOngamepadconnected {
    _detected: (),
}

impl HtmlFrameSetElementOngamepadconnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "HTMLFrameSetElement.ongamepadconnected")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement.ongamepaddisconnected`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElementOngamepaddisconnected {
    _detected: (),
}

impl HtmlFrameSetElementOngamepaddisconnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "HTMLFrameSetElement.ongamepaddisconnected")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement.onbeforeunload`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElementOnbeforeunload {
    _detected: (),
}

impl HtmlFrameSetElementOnbeforeunload {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "HTMLFrameSetElement.onbeforeunload")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement.onpagereveal`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElementOnpagereveal {
    _detected: (),
}

impl HtmlFrameSetElementOnpagereveal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "HTMLFrameSetElement.onpagereveal")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement.onpageswap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Window.pageswap_event`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElementOnpageswap {
    _detected: (),
}

impl HtmlFrameSetElementOnpageswap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "HTMLFrameSetElement.onpageswap")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameElement {
    _detected: (),
}

impl HtmlFrameElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "HTMLFrameElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
