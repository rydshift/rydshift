// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XSLTProcessor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XsltProcessor {
    _detected: (),
}

impl XsltProcessor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "XSLTProcessor"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EditContext`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EditContext {
    _detected: (),
}

impl EditContext {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "EditContext"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextUpdateEvent {
    _detected: (),
}

impl TextUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "TextUpdateEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextFormat {
    _detected: (),
}

impl TextFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "TextFormat"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextFormatUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormatUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextFormatUpdateEvent {
    _detected: (),
}

impl TextFormatUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "TextFormatUpdateEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CharacterBoundsUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CharacterBoundsUpdateEvent {
    _detected: (),
}

impl CharacterBoundsUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "CharacterBoundsUpdateEvent")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RestrictionTarget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RestrictionTarget`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RestrictionTarget {
    _detected: (),
}

impl RestrictionTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "RestrictionTarget"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceElementTiming {
    _detected: (),
}

impl PerformanceElementTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "PerformanceElementTiming")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming.paintTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.paintTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceElementTimingPaintTime {
    _detected: (),
}

impl PerformanceElementTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceElementTiming.paintTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceElementTimingPresentationTime {
    _detected: (),
}

impl PerformanceElementTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "PerformanceElementTiming.presentationTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaKeys.getStatusForPolicy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaKeys.getStatusForPolicy`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaKeysGetStatusForPolicy {
    _detected: (),
}

impl MediaKeysGetStatusForPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "MediaKeys.getStatusForPolicy")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
