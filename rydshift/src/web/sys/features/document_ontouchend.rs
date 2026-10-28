// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Document.ontouchend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOntouchend {
    _detected: (),
}

impl DocumentOntouchend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.ontouchend"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ontouchmove`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOntouchmove {
    _detected: (),
}

impl DocumentOntouchmove {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.ontouchmove"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ontouchcancel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchcancel_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOntouchcancel {
    _detected: (),
}

impl DocumentOntouchcancel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.ontouchcancel"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.onbeforexrselect`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOnbeforexrselect {
    _detected: (),
}

impl DocumentOnbeforexrselect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.onbeforexrselect")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ariaNotify`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.ariaNotify`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentAriaNotify {
    _detected: (),
}

impl DocumentAriaNotify {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.ariaNotify"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `DocumentFragment.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.DocumentFragment.moveBefore`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentFragmentMoveBefore {
    _detected: (),
}

impl DocumentFragmentMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "DocumentFragment.moveBefore")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.serializable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.serializable`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootSerializable {
    _detected: (),
}

impl ShadowRootSerializable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ShadowRoot.serializable")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.clonable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.clonable`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootClonable {
    _detected: (),
}

impl ShadowRootClonable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ShadowRoot.clonable"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.setHTML`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ShadowRoot.setHTML`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootSetHtml {
    _detected: (),
}

impl ShadowRootSetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ShadowRoot.setHTML"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.setHTMLUnsafe`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.setHTMLUnsafe`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootSetHtmlUnsafe {
    _detected: (),
}

impl ShadowRootSetHtmlUnsafe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ShadowRoot.setHTMLUnsafe")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
