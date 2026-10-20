// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `MathMLElement.onauxclick`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnauxclick {
    _detected: (),
}

impl MathMlElementOnauxclick {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MathMLElement.onauxclick"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onbeforematch`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnbeforematch {
    _detected: (),
}

impl MathMlElementOnbeforematch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MathMLElement.onbeforematch")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.oncontextmenu`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOncontextmenu {
    _detected: (),
}

impl MathMlElementOncontextmenu {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MathMLElement.oncontextmenu")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onkeypress`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnkeypress {
    _detected: (),
}

impl MathMlElementOnkeypress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MathMLElement.onkeypress"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onscrollend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.scrollend_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnscrollend {
    _detected: (),
}

impl MathMlElementOnscrollend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MathMLElement.onscrollend"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.onwheel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.wheel_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementOnwheel {
    _detected: (),
}

impl MathMlElementOnwheel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MathMLElement.onwheel"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.nonce`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MathMLElement.nonce`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MathMlElementNonce {
    _detected: (),
}

impl MathMlElementNonce {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MathMLElement.nonce"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.deliveryType`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.deliveryType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingDeliveryType {
    _detected: (),
}

impl PerformanceResourceTimingDeliveryType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.deliveryType")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.finalResponseHeadersStart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.finalResponseHeadersStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingFinalResponseHeadersStart {
    _detected: (),
}

impl PerformanceResourceTimingFinalResponseHeadersStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.finalResponseHeadersStart")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.firstInterimResponseStart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.firstInterimResponseStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceResourceTimingFirstInterimResponseStart {
    _detected: (),
}

impl PerformanceResourceTimingFirstInterimResponseStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.firstInterimResponseStart")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
