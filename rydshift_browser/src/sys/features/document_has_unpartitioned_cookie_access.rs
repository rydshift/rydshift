// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Document.hasUnpartitionedCookieAccess`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Document.hasUnpartitionedCookieAccess`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentHasUnpartitionedCookieAccess {
    _detected: (),
}

impl DocumentHasUnpartitionedCookieAccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.hasUnpartitionedCookieAccess")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.parseHTMLUnsafe`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.parseHTMLUnsafe_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentParseHtmlUnsafe {
    _detected: (),
}

impl DocumentParseHtmlUnsafe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "Document.parseHTMLUnsafe"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.parseHTML`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.parseHTML_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentParseHtml {
    _detected: (),
}

impl DocumentParseHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "Document.parseHTML"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.domain`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.domain`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentDomain {
    _detected: (),
}

impl DocumentDomain {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.domain"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.write`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.write`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentWrite {
    _detected: (),
}

impl DocumentWrite {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.write"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.writeln`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.writeln`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentWriteln {
    _detected: (),
}

impl DocumentWriteln {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.writeln"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.execCommand`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentExecCommand {
    _detected: (),
}

impl DocumentExecCommand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.execCommand"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandEnabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandEnabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandEnabled {
    _detected: (),
}

impl DocumentQueryCommandEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.queryCommandEnabled")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandIndeterm`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandIndeterm`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandIndeterm {
    _detected: (),
}

impl DocumentQueryCommandIndeterm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Document.queryCommandIndeterm")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandState {
    _detected: (),
}

impl DocumentQueryCommandState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Document.queryCommandState"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
