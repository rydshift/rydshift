//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `CSS.cqw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cqw_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCqw {
    _detected: (),
}

impl CssCqw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cqw"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.cqh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cqh_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCqh {
    _detected: (),
}

impl CssCqh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cqh"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.cqi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cqi_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCqi {
    _detected: (),
}

impl CssCqi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cqi"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.cqb`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cqb_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCqb {
    _detected: (),
}

impl CssCqb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cqb"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.cqmin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cqmin_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCqmin {
    _detected: (),
}

impl CssCqmin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cqmin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.cqmax`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cqmax_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCqmax {
    _detected: (),
}

impl CssCqmax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cqmax"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.cm`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cm_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssCm {
    _detected: (),
}

impl CssCm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.cm"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.mm`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.mm_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMm {
    _detected: (),
}

impl CssMm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.mm"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.Q`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.Q_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssQ {
    _detected: (),
}

impl CssQ {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.Q"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.in`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.in_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssIn {
    _detected: (),
}

impl CssIn {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.in"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.pt`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.pt_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPt {
    _detected: (),
}

impl CssPt {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.pt"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.pc`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.pc_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPc {
    _detected: (),
}

impl CssPc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.pc"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.px`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.px_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssPx {
    _detected: (),
}

impl CssPx {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.px"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.deg`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.deg_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDeg {
    _detected: (),
}

impl CssDeg {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.deg"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.grad`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.grad_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssGrad {
    _detected: (),
}

impl CssGrad {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.grad"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.rad`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rad_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRad {
    _detected: (),
}

impl CssRad {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.rad"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.turn`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.turn_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssTurn {
    _detected: (),
}

impl CssTurn {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.turn"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
