// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `DelegatedInkTrailPresenter`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.DelegatedInkTrailPresenter`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DelegatedInkTrailPresenter {
    _detected: (),
}

impl DelegatedInkTrailPresenter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "DelegatedInkTrailPresenter"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InputDeviceCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputDeviceCapabilities {
    _detected: (),
}

impl InputDeviceCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "InputDeviceCapabilities"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.scrollMargin`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IntersectionObserver.scrollMargin`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverScrollMargin {
    _detected: (),
}

impl IntersectionObserverScrollMargin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "IntersectionObserver.scrollMargin")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.delay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.delay`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverDelay {
    _detected: (),
}

impl IntersectionObserverDelay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "IntersectionObserver.delay"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserver.trackVisibility`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserver.trackVisibility`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverTrackVisibility {
    _detected: (),
}

impl IntersectionObserverTrackVisibility {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "IntersectionObserver.trackVisibility")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IntersectionObserverEntry.isVisible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserverEntry.isVisible`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverEntryIsVisible {
    _detected: (),
}

impl IntersectionObserverEntryIsVisible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::web(detect_member = "IntersectionObserverEntry.isVisible")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Scheduling`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Scheduling {
    _detected: (),
}

impl Scheduling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "Scheduling"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Profiler`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Profiler {
    _detected: (),
}

impl Profiler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "Profiler"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Keyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Keyboard {
    _detected: (),
}

impl Keyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "Keyboard"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Keyboard.getLayoutMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard.getLayoutMap`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardGetLayoutMap {
    _detected: (),
}

impl KeyboardGetLayoutMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_member = "Keyboard.getLayoutMap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardLayoutMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardLayoutMap {
    _detected: (),
}

impl KeyboardLayoutMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "KeyboardLayoutMap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint`).
#[cfg_attr(rydshift, rydshift::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LargestContentfulPaint {
    _detected: (),
}

impl LargestContentfulPaint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::web(detect_global = "LargestContentfulPaint"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
