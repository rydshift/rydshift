//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window};

/// Proof that the scope has `SVGAElement.protocol`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.protocol`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementProtocol {
    _detected: (),
}

impl SvgaElementProtocol {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.protocol"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.username`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.username`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementUsername {
    _detected: (),
}

impl SvgaElementUsername {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.username"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.password`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.password`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementPassword {
    _detected: (),
}

impl SvgaElementPassword {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.password"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.host`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.host`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementHost {
    _detected: (),
}

impl SvgaElementHost {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.host"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.hostname`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.hostname`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementHostname {
    _detected: (),
}

impl SvgaElementHostname {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.hostname"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.port`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.port`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementPort {
    _detected: (),
}

impl SvgaElementPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.port"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.pathname`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.pathname`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementPathname {
    _detected: (),
}

impl SvgaElementPathname {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.pathname"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.search`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.search`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementSearch {
    _detected: (),
}

impl SvgaElementSearch {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.search"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.hash`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGAElement.hash`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementHash {
    _detected: (),
}

impl SvgaElementHash {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.hash"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.hreflang`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.hreflang`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementHreflang {
    _detected: (),
}

impl SvgaElementHreflang {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.hreflang"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGAElement.type`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.type`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SvgaElementType {
    _detected: (),
}

impl SvgaElementType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "SVGAElement.type"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLObject`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLObject`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlObject {
    _detected: (),
}

impl WebGlObject {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WebGLObject"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.makeXRCompatible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.makeXRCompatible`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlRenderingContextMakeXrCompatible {
    _detected: (),
}

impl WebGlRenderingContextMakeXrCompatible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGLRenderingContext.makeXRCompatible")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.drawingBufferFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlRenderingContextDrawingBufferFormat {
    _detected: (),
}

impl WebGlRenderingContextDrawingBufferFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGLRenderingContext.drawingBufferFormat")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.drawingBufferColorSpace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferColorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlRenderingContextDrawingBufferColorSpace {
    _detected: (),
}

impl WebGlRenderingContextDrawingBufferColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGLRenderingContext.drawingBufferColorSpace")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.unpackColorSpace`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGLRenderingContext.unpackColorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlRenderingContextUnpackColorSpace {
    _detected: (),
}

impl WebGlRenderingContextUnpackColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGLRenderingContext.unpackColorSpace")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGLRenderingContext.drawingBufferStorage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferStorage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGlRenderingContextDrawingBufferStorage {
    _detected: (),
}

impl WebGlRenderingContextDrawingBufferStorage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGLRenderingContext.drawingBufferStorage")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
