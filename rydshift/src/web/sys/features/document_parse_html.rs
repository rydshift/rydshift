// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Document.parseHTML`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.parseHTML_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentParseHtml {
    _detected: (),
}

impl DocumentParseHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "Document.parseHTML"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.domain`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.domain`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentDomain {
    _detected: (),
}

impl DocumentDomain {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.domain"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.write`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.write`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentWrite {
    _detected: (),
}

impl DocumentWrite {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.write"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.writeln`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.writeln`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentWriteln {
    _detected: (),
}

impl DocumentWriteln {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.writeln"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.execCommand`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentExecCommand {
    _detected: (),
}

impl DocumentExecCommand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Document.execCommand"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandEnabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandEnabled`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandEnabled {
    _detected: (),
}

impl DocumentQueryCommandEnabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.queryCommandEnabled")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandIndeterm`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandIndeterm`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandIndeterm {
    _detected: (),
}

impl DocumentQueryCommandIndeterm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.queryCommandIndeterm")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandState`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandState {
    _detected: (),
}

impl DocumentQueryCommandState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.queryCommandState")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandSupported`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandSupported`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandSupported {
    _detected: (),
}

impl DocumentQueryCommandSupported {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.queryCommandSupported")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Document.queryCommandValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandValue`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DocumentQueryCommandValue {
    _detected: (),
}

impl DocumentQueryCommandValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Document.queryCommandValue")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
