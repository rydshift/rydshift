// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLOptGroupElement.disabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLOptGroupElement.disabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlOptGroupElementDisabled {
    _detected: (),
}

impl HtmlOptGroupElementDisabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLOptGroupElement.disabled")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLSelectedContentElement`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLSelectedContentElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlSelectedContentElement {
    _detected: (),
}

impl HtmlSelectedContentElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLSelectedContentElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLDetailsElement.name`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDetailsElement.name`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlDetailsElementName {
    _detected: (),
}

impl HtmlDetailsElementName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLDetailsElement.name"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLDialogElement.closedBy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLDialogElement.closedBy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlDialogElementClosedBy {
    _detected: (),
}

impl HtmlDialogElementClosedBy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLDialogElement.closedBy"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLDialogElement.requestClose`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDialogElement.requestClose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlDialogElementRequestClose {
    _detected: (),
}

impl HtmlDialogElementRequestClose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLDialogElement.requestClose")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLScriptElement.blocking`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.blocking`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlScriptElementBlocking {
    _detected: (),
}

impl HtmlScriptElementBlocking {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLScriptElement.blocking"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLScriptElement.fetchPriority`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.fetchPriority`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlScriptElementFetchPriority {
    _detected: (),
}

impl HtmlScriptElementFetchPriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLScriptElement.fetchPriority")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.htmlFor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLTemplateElement.htmlFor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementHtmlFor {
    _detected: (),
}

impl HtmlTemplateElementHtmlFor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.htmlFor")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootDelegatesFocus`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootDelegatesFocus`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementShadowRootDelegatesFocus {
    _detected: (),
}

impl HtmlTemplateElementShadowRootDelegatesFocus {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.shadowRootDelegatesFocus")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootSerializable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSerializable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlTemplateElementShadowRootSerializable {
    _detected: (),
}

impl HtmlTemplateElementShadowRootSerializable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.shadowRootSerializable")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
