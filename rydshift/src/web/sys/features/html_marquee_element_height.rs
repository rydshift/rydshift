// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLMarqueeElement.height`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.height`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementHeight {
    _detected: (),
}

impl HtmlMarqueeElementHeight {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.height")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.hspace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.hspace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementHspace {
    _detected: (),
}

impl HtmlMarqueeElementHspace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.hspace")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.loop`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.loop`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementLoop {
    _detected: (),
}

impl HtmlMarqueeElementLoop {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.loop")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.scrollAmount`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.scrollAmount`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementScrollAmount {
    _detected: (),
}

impl HtmlMarqueeElementScrollAmount {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.scrollAmount")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.scrollDelay`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.scrollDelay`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementScrollDelay {
    _detected: (),
}

impl HtmlMarqueeElementScrollDelay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.scrollDelay")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.trueSpeed`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.trueSpeed`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementTrueSpeed {
    _detected: (),
}

impl HtmlMarqueeElementTrueSpeed {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.trueSpeed")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.vspace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.vspace`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementVspace {
    _detected: (),
}

impl HtmlMarqueeElementVspace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.vspace")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMarqueeElement.width`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.width`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMarqueeElementWidth {
    _detected: (),
}

impl HtmlMarqueeElementWidth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMarqueeElement.width")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameSetElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElement {
    _detected: (),
}

impl HtmlFrameSetElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "HTMLFrameSetElement"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFrameSetElement.ongamepadconnected`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFrameSetElementOngamepadconnected {
    _detected: (),
}

impl HtmlFrameSetElementOngamepadconnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLFrameSetElement.ongamepadconnected")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
