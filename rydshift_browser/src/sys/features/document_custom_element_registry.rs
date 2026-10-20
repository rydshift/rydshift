// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Document.customElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Document.customElementRegistry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentCustomElementRegistry {
    _detected: (),
}

impl DocumentCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.customElementRegistry")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.moveBefore`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentMoveBefore {
    _detected: (),
}

impl DocumentMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.moveBefore"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.createNSResolver`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.createNSResolver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentCreateNsResolver {
    _detected: (),
}

impl DocumentCreateNsResolver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.createNSResolver"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.onselectstart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOnselectstart {
    _detected: (),
}

impl DocumentOnselectstart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.onselectstart"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.onanimationcancel`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOnanimationcancel {
    _detected: (),
}

impl DocumentOnanimationcancel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.onanimationcancel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.onbeforexrselect`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.beforexrselect_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOnbeforexrselect {
    _detected: (),
}

impl DocumentOnbeforexrselect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.onbeforexrselect"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.onpointerrawupdate`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOnpointerrawupdate {
    _detected: (),
}

impl DocumentOnpointerrawupdate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.onpointerrawupdate")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ontouchstart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchstart_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOntouchstart {
    _detected: (),
}

impl DocumentOntouchstart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.ontouchstart"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ontouchend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchend_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOntouchend {
    _detected: (),
}

impl DocumentOntouchend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.ontouchend"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.ontouchmove`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.touchmove_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentOntouchmove {
    _detected: (),
}

impl DocumentOntouchmove {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.ontouchmove"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
