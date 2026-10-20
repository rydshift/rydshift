// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PageSwapEvent.viewTransition`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent.viewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PageSwapEventViewTransition {
    _detected: (),
}

impl PageSwapEventViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PageSwapEvent.viewTransition")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PageRevealEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PageRevealEvent {
    _detected: (),
}

impl PageRevealEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PageRevealEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PageRevealEvent.viewTransition`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent.viewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PageRevealEventViewTransition {
    _detected: (),
}

impl PageRevealEventViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PageRevealEvent.viewTransition")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeUnloadEvent.returnValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BeforeUnloadEvent.returnValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BeforeUnloadEventReturnValue {
    _detected: (),
}

impl BeforeUnloadEventReturnValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BeforeUnloadEvent.returnValue")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotRestoredReasonDetails`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasonDetails`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotRestoredReasonDetails {
    _detected: (),
}

impl NotRestoredReasonDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NotRestoredReasonDetails"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotRestoredReasons`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotRestoredReasons {
    _detected: (),
}

impl NotRestoredReasons {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NotRestoredReasons"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Sanitizer {
    _detected: (),
}

impl Sanitizer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Sanitizer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer.allowProcessingInstruction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.allowProcessingInstruction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SanitizerAllowProcessingInstruction {
    _detected: (),
}

impl SanitizerAllowProcessingInstruction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Sanitizer.allowProcessingInstruction")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer.removeProcessingInstruction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.removeProcessingInstruction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SanitizerRemoveProcessingInstruction {
    _detected: (),
}

impl SanitizerRemoveProcessingInstruction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Sanitizer.removeProcessingInstruction")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.scheduling`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.scheduling`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorScheduling {
    _detected: (),
}

impl NavigatorScheduling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.scheduling"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.presentation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.presentation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorPresentation {
    _detected: (),
}

impl NavigatorPresentation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Navigator.presentation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
