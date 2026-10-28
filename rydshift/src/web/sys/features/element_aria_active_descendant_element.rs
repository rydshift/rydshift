// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Element.ariaActiveDescendantElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaActiveDescendantElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaActiveDescendantElement {
    _detected: (),
}

impl ElementAriaActiveDescendantElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaActiveDescendantElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaBrailleLabel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleLabel`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaBrailleLabel {
    _detected: (),
}

impl ElementAriaBrailleLabel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaBrailleLabel")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaBrailleRoleDescription`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaBrailleRoleDescription`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaBrailleRoleDescription {
    _detected: (),
}

impl ElementAriaBrailleRoleDescription {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaBrailleRoleDescription")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaColIndexText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaColIndexText`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaColIndexText {
    _detected: (),
}

impl ElementAriaColIndexText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaColIndexText")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaControlsElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaControlsElements`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaControlsElements {
    _detected: (),
}

impl ElementAriaControlsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaControlsElements")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaDescribedByElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDescribedByElements`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaDescribedByElements {
    _detected: (),
}

impl ElementAriaDescribedByElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaDescribedByElements")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaDetailsElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaDetailsElements`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaDetailsElements {
    _detected: (),
}

impl ElementAriaDetailsElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaDetailsElements")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaErrorMessageElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaErrorMessageElements`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaErrorMessageElements {
    _detected: (),
}

impl ElementAriaErrorMessageElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaErrorMessageElements")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaFlowToElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaFlowToElements`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaFlowToElements {
    _detected: (),
}

impl ElementAriaFlowToElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaFlowToElements")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.ariaLabelledByElements`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.ariaLabelledByElements`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementAriaLabelledByElements {
    _detected: (),
}

impl ElementAriaLabelledByElements {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.ariaLabelledByElements")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
