// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `TextFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextFormat {
    _detected: (),
}

impl TextFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TextFormat"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextFormatUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormatUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TextFormatUpdateEvent {
    _detected: (),
}

impl TextFormatUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TextFormatUpdateEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CharacterBoundsUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CharacterBoundsUpdateEvent {
    _detected: (),
}

impl CharacterBoundsUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CharacterBoundsUpdateEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RestrictionTarget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RestrictionTarget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RestrictionTarget {
    _detected: (),
}

impl RestrictionTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RestrictionTarget"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceElementTiming {
    _detected: (),
}

impl PerformanceElementTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceElementTiming"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming.paintTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceElementTimingPaintTime {
    _detected: (),
}

impl PerformanceElementTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceElementTiming.paintTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceElementTiming.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceElementTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceElementTimingPresentationTime {
    _detected: (),
}

impl PerformanceElementTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceElementTiming.presentationTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MediaKeys.getStatusForPolicy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.MediaKeys.getStatusForPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MediaKeysGetStatusForPolicy {
    _detected: (),
}

impl MediaKeysGetStatusForPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MediaKeys.getStatusForPolicy")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceEventTiming`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceEventTiming {
    _detected: (),
}

impl PerformanceEventTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceEventTiming"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceEventTiming.target`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.target`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceEventTimingTarget {
    _detected: (),
}

impl PerformanceEventTimingTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceEventTiming.target")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceEventTiming.interactionId`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.interactionId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceEventTimingInteractionId {
    _detected: (),
}

impl PerformanceEventTimingInteractionId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceEventTiming.interactionId")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
