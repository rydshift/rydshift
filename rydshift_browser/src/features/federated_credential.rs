//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `FederatedCredential`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FederatedCredential`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FederatedCredential {
    _detected: (),
}

impl FederatedCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FederatedCredential"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLock`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WakeLock {
    _detected: (),
}

impl WakeLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WakeLock"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLockSentinel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WakeLockSentinel {
    _detected: (),
}

impl WakeLockSentinel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WakeLockSentinel"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WakeLockSentinel.released`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WakeLockSentinel.released`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WakeLockSentinelReleased {
    _detected: (),
}

impl WakeLockSentinelReleased {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "WakeLockSentinel.released"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGElement.attributeStyleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGElement.attributeStyleMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgElementAttributeStyleMap {
    _detected: (),
}

impl SvgElementAttributeStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGElement.attributeStyleMap")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.getIntersectionList`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.getIntersectionList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgsvgElementGetIntersectionList {
    _detected: (),
}

impl SvgsvgElementGetIntersectionList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.getIntersectionList")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.getEnclosureList`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.getEnclosureList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgsvgElementGetEnclosureList {
    _detected: (),
}

impl SvgsvgElementGetEnclosureList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.getEnclosureList")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.checkIntersection`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.checkIntersection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgsvgElementCheckIntersection {
    _detected: (),
}

impl SvgsvgElementCheckIntersection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.checkIntersection")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGSVGElement.checkEnclosure`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGSVGElement.checkEnclosure`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgsvgElementCheckEnclosure {
    _detected: (),
}

impl SvgsvgElementCheckEnclosure {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGSVGElement.checkEnclosure")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGMarkerElement.orient`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.SVGMarkerElement.orient`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgMarkerElementOrient {
    _detected: (),
}

impl SvgMarkerElementOrient {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGMarkerElement.orient"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGScriptElement.crossOrigin`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGScriptElement.crossOrigin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgScriptElementCrossOrigin {
    _detected: (),
}

impl SvgScriptElementCrossOrigin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGScriptElement.crossOrigin")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.download`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SVGAElement.download`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementDownload {
    _detected: (),
}

impl SvgaElementDownload {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.download"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.ping`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SVGAElement.ping`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementPing {
    _detected: (),
}

impl SvgaElementPing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.ping"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.rel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.rel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementRel {
    _detected: (),
}

impl SvgaElementRel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.rel"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.relList`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.relList`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementRelList {
    _detected: (),
}

impl SvgaElementRelList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.relList"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.referrerPolicy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SVGAElement.referrerPolicy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementReferrerPolicy {
    _detected: (),
}

impl SvgaElementReferrerPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.referrerPolicy"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.origin`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.origin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementOrigin {
    _detected: (),
}

impl SvgaElementOrigin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.origin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
