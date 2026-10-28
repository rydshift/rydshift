// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `SVGAElement.ping`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SVGAElement.ping`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementPing {
    _detected: (),
}

impl SvgaElementPing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.ping"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.rel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.rel`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementRel {
    _detected: (),
}

impl SvgaElementRel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.rel"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.relList`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.relList`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementRelList {
    _detected: (),
}

impl SvgaElementRelList {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.relList"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.referrerPolicy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SVGAElement.referrerPolicy`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementReferrerPolicy {
    _detected: (),
}

impl SvgaElementReferrerPolicy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "SVGAElement.referrerPolicy")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.origin`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.origin`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementOrigin {
    _detected: (),
}

impl SvgaElementOrigin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.origin"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.protocol`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.protocol`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementProtocol {
    _detected: (),
}

impl SvgaElementProtocol {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.protocol"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.username`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.username`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementUsername {
    _detected: (),
}

impl SvgaElementUsername {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.username"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.password`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.password`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementPassword {
    _detected: (),
}

impl SvgaElementPassword {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.password"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.host`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.host`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementHost {
    _detected: (),
}

impl SvgaElementHost {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.host"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.hostname`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.hostname`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementHostname {
    _detected: (),
}

impl SvgaElementHostname {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.hostname"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.port`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.port`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementPort {
    _detected: (),
}

impl SvgaElementPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.port"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.pathname`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.pathname`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgaElementPathname {
    _detected: (),
}

impl SvgaElementPathname {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "SVGAElement.pathname"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
