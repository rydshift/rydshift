// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `IntersectionObserverEntry.isVisible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IntersectionObserverEntry.isVisible`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IntersectionObserverEntryIsVisible {
    _detected: (),
}

impl IntersectionObserverEntryIsVisible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "IntersectionObserverEntry.isVisible")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Scheduling`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Scheduling {
    _detected: (),
}

impl Scheduling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Scheduling"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Profiler`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Profiler`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Profiler {
    _detected: (),
}

impl Profiler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Profiler"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Keyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Keyboard {
    _detected: (),
}

impl Keyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Keyboard"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Keyboard.getLayoutMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Keyboard.getLayoutMap`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardGetLayoutMap {
    _detected: (),
}

impl KeyboardGetLayoutMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Keyboard.getLayoutMap"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KeyboardLayoutMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.KeyboardLayoutMap`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyboardLayoutMap {
    _detected: (),
}

impl KeyboardLayoutMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "KeyboardLayoutMap"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LargestContentfulPaint {
    _detected: (),
}

impl LargestContentfulPaint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "LargestContentfulPaint"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint.paintTime`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.LargestContentfulPaint.paintTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LargestContentfulPaintPaintTime {
    _detected: (),
}

impl LargestContentfulPaintPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "LargestContentfulPaint.paintTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LargestContentfulPaint.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LargestContentfulPaint.presentationTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LargestContentfulPaintPresentationTime {
    _detected: (),
}

impl LargestContentfulPaintPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "LargestContentfulPaint.presentationTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShift {
    _detected: (),
}

impl LayoutShift {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "LayoutShift"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `LayoutShift.sources`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShift.sources`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShiftSources {
    _detected: (),
}

impl LayoutShiftSources {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "LayoutShift.sources"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
