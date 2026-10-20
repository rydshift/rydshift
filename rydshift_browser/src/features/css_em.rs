//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `CSS.em`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.em_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssEm {
    _detected: (),
}

impl CssEm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.em"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.ex`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ex_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssEx {
    _detected: (),
}

impl CssEx {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.ex"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.ic`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ic_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssIc {
    _detected: (),
}

impl CssIc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.ic"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.lh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lh_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssLh {
    _detected: (),
}

impl CssLh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.lh"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.rcap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rcap_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRcap {
    _detected: (),
}

impl CssRcap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.rcap"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.rch`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rch_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRch {
    _detected: (),
}

impl CssRch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.rch"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.rem`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rem_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRem {
    _detected: (),
}

impl CssRem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.rem"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.rex`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rex_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRex {
    _detected: (),
}

impl CssRex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.rex"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.ric`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ric_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRic {
    _detected: (),
}

impl CssRic {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.ric"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.rlh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rlh_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRlh {
    _detected: (),
}

impl CssRlh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.rlh"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.vw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.vw_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssVw {
    _detected: (),
}

impl CssVw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.vw"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.vh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.vh_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssVh {
    _detected: (),
}

impl CssVh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.vh"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.vi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.vi_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssVi {
    _detected: (),
}

impl CssVi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.vi"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.vb`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.vb_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssVb {
    _detected: (),
}

impl CssVb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.vb"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.vmin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.vmin_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssVmin {
    _detected: (),
}

impl CssVmin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.vmin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.vmax`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.vmax_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssVmax {
    _detected: (),
}

impl CssVmax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.vmax"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.svw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.svw_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSvw {
    _detected: (),
}

impl CssSvw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.svw"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
