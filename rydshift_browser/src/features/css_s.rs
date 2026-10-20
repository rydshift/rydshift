//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `CSS.s`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.s_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssS {
    _detected: (),
}

impl CssS {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.s"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.ms`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ms_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssMs {
    _detected: (),
}

impl CssMs {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.ms"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.Hz`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.Hz_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssHz {
    _detected: (),
}

impl CssHz {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.Hz"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.kHz`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.kHz_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssKHz {
    _detected: (),
}

impl CssKHz {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.kHz"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dpi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dpi_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDpi {
    _detected: (),
}

impl CssDpi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dpi"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dpcm`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dpcm_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDpcm {
    _detected: (),
}

impl CssDpcm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dpcm"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dppx`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dppx_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssDppx {
    _detected: (),
}

impl CssDppx {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.dppx"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.fr`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.fr_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssFr {
    _detected: (),
}

impl CssFr {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.fr"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.registerProperty`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSS.registerProperty_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CssRegisterProperty {
    _detected: (),
}

impl CssRegisterProperty {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "CSS.registerProperty"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
