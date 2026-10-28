// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Element.currentCSSZoom`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.currentCSSZoom`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementCurrentCssZoom {
    _detected: (),
}

impl ElementCurrentCssZoom {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Element.currentCSSZoom"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.elementTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.elementTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementElementTiming {
    _detected: (),
}

impl ElementElementTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Element.elementTiming"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.requestFullscreen`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestFullscreen`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementRequestFullscreen {
    _detected: (),
}

impl ElementRequestFullscreen {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.requestFullscreen")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.onfullscreenchange`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenchange_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementOnfullscreenchange {
    _detected: (),
}

impl ElementOnfullscreenchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.onfullscreenchange")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.onfullscreenerror`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.fullscreenerror_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementOnfullscreenerror {
    _detected: (),
}

impl ElementOnfullscreenerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.onfullscreenerror")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.setHTML`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.setHTML`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementSetHtml {
    _detected: (),
}

impl ElementSetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Element.setHTML"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.setHTMLUnsafe`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.setHTMLUnsafe`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementSetHtmlUnsafe {
    _detected: (),
}

impl ElementSetHtmlUnsafe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Element.setHTMLUnsafe"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.getHTML`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.getHTML`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementGetHtml {
    _detected: (),
}

impl ElementGetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Element.getHTML"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.requestPointerLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestPointerLock`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementRequestPointerLock {
    _detected: (),
}

impl ElementRequestPointerLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.requestPointerLock")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.moveBefore`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementMoveBefore {
    _detected: (),
}

impl ElementMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Element.moveBefore"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
