//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `HTMLButtonElement.command`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.command`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlButtonElementCommand {
    _detected: (),
}

impl HtmlButtonElementCommand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLButtonElement.command"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLButtonElement.commandForElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.commandForElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlButtonElementCommandForElement {
    _detected: (),
}

impl HtmlButtonElementCommandForElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLButtonElement.commandForElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLButtonElement.popoverTargetElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.popoverTargetElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlButtonElementPopoverTargetElement {
    _detected: (),
}

impl HtmlButtonElementPopoverTargetElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLButtonElement.popoverTargetElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLButtonElement.popoverTargetAction`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.popoverTargetAction`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlButtonElementPopoverTargetAction {
    _detected: (),
}

impl HtmlButtonElementPopoverTargetAction {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLButtonElement.popoverTargetAction")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLSelectElement.showPicker`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLSelectElement.showPicker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlSelectElementShowPicker {
    _detected: (),
}

impl HtmlSelectElementShowPicker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLSelectElement.showPicker")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLOptGroupElement.disabled`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLOptGroupElement.disabled`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlOptGroupElementDisabled {
    _detected: (),
}

impl HtmlOptGroupElementDisabled {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLOptGroupElement.disabled")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLSelectedContentElement`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLSelectedContentElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlSelectedContentElement {
    _detected: (),
}

impl HtmlSelectedContentElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLSelectedContentElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLDetailsElement.name`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDetailsElement.name`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlDetailsElementName {
    _detected: (),
}

impl HtmlDetailsElementName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLDetailsElement.name"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLDialogElement.closedBy`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLDialogElement.closedBy`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlDialogElementClosedBy {
    _detected: (),
}

impl HtmlDialogElementClosedBy {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLDialogElement.closedBy"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLDialogElement.requestClose`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLDialogElement.requestClose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlDialogElementRequestClose {
    _detected: (),
}

impl HtmlDialogElementRequestClose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLDialogElement.requestClose")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLScriptElement.blocking`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.blocking`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlScriptElementBlocking {
    _detected: (),
}

impl HtmlScriptElementBlocking {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "HTMLScriptElement.blocking"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLScriptElement.fetchPriority`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLScriptElement.fetchPriority`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlScriptElementFetchPriority {
    _detected: (),
}

impl HtmlScriptElementFetchPriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLScriptElement.fetchPriority")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.htmlFor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLTemplateElement.htmlFor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlTemplateElementHtmlFor {
    _detected: (),
}

impl HtmlTemplateElementHtmlFor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.htmlFor")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootDelegatesFocus`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootDelegatesFocus`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlTemplateElementShadowRootDelegatesFocus {
    _detected: (),
}

impl HtmlTemplateElementShadowRootDelegatesFocus {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.shadowRootDelegatesFocus")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootSerializable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSerializable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlTemplateElementShadowRootSerializable {
    _detected: (),
}

impl HtmlTemplateElementShadowRootSerializable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.shadowRootSerializable")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootSlotAssignment`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSlotAssignment`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlTemplateElementShadowRootSlotAssignment {
    _detected: (),
}

impl HtmlTemplateElementShadowRootSlotAssignment {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.shadowRootSlotAssignment")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLTemplateElement.shadowRootClonable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootClonable`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlTemplateElementShadowRootClonable {
    _detected: (),
}

impl HtmlTemplateElementShadowRootClonable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "HTMLTemplateElement.shadowRootClonable")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
