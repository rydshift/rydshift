// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `LayoutShiftAttribution`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.LayoutShiftAttribution`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct LayoutShiftAttribution {
    _detected: (),
}

impl LayoutShiftAttribution {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "LayoutShiftAttribution"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FontData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FontData`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FontData {
    _detected: (),
}

impl FontData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "FontData"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTiming {
    _detected: (),
}

impl PerformanceLongAnimationFrameTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PerformanceLongAnimationFrameTiming")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming.paintTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.paintTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTimingPaintTime {
    _detected: (),
}

impl PerformanceLongAnimationFrameTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceLongAnimationFrameTiming.paintTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTimingPresentationTime {
    _detected: (),
}

impl PerformanceLongAnimationFrameTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceLongAnimationFrameTiming.presentationTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceScriptTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceScriptTiming {
    _detected: (),
}

impl PerformanceScriptTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PerformanceScriptTiming")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongTaskTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongTaskTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongTaskTiming {
    _detected: (),
}

impl PerformanceLongTaskTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PerformanceLongTaskTiming")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskAttributionTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TaskAttributionTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TaskAttributionTiming {
    _detected: (),
}

impl TaskAttributionTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "TaskAttributionTiming"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigatorManagedData`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorManagedData`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NavigatorManagedData {
    _detected: (),
}

impl NavigatorManagedData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "NavigatorManagedData"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeInstallPromptEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BeforeInstallPromptEvent {
    _detected: (),
}

impl BeforeInstallPromptEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BeforeInstallPromptEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeInstallPromptEvent.prompt`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent.prompt`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BeforeInstallPromptEventPrompt {
    _detected: (),
}

impl BeforeInstallPromptEventPrompt {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "BeforeInstallPromptEvent.prompt")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
