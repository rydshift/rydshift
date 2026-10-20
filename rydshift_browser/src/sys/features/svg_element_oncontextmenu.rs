// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `SVGElement.oncontextmenu`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgElementOncontextmenu {
    _detected: (),
}

impl SvgElementOncontextmenu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGElement.oncontextmenu"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGElement.onkeypress`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgElementOnkeypress {
    _detected: (),
}

impl SvgElementOnkeypress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGElement.onkeypress"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGElement.onscrollend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgElementOnscrollend {
    _detected: (),
}

impl SvgElementOnscrollend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGElement.onscrollend"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGElement.onwheel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgElementOnwheel {
    _detected: (),
}

impl SvgElementOnwheel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGElement.onwheel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.getIntersectionList`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.getIntersectionList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgsvgElementGetIntersectionList {
    _detected: (),
}

impl SvgsvgElementGetIntersectionList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.getIntersectionList")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.getEnclosureList`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.getEnclosureList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgsvgElementGetEnclosureList {
    _detected: (),
}

impl SvgsvgElementGetEnclosureList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.getEnclosureList")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.checkIntersection`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.checkIntersection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgsvgElementCheckIntersection {
    _detected: (),
}

impl SvgsvgElementCheckIntersection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.checkIntersection")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.checkEnclosure`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.checkEnclosure`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgsvgElementCheckEnclosure {
    _detected: (),
}

impl SvgsvgElementCheckEnclosure {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.checkEnclosure")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.onbeforeunload`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.beforeunload_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgsvgElementOnbeforeunload {
    _detected: (),
}

impl SvgsvgElementOnbeforeunload {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.onbeforeunload")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.onpagereveal`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Window.pagereveal_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgsvgElementOnpagereveal {
    _detected: (),
}

impl SvgsvgElementOnpagereveal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGSVGElement.onpagereveal"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
