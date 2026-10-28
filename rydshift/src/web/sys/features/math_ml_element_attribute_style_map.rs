// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MathMLElement.attributeStyleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MathMLElement.attributeStyleMap`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementAttributeStyleMap {
    _detected: (),
}

impl MathMlElementAttributeStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.attributeStyleMap")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onanimationcancel`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animationcancel_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnanimationcancel {
    _detected: (),
}

impl MathMlElementOnanimationcancel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onanimationcancel")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onauxclick`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnauxclick {
    _detected: (),
}

impl MathMlElementOnauxclick {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onauxclick")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onbeforematch`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnbeforematch {
    _detected: (),
}

impl MathMlElementOnbeforematch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onbeforematch")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.oncontextmenu`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOncontextmenu {
    _detected: (),
}

impl MathMlElementOncontextmenu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.oncontextmenu")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onkeypress`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnkeypress {
    _detected: (),
}

impl MathMlElementOnkeypress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onkeypress")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onscrollend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnscrollend {
    _detected: (),
}

impl MathMlElementOnscrollend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onscrollend")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onwheel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnwheel {
    _detected: (),
}

impl MathMlElementOnwheel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "MathMLElement.onwheel"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onpointerrawupdate`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnpointerrawupdate {
    _detected: (),
}

impl MathMlElementOnpointerrawupdate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onpointerrawupdate")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onselectstart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Node.selectstart_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnselectstart {
    _detected: (),
}

impl MathMlElementOnselectstart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MathMLElement.onselectstart")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
