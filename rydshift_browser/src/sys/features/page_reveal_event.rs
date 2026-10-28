// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PageRevealEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PageRevealEvent {
    _detected: (),
}

impl PageRevealEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "PageRevealEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PageRevealEvent.viewTransition`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent.viewTransition`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PageRevealEventViewTransition {
    _detected: (),
}

impl PageRevealEventViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "PageRevealEvent.viewTransition")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeUnloadEvent.returnValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BeforeUnloadEvent.returnValue`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BeforeUnloadEventReturnValue {
    _detected: (),
}

impl BeforeUnloadEventReturnValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "BeforeUnloadEvent.returnValue")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotRestoredReasonDetails`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasonDetails`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotRestoredReasonDetails {
    _detected: (),
}

impl NotRestoredReasonDetails {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "NotRestoredReasonDetails"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NotRestoredReasons`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NotRestoredReasons`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotRestoredReasons {
    _detected: (),
}

impl NotRestoredReasons {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "NotRestoredReasons"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Sanitizer`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Sanitizer {
    _detected: (),
}

impl Sanitizer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "Sanitizer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer.allowProcessingInstruction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.allowProcessingInstruction`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SanitizerAllowProcessingInstruction {
    _detected: (),
}

impl SanitizerAllowProcessingInstruction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "Sanitizer.allowProcessingInstruction")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sanitizer.removeProcessingInstruction`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sanitizer.removeProcessingInstruction`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SanitizerRemoveProcessingInstruction {
    _detected: (),
}

impl SanitizerRemoveProcessingInstruction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "Sanitizer.removeProcessingInstruction")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.audioSession`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.Navigator.audioSession`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorAudioSession {
    _detected: (),
}

impl NavigatorAudioSession {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Navigator.audioSession"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.getAutoplayPolicy`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.getAutoplayPolicy`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGetAutoplayPolicy {
    _detected: (),
}

impl NavigatorGetAutoplayPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Navigator.getAutoplayPolicy"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.getBattery`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.getBattery`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorGetBattery {
    _detected: (),
}

impl NavigatorGetBattery {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Navigator.getBattery"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Navigator.bluetooth`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.bluetooth`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorBluetooth {
    _detected: (),
}

impl NavigatorBluetooth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Navigator.bluetooth"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
