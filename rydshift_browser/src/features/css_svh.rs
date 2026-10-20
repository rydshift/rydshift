//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `CSS.svh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.svh_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSvh {
    _detected: (),
}

impl CssSvh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.svh"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.svi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.svi_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSvi {
    _detected: (),
}

impl CssSvi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.svi"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.svb`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.svb_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSvb {
    _detected: (),
}

impl CssSvb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.svb"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.svmin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.svmin_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSvmin {
    _detected: (),
}

impl CssSvmin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.svmin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.svmax`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.svmax_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssSvmax {
    _detected: (),
}

impl CssSvmax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.svmax"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.lvw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lvw_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssLvw {
    _detected: (),
}

impl CssLvw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.lvw"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.lvh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lvh_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssLvh {
    _detected: (),
}

impl CssLvh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.lvh"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.lvi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lvi_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssLvi {
    _detected: (),
}

impl CssLvi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.lvi"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.lvb`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lvb_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssLvb {
    _detected: (),
}

impl CssLvb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.lvb"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.lvmin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lvmin_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssLvmin {
    _detected: (),
}

impl CssLvmin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.lvmin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.lvmax`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lvmax_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssLvmax {
    _detected: (),
}

impl CssLvmax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.lvmax"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dvw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dvw_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDvw {
    _detected: (),
}

impl CssDvw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dvw"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dvh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dvh_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDvh {
    _detected: (),
}

impl CssDvh {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dvh"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dvi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dvi_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDvi {
    _detected: (),
}

impl CssDvi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dvi"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dvb`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dvb_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDvb {
    _detected: (),
}

impl CssDvb {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dvb"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dvmin`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dvmin_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDvmin {
    _detected: (),
}

impl CssDvmin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dvmin"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dvmax`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dvmax_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDvmax {
    _detected: (),
}

impl CssDvmax {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dvmax"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
