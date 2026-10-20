//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Document, Window};

/// Proof that the scope has `Document.write`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.write`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentWrite {
    _detected: (),
}

impl DocumentWrite {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.write"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.writeln`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.writeln`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentWriteln {
    _detected: (),
}

impl DocumentWriteln {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.writeln"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.execCommand`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentExecCommand {
    _detected: (),
}

impl DocumentExecCommand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.execCommand"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandEnabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentQueryCommandEnabled {
    _detected: (),
}

impl DocumentQueryCommandEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.queryCommandEnabled")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandIndeterm`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandIndeterm`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentQueryCommandIndeterm {
    _detected: (),
}

impl DocumentQueryCommandIndeterm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.queryCommandIndeterm")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentQueryCommandState {
    _detected: (),
}

impl DocumentQueryCommandState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.queryCommandState"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandSupported`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandSupported`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentQueryCommandSupported {
    _detected: (),
}

impl DocumentQueryCommandSupported {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.queryCommandSupported")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentQueryCommandValue {
    _detected: (),
}

impl DocumentQueryCommandValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.queryCommandValue"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.fgColor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fgColor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentFgColor {
    _detected: (),
}

impl DocumentFgColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.fgColor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.linkColor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.linkColor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentLinkColor {
    _detected: (),
}

impl DocumentLinkColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.linkColor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.vlinkColor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.vlinkColor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentVlinkColor {
    _detected: (),
}

impl DocumentVlinkColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.vlinkColor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.alinkColor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.alinkColor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentAlinkColor {
    _detected: (),
}

impl DocumentAlinkColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.alinkColor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.bgColor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.bgColor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentBgColor {
    _detected: (),
}

impl DocumentBgColor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.bgColor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.anchors`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.anchors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentAnchors {
    _detected: (),
}

impl DocumentAnchors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.anchors"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.applets`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.applets`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentApplets {
    _detected: (),
}

impl DocumentApplets {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.applets"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.clear`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.clear`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentClear {
    _detected: (),
}

impl DocumentClear {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.clear"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.captureEvents`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.captureEvents`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct DocumentCaptureEvents {
    _detected: (),
}

impl DocumentCaptureEvents {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.captureEvents"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
