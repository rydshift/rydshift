//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, PerformanceResourceTiming, Window};

/// Proof that the scope has `DelegatedInkTrailPresenter`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.DelegatedInkTrailPresenter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DelegatedInkTrailPresenter {
    _detected: (),
}

impl DelegatedInkTrailPresenter {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "DelegatedInkTrailPresenter"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EditContext`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EditContext`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct EditContext {
    _detected: (),
}

impl EditContext {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EditContext"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TextUpdateEvent {
    _detected: (),
}

impl TextUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TextUpdateEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TextFormat {
    _detected: (),
}

impl TextFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TextFormat"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TextFormatUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.TextFormatUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TextFormatUpdateEvent {
    _detected: (),
}

impl TextFormatUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TextFormatUpdateEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CharacterBoundsUpdateEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CharacterBoundsUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CharacterBoundsUpdateEvent {
    _detected: (),
}

impl CharacterBoundsUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CharacterBoundsUpdateEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.attributeStyleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MathMLElement.attributeStyleMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MathMlElementAttributeStyleMap {
    _detected: (),
}

impl MathMlElementAttributeStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "MathMLElement.attributeStyleMap")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `MathMLElement.nonce`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MathMLElement.nonce`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct MathMlElementNonce {
    _detected: (),
}

impl MathMlElementNonce {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "MathMLElement.nonce"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.deliveryType`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.deliveryType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingDeliveryType {
    _detected: (),
}

impl PerformanceResourceTimingDeliveryType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.deliveryType")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.finalResponseHeadersStart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.finalResponseHeadersStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingFinalResponseHeadersStart {
    _detected: (),
}

impl PerformanceResourceTimingFinalResponseHeadersStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.finalResponseHeadersStart")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.firstInterimResponseStart`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.firstInterimResponseStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingFirstInterimResponseStart {
    _detected: (),
}

impl PerformanceResourceTimingFirstInterimResponseStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.firstInterimResponseStart")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerRouterEvaluationStart`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerRouterEvaluationStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingWorkerRouterEvaluationStart {
    _detected: (),
}

impl PerformanceResourceTimingWorkerRouterEvaluationStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.workerRouterEvaluationStart")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerCacheLookupStart`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerCacheLookupStart`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingWorkerCacheLookupStart {
    _detected: (),
}

impl PerformanceResourceTimingWorkerCacheLookupStart {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.workerCacheLookupStart")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerMatchedRouterSource`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerMatchedRouterSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingWorkerMatchedRouterSource {
    _detected: (),
}

impl PerformanceResourceTimingWorkerMatchedRouterSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.workerMatchedRouterSource")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.workerFinalRouterSource`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.PerformanceResourceTiming.workerFinalRouterSource`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingWorkerFinalRouterSource {
    _detected: (),
}

impl PerformanceResourceTimingWorkerFinalRouterSource {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.workerFinalRouterSource")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.responseStatus`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformanceResourceTiming.responseStatus`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingResponseStatus {
    _detected: (),
}

impl PerformanceResourceTimingResponseStatus {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.responseStatus")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceResourceTiming.renderBlockingStatus`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceResourceTiming.renderBlockingStatus`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PerformanceResourceTimingRenderBlockingStatus {
    _detected: (),
}

impl PerformanceResourceTimingRenderBlockingStatus {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceResourceTiming.renderBlockingStatus")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
