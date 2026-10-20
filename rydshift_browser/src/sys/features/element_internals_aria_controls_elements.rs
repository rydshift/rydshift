// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ElementInternals.ariaControlsElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaControlsElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaControlsElements {
    _detected: (),
}

impl ElementInternalsAriaControlsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaControlsElements")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaDescribedByElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaDescribedByElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaDescribedByElements {
    _detected: (),
}

impl ElementInternalsAriaDescribedByElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaDescribedByElements")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaDescription`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaDescription`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaDescription {
    _detected: (),
}

impl ElementInternalsAriaDescription {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaDescription")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaDetailsElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaDetailsElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaDetailsElements {
    _detected: (),
}

impl ElementInternalsAriaDetailsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaDetailsElements")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaErrorMessageElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaErrorMessageElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaErrorMessageElements {
    _detected: (),
}

impl ElementInternalsAriaErrorMessageElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaErrorMessageElements")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaFlowToElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaFlowToElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaFlowToElements {
    _detected: (),
}

impl ElementInternalsAriaFlowToElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaFlowToElements")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaLabelledByElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaLabelledByElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaLabelledByElements {
    _detected: (),
}

impl ElementInternalsAriaLabelledByElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaLabelledByElements")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaOwnsElements`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaOwnsElements`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaOwnsElements {
    _detected: (),
}

impl ElementInternalsAriaOwnsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaOwnsElements")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaRowIndexText`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ElementInternals.ariaRowIndexText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaRowIndexText {
    _detected: (),
}

impl ElementInternalsAriaRowIndexText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ElementInternals.ariaRowIndexText")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomStateSet`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CustomStateSet {
    _detected: (),
}

impl CustomStateSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CustomStateSet"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
