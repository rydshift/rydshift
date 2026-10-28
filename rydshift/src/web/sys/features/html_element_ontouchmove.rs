// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLElement.ontouchmove`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementOntouchmove {
    _detected: (),
}

impl HtmlElementOntouchmove {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLElement.ontouchmove")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.ontouchcancel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementOntouchcancel {
    _detected: (),
}

impl HtmlElementOntouchcancel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLElement.ontouchcancel")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.onbeforexrselect`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementOnbeforexrselect {
    _detected: (),
}

impl HtmlElementOnbeforexrselect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLElement.onbeforexrselect")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLElement.virtualKeyboardPolicy`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLElement.virtualKeyboardPolicy`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlElementVirtualKeyboardPolicy {
    _detected: (),
}

impl HtmlElementVirtualKeyboardPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLElement.virtualKeyboardPolicy")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLLinkElement.blocking`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.blocking`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlLinkElementBlocking {
    _detected: (),
}

impl HtmlLinkElementBlocking {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLLinkElement.blocking")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLLinkElement.fetchPriority`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLinkElement.fetchPriority`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlLinkElementFetchPriority {
    _detected: (),
}

impl HtmlLinkElementFetchPriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLLinkElement.fetchPriority")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLStyleElement.blocking`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLStyleElement.blocking`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlStyleElementBlocking {
    _detected: (),
}

impl HtmlStyleElementBlocking {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLStyleElement.blocking")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLBodyElement.onorientationchange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLBodyElement.orientationchange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlBodyElementOnorientationchange {
    _detected: (),
}

impl HtmlBodyElementOnorientationchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLBodyElement.onorientationchange")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLBodyElement.ongamepadconnected`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlBodyElementOngamepadconnected {
    _detected: (),
}

impl HtmlBodyElementOngamepadconnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLBodyElement.ongamepadconnected")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLBodyElement.ongamepaddisconnected`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlBodyElementOngamepaddisconnected {
    _detected: (),
}

impl HtmlBodyElementOngamepaddisconnected {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLBodyElement.ongamepaddisconnected")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
