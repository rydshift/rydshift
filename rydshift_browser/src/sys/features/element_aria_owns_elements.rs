// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Element.ariaOwnsElements`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaOwnsElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaOwnsElements {
    _detected: (),
}

impl ElementAriaOwnsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaOwnsElements"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaRowIndexText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaRowIndexText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaRowIndexText {
    _detected: (),
}

impl ElementAriaRowIndexText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaRowIndexText"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaNotify`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaNotify`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaNotify {
    _detected: (),
}

impl ElementAriaNotify {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.ariaNotify"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.moveBefore`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.moveBefore`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementMoveBefore {
    _detected: (),
}

impl ElementMoveBefore {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Element.moveBefore"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.hasAttributes`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttributes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessingInstructionHasAttributes {
    _detected: (),
}

impl ProcessingInstructionHasAttributes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.hasAttributes")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.getAttributeNames`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttributeNames`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessingInstructionGetAttributeNames {
    _detected: (),
}

impl ProcessingInstructionGetAttributeNames {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.getAttributeNames")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.getAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.getAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessingInstructionGetAttribute {
    _detected: (),
}

impl ProcessingInstructionGetAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.getAttribute")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.setAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.setAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessingInstructionSetAttribute {
    _detected: (),
}

impl ProcessingInstructionSetAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.setAttribute")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.removeAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.removeAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessingInstructionRemoveAttribute {
    _detected: (),
}

impl ProcessingInstructionRemoveAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.removeAttribute")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.toggleAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.toggleAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessingInstructionToggleAttribute {
    _detected: (),
}

impl ProcessingInstructionToggleAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.toggleAttribute")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.hasAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ProcessingInstructionHasAttribute {
    _detected: (),
}

impl ProcessingInstructionHasAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.hasAttribute")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
