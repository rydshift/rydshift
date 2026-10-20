//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Element, ProcessingInstruction, Window};

/// Proof that the scope has `Element.ariaActiveDescendantElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaActiveDescendantElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaActiveDescendantElement {
    _detected: (),
}

impl ElementAriaActiveDescendantElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.ariaActiveDescendantElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaBrailleLabel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleLabel`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaBrailleLabel {
    _detected: (),
}

impl ElementAriaBrailleLabel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaBrailleLabel"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaBrailleRoleDescription`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleRoleDescription`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaBrailleRoleDescription {
    _detected: (),
}

impl ElementAriaBrailleRoleDescription {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.ariaBrailleRoleDescription")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaColIndexText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaColIndexText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaColIndexText {
    _detected: (),
}

impl ElementAriaColIndexText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaColIndexText"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaControlsElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaControlsElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaControlsElements {
    _detected: (),
}

impl ElementAriaControlsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.ariaControlsElements")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaDescribedByElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDescribedByElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaDescribedByElements {
    _detected: (),
}

impl ElementAriaDescribedByElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.ariaDescribedByElements")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaDetailsElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDetailsElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaDetailsElements {
    _detected: (),
}

impl ElementAriaDetailsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.ariaDetailsElements")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaErrorMessageElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaErrorMessageElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaErrorMessageElements {
    _detected: (),
}

impl ElementAriaErrorMessageElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.ariaErrorMessageElements")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaFlowToElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaFlowToElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaFlowToElements {
    _detected: (),
}

impl ElementAriaFlowToElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaFlowToElements"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaLabelledByElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaLabelledByElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaLabelledByElements {
    _detected: (),
}

impl ElementAriaLabelledByElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "Element.ariaLabelledByElements")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaOwnsElements`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaOwnsElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaOwnsElements {
    _detected: (),
}

impl ElementAriaOwnsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaOwnsElements"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaRowIndexText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaRowIndexText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaRowIndexText {
    _detected: (),
}

impl ElementAriaRowIndexText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaRowIndexText"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaNotify`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaNotify`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementAriaNotify {
    _detected: (),
}

impl ElementAriaNotify {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaNotify"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.moveBefore`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ElementMoveBefore {
    _detected: (),
}

impl ElementMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.moveBefore"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.hasAttributes`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttributes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ProcessingInstructionHasAttributes {
    _detected: (),
}

impl ProcessingInstructionHasAttributes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.hasAttributes")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.getAttributeNames`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttributeNames`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ProcessingInstructionGetAttributeNames {
    _detected: (),
}

impl ProcessingInstructionGetAttributeNames {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.getAttributeNames")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.getAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ProcessingInstructionGetAttribute {
    _detected: (),
}

impl ProcessingInstructionGetAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.getAttribute")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
