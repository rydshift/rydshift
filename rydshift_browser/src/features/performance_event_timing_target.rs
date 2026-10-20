//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, PerformanceEventTiming, Window, WorkerGlobalScope};

/// Proof that the scope has `PerformanceEventTiming.target`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.target`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceEventTimingTarget {
    _detected: (),
}

impl PerformanceEventTimingTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceEventTiming.target")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceEventTiming.interactionId`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceEventTiming.interactionId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceEventTimingInteractionId {
    _detected: (),
}

impl PerformanceEventTimingInteractionId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceEventTiming.interactionId")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EventCounts`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EventCounts`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EventCounts {
    _detected: (),
}

impl EventCounts {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EventCounts"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IdleDetector`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IdleDetector {
    _detected: (),
}

impl IdleDetector {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "IdleDetector"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStartingStyleRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStartingStyleRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssStartingStyleRule {
    _detected: (),
}

impl CssStartingStyleRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSStartingStyleRule"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRCamera`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCamera`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrCamera {
    _detected: (),
}

impl XrCamera {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRCamera"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CookieStore`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieStore`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CookieStore {
    _detected: (),
}

impl CookieStore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CookieStore"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CookieStoreManager`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CookieStoreManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CookieStoreManager {
    _detected: (),
}

impl CookieStoreManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CookieStoreManager"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CookieChangeEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CookieChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CookieChangeEvent {
    _detected: (),
}

impl CookieChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CookieChangeEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ExtendableCookieChangeEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ExtendableCookieChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ExtendableCookieChangeEvent {
    _detected: (),
}

impl ExtendableCookieChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "ExtendableCookieChangeEvent")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleSheet.rules`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.rules`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssStyleSheetRules {
    _detected: (),
}

impl CssStyleSheetRules {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleSheet.rules"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleSheet.addRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.addRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssStyleSheetAddRule {
    _detected: (),
}

impl CssStyleSheetAddRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleSheet.addRule"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleSheet.removeRule`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.removeRule`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssStyleSheetRemoveRule {
    _detected: (),
}

impl CssStyleSheetRemoveRule {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleSheet.removeRule"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSStyleRule.styleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleRule.styleMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssStyleRuleStyleMap {
    _detected: (),
}

impl CssStyleRuleStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSStyleRule.styleMap"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSImportRule.supportsText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSImportRule.supportsText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssImportRuleSupportsText {
    _detected: (),
}

impl CssImportRuleSupportsText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "CSSImportRule.supportsText"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPageDescriptors`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPageDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPageDescriptors {
    _detected: (),
}

impl CssPageDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPageDescriptors"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPageDescriptors.page-orientation`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSPageDescriptors.page-orientation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPageDescriptorsPageOrientation {
    _detected: (),
}

impl CssPageDescriptorsPageOrientation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSPageDescriptors.page-orientation")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
