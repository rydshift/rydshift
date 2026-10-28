// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.fontVariantCaps`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontVariantCaps`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DFontVariantCaps {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DFontVariantCaps {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.fontVariantCaps")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.textRendering`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.textRendering`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DTextRendering {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DTextRendering {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.textRendering")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OffscreenCanvasRenderingContext2D.wordSpacing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.wordSpacing`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OffscreenCanvasRenderingContext2DWordSpacing {
    _detected: (),
}

impl OffscreenCanvasRenderingContext2DWordSpacing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "OffscreenCanvasRenderingContext2D.wordSpacing")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomElementRegistry.get`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CustomElementRegistry.get`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CustomElementRegistryGet {
    _detected: (),
}

impl CustomElementRegistryGet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CustomElementRegistry.get")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomElementRegistry.getName`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CustomElementRegistry.getName`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CustomElementRegistryGetName {
    _detected: (),
}

impl CustomElementRegistryGetName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CustomElementRegistry.getName")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CustomElementRegistry.initialize`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CustomElementRegistry.initialize`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CustomElementRegistryInitialize {
    _detected: (),
}

impl CustomElementRegistryInitialize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "CustomElementRegistry.initialize")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.states`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.states`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsStates {
    _detected: (),
}

impl ElementInternalsStates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ElementInternals.states")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaActiveDescendantElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaActiveDescendantElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaActiveDescendantElement {
    _detected: (),
}

impl ElementInternalsAriaActiveDescendantElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ElementInternals.ariaActiveDescendantElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaBrailleLabel`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleLabel`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaBrailleLabel {
    _detected: (),
}

impl ElementInternalsAriaBrailleLabel {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ElementInternals.ariaBrailleLabel")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ElementInternals.ariaBrailleRoleDescription`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.ariaBrailleRoleDescription`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementInternalsAriaBrailleRoleDescription {
    _detected: (),
}

impl ElementInternalsAriaBrailleRoleDescription {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ElementInternals.ariaBrailleRoleDescription")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
